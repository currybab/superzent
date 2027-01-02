const ESCAPE: u8 = 0x1b;
const CANCEL: u8 = 0x18;
const SUBSTITUTE: u8 = 0x1a;

/// Base64 bytes accepted for one image. A program can print anything, so this has to be bounded.
const MAX_PAYLOAD_BYTES: usize = 32 * 1024 * 1024;

/// The box, in cells, that an image is scaled to fit.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Placement {
    pub columns: u32,
    pub rows: u32,
}

#[derive(Debug, PartialEq, Eq)]
pub(crate) enum Command {
    Transmit {
        id: u32,
        placement: Option<Placement>,
        /// Base64-encoded PNG.
        payload: Vec<u8>,
    },
    Place {
        id: u32,
        placement: Placement,
    },
    RemovePlacement {
        id: u32,
    },
    Delete {
        id: u32,
    },
}

#[derive(Default)]
enum State {
    #[default]
    Ground,
    Escape,
    ApplicationCommand,
    Graphics,
    GraphicsEscape,
}

/// Picks graphics commands out of terminal output, which may be split at any byte.
#[derive(Default)]
pub(crate) struct Scanner {
    state: State,
    body: Vec<u8>,
    transmission: Option<Transmission>,
}

struct Transmission {
    control: Control,
    payload: Vec<u8>,
    /// Unsupported or oversized images are still followed to their last chunk, so that the
    /// remaining chunks are not mistaken for something else.
    rejected: bool,
}

impl Scanner {
    pub(crate) fn scan(&mut self, mut bytes: &[u8], on_command: &mut impl FnMut(Command)) {
        while let Some((&byte, rest)) = bytes.split_first() {
            match self.state {
                State::Ground => match memchr::memchr(ESCAPE, bytes) {
                    Some(position) => {
                        self.state = State::Escape;
                        bytes = bytes.get(position + 1..).unwrap_or_default();
                    }
                    None => return,
                },
                State::Escape => {
                    self.state = match byte {
                        b'_' => State::ApplicationCommand,
                        ESCAPE => State::Escape,
                        _ => State::Ground,
                    };
                    bytes = rest;
                }
                State::ApplicationCommand => {
                    self.state = match byte {
                        b'G' => State::Graphics,
                        ESCAPE => State::Escape,
                        _ => State::Ground,
                    };
                    self.body.clear();
                    bytes = rest;
                }
                State::Graphics => {
                    let end =
                        memchr::memchr3(ESCAPE, CANCEL, SUBSTITUTE, bytes).unwrap_or(bytes.len());
                    let (body, rest) = bytes.split_at(end);
                    // One byte over the limit is enough for `finish` to see that it was exceeded.
                    let room = (MAX_PAYLOAD_BYTES + 1).saturating_sub(self.body.len());
                    self.body
                        .extend_from_slice(body.get(..room).unwrap_or(body));
                    bytes = match rest.split_first() {
                        Some((&terminator, rest)) => {
                            self.state = if terminator == ESCAPE {
                                State::GraphicsEscape
                            } else {
                                State::Ground
                            };
                            rest
                        }
                        None => return,
                    };
                }
                State::GraphicsEscape => {
                    if byte == b'\\' {
                        self.finish(on_command);
                        self.state = State::Ground;
                        bytes = rest;
                    } else {
                        self.state = State::Escape;
                    }
                }
            }
        }
    }

    fn finish(&mut self, on_command: &mut impl FnMut(Command)) {
        let body = std::mem::take(&mut self.body);
        let is_truncated = body.len() > MAX_PAYLOAD_BYTES;
        let separator = memchr::memchr(b';', &body);
        let (control, payload) = match separator {
            Some(separator) => (
                body.get(..separator).unwrap_or_default(),
                body.get(separator + 1..).unwrap_or_default(),
            ),
            None => (body.as_slice(), [].as_slice()),
        };
        let control = Control::parse(control);

        let mut transmission = match self.transmission.take() {
            Some(transmission) if control.is_continuation => transmission,
            _ => match control.action {
                b't' | b'T' => Transmission {
                    control,
                    payload: Vec::new(),
                    rejected: !control.is_supported_transmission(),
                },
                _ => {
                    if let Some(command) = control.command() {
                        on_command(command);
                    }
                    return;
                }
            },
        };

        if is_truncated || transmission.payload.len() + payload.len() > MAX_PAYLOAD_BYTES {
            transmission.rejected = true;
        }
        if transmission.rejected {
            transmission.payload = Vec::new();
        } else {
            transmission.payload.extend_from_slice(payload);
        }

        if control.more {
            self.transmission = Some(transmission);
        } else if !transmission.rejected {
            on_command(Command::Transmit {
                id: transmission.control.id,
                placement: transmission.control.placement(),
                payload: transmission.payload,
            });
        }
    }
}

#[derive(Clone, Copy)]
struct Control {
    action: u8,
    delete: u8,
    format: u32,
    medium: u8,
    compressed: bool,
    id: u32,
    columns: u32,
    rows: u32,
    more: bool,
    virtual_placement: bool,
    /// Every chunk after the first carries only `m` and, optionally, `q`.
    is_continuation: bool,
}

