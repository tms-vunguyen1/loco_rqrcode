//! Port of `RQRCode::Export`: the renderers mixed into `RQRCode::QRCode`.

// Index loops are kept to mirror the Ruby source line by line.
#![allow(clippy::needless_range_loop)]

mod ansi;
mod html;
mod svg;

pub use ansi::AnsiOptions;
pub use svg::{Color, SvgOptions, sym};
