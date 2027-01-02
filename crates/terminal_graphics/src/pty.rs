use crate::{GraphicsSink, scanner::Scanner};
use alacritty_terminal::{
    event::{OnResize, WindowSize},
    tty::{ChildEvent, EventedPty, EventedReadWrite, Pty},
};
use std::{
    fs::File,
    io::{self, Read},
    sync::Arc,
};

/// A PTY that looks for images in the output on its way to the terminal emulator.
///
/// The bytes are passed through untouched, because the emulator already skips graphics commands.
pub struct GraphicsPty {
    pty: Pty,
    reader: GraphicsReader,
}

pub struct GraphicsReader {
    file: File,
    scanner: Scanner,
    sink: GraphicsSink,
}

impl GraphicsPty {
    pub fn new(pty: Pty, sink: GraphicsSink) -> io::Result<Self> {
        let file = pty.file().try_clone()?;
        Ok(Self {
            pty,
            reader: GraphicsReader {
                file,
                scanner: Scanner::default(),
                sink,
            },
        })
    }
}

impl Read for GraphicsReader {
    fn read(&mut self, buffer: &mut [u8]) -> io::Result<usize> {
        let length = self.file.read(buffer)?;
        let output = buffer.get(..length).unwrap_or_default();
        self.scanner
            .scan(output, &mut |command| self.sink.send(command));
        Ok(length)
    }
}

impl EventedReadWrite for GraphicsPty {
    type Reader = GraphicsReader;
    type Writer = File;

    unsafe fn register(
        &mut self,
        poller: &Arc<polling::Poller>,
        interest: polling::Event,
        mode: polling::PollMode,
    ) -> io::Result<()> {
        // SAFETY: the caller upholds the same contract for `self`, which owns the inner PTY.
        unsafe { self.pty.register(poller, interest, mode) }
    }

    fn reregister(
        &mut self,
        poller: &Arc<polling::Poller>,
        interest: polling::Event,
        mode: polling::PollMode,
    ) -> io::Result<()> {
        self.pty.reregister(poller, interest, mode)
    }

    fn deregister(&mut self, poller: &Arc<polling::Poller>) -> io::Result<()> {
        self.pty.deregister(poller)
    }

    fn reader(&mut self) -> &mut GraphicsReader {
        &mut self.reader
    }

    fn writer(&mut self) -> &mut File {
        self.pty.writer()
    }
}

impl EventedPty for GraphicsPty {
    fn next_child_event(&mut self) -> Option<ChildEvent> {
        self.pty.next_child_event()
    }
}

impl OnResize for GraphicsPty {
    fn on_resize(&mut self, window_size: WindowSize) {
        self.pty.on_resize(window_size)
    }
}
