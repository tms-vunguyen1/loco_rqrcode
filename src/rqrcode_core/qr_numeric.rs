// Ported from rqrcode_core 2.1.0, lib/rqrcode_core/qrcode/qr_numeric.rb
// Copyright (c) 2008 Duncan Robertson. MIT License, see LICENSE.

use super::qr_bit_buffer::QRBitBuffer;
use super::qr_code::{Error, Result};

pub(crate) struct QRNumeric {
    data: Vec<u8>,
}

impl QRNumeric {
    pub(crate) fn new(data: &[u8]) -> Result<Self> {
        if !Self::valid_data(data) {
            return Err(Error::Argument(format!(
                "Not a numeric string `{}`",
                String::from_utf8_lossy(data)
            )));
        }
        Ok(Self {
            data: data.to_vec(),
        })
    }

    // Digits are single-byte, so checking bytes equals Ruby's `data.chars` check.
    pub(crate) fn valid_data(data: &[u8]) -> bool {
        data.iter().all(u8::is_ascii_digit)
    }

    pub(crate) fn write(&self, buffer: &mut QRBitBuffer) -> Result<()> {
        buffer.numeric_encoding_start(self.data.len())?;
        for chars in self.data.chunks(3) {
            let code: u32 = chars
                .iter()
                .fold(0, |acc, b| acc * 10 + u32::from(b - b'0'));
            buffer.put(code, Self::get_bit_length(chars.len()));
        }
        Ok(())
    }

    // ruby: NUMBER_LENGTH
    pub(crate) fn get_bit_length(length: usize) -> usize {
        match length {
            3 => 10,
            2 => 7,
            1 => 4,
            _ => 0,
        }
    }
}
