use crate::scanner::{Command, Placement};
use anyhow::{Context as _, Result};
use base64::{
    Engine as _,
    alphabet::STANDARD,
    engine::{DecodePaddingMode, GeneralPurpose, GeneralPurposeConfig},
};
use collections::HashMap;
use futures::{
    StreamExt as _,
    channel::mpsc::{UnboundedReceiver, UnboundedSender, unbounded},
};
use gpui::RenderImage;
use image::{Frame, ImageFormat, ImageReader, Limits};
use parking_lot::Mutex;
use std::{
    io::Cursor,
    sync::{
        Arc,
        atomic::{AtomicUsize, Ordering},
    },
};
use util::ResultExt as _;

/// Decoded bytes kept per terminal. Claude Code never deletes the images it sends, so the least
/// recently used ones have to make room.
const MAX_STORED_BYTES: usize = 128 * 1024 * 1024;
/// Bounds the bookkeeping for tiny images, which hardly count towards the bytes.
const MAX_STORED_IMAGES: usize = 1024;
/// Encoded bytes that may wait for decoding, for output that arrives faster than it is decoded.
const MAX_PENDING_BYTES: usize = 64 * 1024 * 1024;
/// The largest texture side that every GPU we run on supports.
const MAX_IMAGE_SIDE: u32 = 8192;

const BASE64: GeneralPurpose = GeneralPurpose::new(
    &STANDARD,
    GeneralPurposeConfig::new().with_decode_padding_mode(DecodePaddingMode::Indifferent),
);

/// Hands commands from the PTY thread, which must not wait for images to decode, to
/// [`ImageStore::process`].
pub fn channel() -> (GraphicsSink, GraphicsReceiver) {
    let (commands_tx, commands_rx) = unbounded();
    let pending_bytes = Arc::new(AtomicUsize::new(0));
    (
        GraphicsSink {
            commands: commands_tx,
            pending_bytes: pending_bytes.clone(),
        },
        GraphicsReceiver {
            commands: commands_rx,
            pending_bytes,
        },
    )
}

pub struct GraphicsSink {
    commands: UnboundedSender<Command>,
    pending_bytes: Arc<AtomicUsize>,
}

pub struct GraphicsReceiver {
    commands: UnboundedReceiver<Command>,
    pending_bytes: Arc<AtomicUsize>,
}

impl GraphicsSink {
    pub(crate) fn send(&self, command: Command) {
        let length = payload_length(&command);
        if self.pending_bytes.load(Ordering::Relaxed) + length > MAX_PENDING_BYTES {
            log::warn!("Dropping a terminal image because too many are waiting to be decoded");
            return;
        }
        self.pending_bytes.fetch_add(length, Ordering::Relaxed);
        self.commands.unbounded_send(command).log_err();
    }
}

fn payload_length(command: &Command) -> usize {
    match command {
        Command::Transmit { payload, .. } => payload.len(),
        _ => 0,
    }
}

#[derive(Clone)]
pub struct StoredImage {
    pub image: Arc<RenderImage>,
    pub placement: Placement,
}

/// The images a terminal has received, by the id that placeholders refer to them with.
#[derive(Default)]
pub struct ImageStore(Mutex<State>);

#[derive(Default)]
struct State {
    images: HashMap<u32, Entry>,
    retired: Vec<Arc<RenderImage>>,
    stored_bytes: usize,
    clock: u64,
}

struct Entry {
    image: Arc<RenderImage>,
    byte_length: usize,
    placement: Option<Placement>,
    last_used: u64,
}

impl ImageStore {
    /// Applies commands in order until the PTY is closed, calling `on_change` after each of them.
    pub async fn process(&self, mut receiver: GraphicsReceiver, mut on_change: impl FnMut()) {
        while let Some(command) = receiver.commands.next().await {
            receiver
                .pending_bytes
                .fetch_sub(payload_length(&command), Ordering::Relaxed);
            self.apply(command);
            on_change();
        }
    }

    fn apply(&self, command: Command) {
        match command {
            Command::Transmit {
                id,
                placement,
                payload,
            } => {
                let image = decode_png(&payload)
                    .with_context(|| format!("decoding terminal image {id}"))
                    .log_err();
                let mut state = self.0.lock();
                // The id now refers to the new image, even if that one turned out to be broken.
                state.remove(id);
                if let Some((image, byte_length)) = image {
                    state.insert(id, image, byte_length, placement);
                }
            }
            Command::Place { id, placement } => {
                if let Some(entry) = self.0.lock().images.get_mut(&id) {
                    entry.placement = Some(placement);
                }
            }
            Command::RemovePlacement { id } => {
                if let Some(entry) = self.0.lock().images.get_mut(&id) {
                    entry.placement = None;
                }
            }
            Command::Delete { id } => self.0.lock().remove(id),
        }
    }

    pub fn get(&self, id: u32) -> Option<StoredImage> {
        let mut state = self.0.lock();
        let now = state.tick();
        let entry = state.images.get_mut(&id)?;
        entry.last_used = now;
        Some(StoredImage {
            image: entry.image.clone(),
            placement: entry.placement?,
        })
    }

    /// Images that are no longer stored but may still occupy GPU memory, for the caller to release.
    pub fn take_retired(&self) -> Vec<Arc<RenderImage>> {
        std::mem::take(&mut self.0.lock().retired)
    }

    pub fn clear(&self) {
        let mut state = self.0.lock();
        let ids = state.images.keys().copied().collect::<Vec<_>>();
        for id in ids {
            state.remove(id);
        }
    }
}

