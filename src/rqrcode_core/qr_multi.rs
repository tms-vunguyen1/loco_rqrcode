// Derived from rqrcode_core, Copyright (c) 2008 Duncan Robertson.
// MIT License, see LICENSE.

use super::qr_bit_buffer::QRBitBuffer;
use super::qr_code::Result;
use super::qr_segment::QRSegment;

pub(crate) struct QRMulti {
    data: Vec<QRSegment>,
}

impl QRMulti {
    pub(crate) fn new(data: Vec<QRSegment>) -> Self {
        Self { data }
    }

    // Writers are built lazily, so validation errors surface here.
    pub(crate) fn write(&self, buffer: &mut QRBitBuffer) -> Result<()> {
        for seg in &self.data {
            seg.writer()?.write(buffer)?;
        }
        Ok(())
    }
}
