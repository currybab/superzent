//! Inline images for the terminal, layered on top of `alacritty_terminal` without modifying it.
//!
//! Implements the part of the kitty graphics protocol that Claude Code uses: PNGs sent inline and
//! shown through Unicode placeholders, which the grid stores and scrolls like any other text.
//! <https://sw.kovidgoyal.net/kitty/graphics-protocol/#unicode-placeholders>

// Only `GraphicsPty` produces commands, and it does not exist on Windows.
#[cfg_attr(not(unix), allow(dead_code))]
mod image_store;
mod placeholder;
#[cfg(unix)]
mod pty;
#[cfg_attr(not(unix), allow(dead_code))]
mod scanner;

pub use image_store::{GraphicsReceiver, GraphicsSink, ImageStore, StoredImage, channel};
pub use placeholder::{ImageFragment, PLACEHOLDER, image_fragments, strip_placeholders};
#[cfg(unix)]
pub use pty::GraphicsPty;
pub use scanner::Placement;