impl Control {
    fn parse(control: &[u8]) -> Self {
        let mut parsed = Self {
            action: b't',
            delete: b'a',
            format: 32,
            medium: b'd',
            compressed: false,
            id: 0,
            columns: 0,
            rows: 0,
            more: false,
            virtual_placement: false,
            is_continuation: true,
        };
        for pair in control.split(|byte| *byte == b',') {
            let [key, b'=', value @ ..] = pair else {
                continue;
            };
            let letter = value.first().copied().unwrap_or_default();
            let number = std::str::from_utf8(value)
                .ok()
                .and_then(|value| value.parse::<u32>().ok())
                .unwrap_or_default();
            match key {
                b'a' => parsed.action = letter,
                b'd' => parsed.delete = letter,
                b'f' => parsed.format = number,
                b't' => parsed.medium = letter,
                b'o' => parsed.compressed = true,
                b'i' => parsed.id = number,
                b'c' => parsed.columns = number,
                b'r' => parsed.rows = number,
                b'm' => parsed.more = number == 1,
                b'U' => parsed.virtual_placement = number == 1,
                _ => {}
            }
            if !matches!(key, b'm' | b'q') {
                parsed.is_continuation = false;
            }
        }
        parsed
    }

    /// Only images sent inline are accepted. The other media name a file or shared memory object
    /// for the terminal to open, which would let program output make us read local files.
    fn is_supported_transmission(&self) -> bool {
        self.id != 0
            && self.format == 100
            && self.medium == b'd'
            && !self.compressed
            && (self.action == b't' || self.virtual_placement)
    }

    fn placement(&self) -> Option<Placement> {
        (self.virtual_placement && self.columns > 0 && self.rows > 0).then_some(Placement {
            columns: self.columns,
            rows: self.rows,
        })
    }

    fn command(&self) -> Option<Command> {
        let id = self.id;
        if id == 0 {
            return None;
        }
        match (self.action, self.delete) {
            (b'p', _) => self
                .placement()
                .map(|placement| Command::Place { id, placement }),
            (b'd', b'i') => Some(Command::RemovePlacement { id }),
            (b'd', b'I') => Some(Command::Delete { id }),
            _ => None,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn scan_in_pieces(bytes: &[u8], piece_length: usize) -> Vec<Command> {
        let mut scanner = Scanner::default();
        let mut commands = Vec::new();
        for piece in bytes.chunks(piece_length) {
            scanner.scan(piece, &mut |command| commands.push(command));
        }
        commands
    }

    fn scan(bytes: &[u8]) -> Vec<Command> {
        scan_in_pieces(bytes, bytes.len())
    }

    const PLACEMENT: Placement = Placement {
        columns: 16,
        rows: 8,
    };

    #[test]
    fn joins_chunks_however_the_output_is_split() {
        let output = b"before\x1b[1m\x1b_Ga=T,U=1,q=2,f=100,i=7,c=16,r=8,p=1,m=1;AAAA\x1b\\\
            \x1b_Gm=1,q=2;BBBB\x1b\\\x1b_Gm=0,q=2;CC==\x1b\\after\
            \x1b_Ga=p,U=1,q=2,i=7,c=16,r=8,p=1\x1b\\";
        let expected = [
            Command::Transmit {
                id: 7,
                placement: Some(PLACEMENT),
                payload: b"AAAABBBBCC==".to_vec(),
            },
            Command::Place {
                id: 7,
                placement: PLACEMENT,
            },
        ];
        for piece_length in 1..=output.len() {
            assert_eq!(scan_in_pieces(output, piece_length), expected);
        }
    }

    #[test]
    fn ignores_images_that_are_not_sent_inline_or_not_placeholders() {
        for control in [
            "a=T,U=1,f=100,t=f,i=7,c=1,r=1",
            "a=T,U=1,f=100,t=t,i=7,c=1,r=1",
            "a=T,U=1,f=100,t=s,i=7,c=1,r=1",
            "a=T,f=100,i=7,c=1,r=1",
            "a=T,U=1,f=100,c=1,r=1",
            "a=T,U=1,f=24,i=7,c=1,r=1",
            "a=q,f=24,s=1,v=1,i=31",
        ] {
            let output = format!("\x1b_G{control},m=1;AAAA\x1b\\\x1b_Gm=0;BBBB\x1b\\");
            assert_eq!(scan(output.as_bytes()), [], "{control}");
        }
    }

    #[test]
    fn recovers_from_interrupted_sequences() {
        let place = b"\x1b_Ga=p,U=1,i=7,c=16,r=8\x1b\\";
        for interrupted in [
            b"\x1b_Ga=p,i=1\x18".as_slice(),
            b"\x1b_Ga=p,i=1",
            b"\x1b_Ga=T,U=1,f=100,i=1,m=1;AAAA\x1b\\",
            b"\x1b_other\x1b\\",
            b"\x1b",
        ] {
            let output = [interrupted, place].concat();
            assert_eq!(
                scan(&output),
                [Command::Place {
                    id: 7,
                    placement: PLACEMENT
                }]
            );
        }
    }

    #[test]
    fn drops_oversized_images() {
        let mut output = b"\x1b_Ga=T,U=1,f=100,i=7,c=1,r=1;".to_vec();
        output.resize(output.len() + MAX_PAYLOAD_BYTES + 1, b'A');
        output.extend(b"\x1b\\\x1b_Ga=d,d=I,i=7\x1b\\");
        // Not `assert_eq`, which would print the whole image
        assert!(scan(&output) == [Command::Delete { id: 7 }]);
    }
}