impl State {
    fn tick(&mut self) -> u64 {
        self.clock += 1;
        self.clock
    }

    fn insert(
        &mut self,
        id: u32,
        image: Arc<RenderImage>,
        byte_length: usize,
        placement: Option<Placement>,
    ) {
        while (self.stored_bytes + byte_length > MAX_STORED_BYTES
            || self.images.len() >= MAX_STORED_IMAGES)
            && let Some(oldest) = self
                .images
                .iter()
                .min_by_key(|(_, entry)| entry.last_used)
                .map(|(id, _)| *id)
        {
            self.remove(oldest);
        }
        let last_used = self.tick();
        self.stored_bytes += byte_length;
        self.images.insert(
            id,
            Entry {
                image,
                byte_length,
                placement,
                last_used,
            },
        );
    }

    fn remove(&mut self, id: u32) {
        if let Some(entry) = self.images.remove(&id) {
            self.stored_bytes -= entry.byte_length;
            self.retired.push(entry.image);
        }
    }
}

fn decode_png(payload: &[u8]) -> Result<(Arc<RenderImage>, usize)> {
    let png = BASE64.decode(payload)?;
    let mut limits = Limits::default();
    limits.max_image_width = Some(MAX_IMAGE_SIDE);
    limits.max_image_height = Some(MAX_IMAGE_SIDE);
    limits.max_alloc = Some(MAX_STORED_BYTES as u64);
    let mut reader = ImageReader::with_format(Cursor::new(png), ImageFormat::Png);
    reader.limits(limits);
    let mut pixels = reader.decode()?.into_rgba8();
    let byte_length = pixels.len();
    anyhow::ensure!(byte_length <= MAX_STORED_BYTES, "image is too large");

    // `RenderImage` expects BGRA.
    for pixel in pixels.chunks_exact_mut(4) {
        pixel.swap(0, 2);
    }
    Ok((
        Arc::new(RenderImage::new(vec![Frame::new(pixels)])),
        byte_length,
    ))
}

#[cfg(test)]
mod tests {
    use super::*;
    use image::{Rgba, RgbaImage};

    const PLACEMENT: Placement = Placement {
        columns: 16,
        rows: 8,
    };

    fn transmit(id: u32, width: u32, height: u32) -> Command {
        let mut png = Cursor::new(Vec::new());
        RgbaImage::from_pixel(width, height, Rgba([10, 20, 30, 255]))
            .write_to(&mut png, ImageFormat::Png)
            .expect("encoding to memory cannot fail");
        Command::Transmit {
            id,
            placement: Some(PLACEMENT),
            payload: BASE64.encode(png.into_inner()).into_bytes(),
        }
    }

    #[test]
    fn decodes_to_bgra() {
        let store = ImageStore::default();
        store.apply(transmit(7, 2, 1));
        let stored = store.get(7).expect("image was stored");
        assert_eq!(stored.placement, PLACEMENT);
        assert_eq!(
            stored.image.as_bytes(0),
            Some([30, 20, 10, 255, 30, 20, 10, 255].as_slice())
        );
    }

    #[test]
    fn replacing_or_deleting_an_image_retires_the_old_one() {
        let store = ImageStore::default();
        store.apply(transmit(7, 1, 1));
        let first = store.get(7).expect("image was stored").image;
        store.apply(transmit(7, 2, 2));
        let second = store.get(7).expect("image was replaced").image;
        assert_eq!(store.take_retired(), [first]);

        store.apply(Command::Delete { id: 7 });
        assert!(store.get(7).is_none());
        assert_eq!(store.take_retired(), [second]);
        assert_eq!(store.0.lock().stored_bytes, 0);
    }

    #[test]
    fn an_image_can_be_placed_after_it_was_sent() {
        let store = ImageStore::default();
        store.apply(transmit(7, 1, 1));
        store.apply(Command::RemovePlacement { id: 7 });
        assert!(store.get(7).is_none());
        store.apply(Command::Place {
            id: 7,
            placement: PLACEMENT,
        });
        assert!(store.get(7).is_some());
    }

    #[test]
    fn broken_images_are_not_stored() {
        let store = ImageStore::default();
        store.apply(transmit(7, 1, 1));
        store.apply(Command::Transmit {
            id: 7,
            placement: Some(PLACEMENT),
            payload: b"bm90IGEgcG5n".to_vec(),
        });
        assert!(store.get(7).is_none());
    }

    #[test]
    fn limits_the_number_of_images() {
        let store = ImageStore::default();
        let image = Arc::new(RenderImage::new(Vec::new()));
        for id in 0..=MAX_STORED_IMAGES as u32 {
            store.0.lock().insert(id, image.clone(), 4, Some(PLACEMENT));
        }
        assert_eq!(store.0.lock().images.len(), MAX_STORED_IMAGES);
        assert!(store.get(0).is_none());
        assert!(store.get(1).is_some());
    }

    #[test]
    fn evicts_the_least_recently_used_image() {
        let store = ImageStore::default();
        let image = Arc::new(RenderImage::new(Vec::new()));
        let third = MAX_STORED_BYTES / 3;
        for id in 1..=3 {
            store
                .0
                .lock()
                .insert(id, image.clone(), third, Some(PLACEMENT));
        }
        assert!(store.get(1).is_some());
        store.0.lock().insert(4, image, third, Some(PLACEMENT));
        assert!(store.get(2).is_none());
        for id in [1, 3, 4] {
            assert!(store.get(id).is_some(), "image {id}");
        }
    }
}
