// Ported from rqrcode_core 2.1.0, lib/rqrcode_core/qrcode/qr_segment.rb
// Copyright (c) 2008 Duncan Robertson. MIT License, see LICENSE.

use super::qr_8bit_byte::QR8bitByte;
use super::qr_alphanumeric::QRAlphanumeric;
use super::qr_bit_buffer::QRBitBuffer;
use super::qr_code::{QRMode, Result};
use super::qr_numeric::QRNumeric;
use super::qr_util::get_length_in_bits;

#[derive(Clone)]
pub(crate) struct QRSegment {
    pub(crate) data: Vec<u8>,
    pub(crate) mode: QRMode,
}

pub(crate) enum Writer {
    Number(QRNumeric),
    AlphaNumk(QRAlphanumeric),
    EightBitByte(QR8bitByte),
}

impl Writer {
    pub(crate) fn write(&self, buffer: &mut QRBitBuffer) -> Result<()> {
        match self {
            Writer::Number(w) => w.write(buffer),
            Writer::AlphaNumk(w) => w.write(buffer),
            Writer::EightBitByte(w) => w.write(buffer),
        }
    }
}

impl QRSegment {
    // ruby: QRSegment#initialize. `None` mode means auto-detect.
    pub(crate) fn new(data: &[u8], mode: Option<QRMode>) -> Self {
        let mode = mode.unwrap_or(if QRNumeric::valid_data(data) {
            QRMode::Number
        } else if QRAlphanumeric::valid_data(data) {
            QRMode::AlphaNumk
        } else {
            QRMode::EightBitByte
        });
        Self {
            data: data.to_vec(),
            mode,
        }
    }

    pub(crate) fn size(&self, version: usize) -> Result<usize> {
        Ok(4 + self.header_size(version)? + self.content_size())
    }

    fn header_size(&self, version: usize) -> Result<usize> {
        get_length_in_bits(self.mode, version)
    }

    // ruby: QRSegment#content_size (data_length is the byte size)
    fn content_size(&self) -> usize {
        let data_length = self.data.len();
        let (chunk_size, bit_length, extra) = match self.mode {
            QRMode::Number => (3, 10, QRNumeric::get_bit_length(data_length % 3)),
            QRMode::AlphaNumk => (2, 11, 6),
            QRMode::EightBitByte => (1, 8, 0),
        };
        (data_length / chunk_size) * bit_length
            + if data_length % chunk_size == 0 {
                0
            } else {
                extra
            }
    }

    pub(crate) fn writer(&self) -> Result<Writer> {
        Ok(match self.mode {
            QRMode::Number => Writer::Number(QRNumeric::new(&self.data)?),
            QRMode::AlphaNumk => Writer::AlphaNumk(QRAlphanumeric::new(&self.data)?),
            QRMode::EightBitByte => Writer::EightBitByte(QR8bitByte::new(&self.data)),
        })
    }
}
