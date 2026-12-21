//! The renderers of [`crate::QRCode`].

// Index loops follow the grid coordinates.
#![allow(clippy::needless_range_loop)]

mod ansi;
mod html;
#[cfg(feature = "png")]
mod png;
mod svg;

pub use ansi::AnsiOptions;
#[cfg(feature = "png")]
pub use png::{Png, PngColor, PngOptions};
pub use svg::{Color, SvgOptions, sym};
