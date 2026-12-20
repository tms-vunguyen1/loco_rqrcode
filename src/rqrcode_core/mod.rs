//! Port of the `rqrcode_core` gem: the QR encoder itself.

// Index loops are kept to mirror the Ruby source line by line.
#![allow(clippy::needless_range_loop)]

mod qr_8bit_byte;
mod qr_alphanumeric;
mod qr_bit_buffer;
mod qr_code;
mod qr_math;
mod qr_multi;
mod qr_numeric;
mod qr_polynomial;
mod qr_rs_block;
mod qr_segment;
mod qr_util;

pub use qr_code::{Data, Error, Level, Mode, QRCode, QRCodeOptions, Result, Segment, ToSOptions};
