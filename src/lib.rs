#![doc = include_str!("../README.md")]

mod export;

// The translated READMEs carry the same examples; run them as doctests too.
#[cfg(doctest)]
#[doc = include_str!("../README.ja.md")]
struct ReadmeJa;
#[cfg(doctest)]
#[doc = include_str!("../README.vi.md")]
struct ReadmeVi;
mod qrcode;
pub mod rqrcode_core;

pub use export::{AnsiOptions, Color, SvgOptions, sym};
#[cfg(feature = "png")]
pub use export::{Png, PngColor, PngOptions};
pub use qrcode::QRCode;
pub use rqrcode_core::{Data, Error, Level, Mode, QRCodeOptions, Result, Segment, ToSOptions};

#[doc(hidden)]
#[deprecated(since = "0.2.1", note = "no longer meaningful; will be removed")]
pub const RQRCODE_VERSION: &str = "3.2.0";
#[doc(hidden)]
#[deprecated(since = "0.2.1", note = "no longer meaningful; will be removed")]
pub const RQRCODE_CORE_VERSION: &str = "2.1.0";

/// Keyword-style options: `kw!{level: Level::M, size: 4}`. List only the
/// options to change; the rest keep their defaults. `kw!{}` means none.
///
/// Expands to a closure calling the option setters of the same name, so a
/// misspelt key is a compile error naming the options type.
#[macro_export]
macro_rules! kw {
    ($($key:ident : $value:expr),* $(,)?) => {
        |o| o $(.$key($value))*
    };
}
