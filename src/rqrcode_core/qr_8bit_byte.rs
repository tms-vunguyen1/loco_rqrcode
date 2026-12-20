// Ported from rqrcode_core 2.1.0, lib/rqrcode_core/qrcode/qr_8bit_byte.rb
// Copyright (c) 2008 Duncan Robertson. MIT License, see LICENSE.

use super::qr_bit_buffer::QRBitBuffer;
use super::qr_code::Result;

pub(crate) struct QR8bitByte {
    data: Vec<u8>,
}

impl QR8bitByte {
    pub(crate) fn new(data: &[u8]) -> Self {
        Self {
            data: data.to_vec(),
        }
    }

    pub(crate) fn write(&self, buffer: &mut QRBitBuffer) -> Result<()> {
        buffer.byte_encoding_start(self.data.len())?;
        for b in &self.data {
            buffer.put(u32::from(*b), 8);
        }
        Ok(())
    }
}
