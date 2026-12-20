// Ported from rqrcode_core 2.1.0, lib/rqrcode_core/qrcode/qr_bit_buffer.rb
// Copyright (c) 2008 Duncan Robertson. MIT License, see LICENSE.

use super::qr_code::{QRMode, Result};
use super::qr_util::get_length_in_bits;

const PAD0: u32 = 0xEC;
const PAD1: u32 = 0x11;

pub(crate) struct QRBitBuffer {
    version: usize,
    pub(crate) buffer: Vec<u32>,
    length: usize,
}

impl QRBitBuffer {
    pub(crate) fn new(version: usize) -> Self {
        Self {
            version,
            buffer: Vec::new(),
            length: 0,
        }
    }

    // ruby: QRBitBuffer#put (rszf on a non-negative value is a plain shift)
    pub(crate) fn put(&mut self, num: u32, length: usize) {
        for i in 0..length {
            self.put_bit((num >> (length - i - 1)) & 1 == 1);
        }
    }

    pub(crate) fn get_length_in_bits(&self) -> usize {
        self.length
    }

    pub(crate) fn put_bit(&mut self, bit: bool) {
        let buf_index = self.length / 8;
        if self.buffer.len() <= buf_index {
            self.buffer.push(0);
        }
        if bit {
            self.buffer[buf_index] |= 0x80 >> (self.length % 8);
        }
        self.length += 1;
    }

    fn encoding_start(&mut self, mode: QRMode, length: usize) -> Result<()> {
        self.put(mode as u32, 4);
        let bits = get_length_in_bits(mode, self.version)?;
        self.put(length as u32, bits);
        Ok(())
    }

    pub(crate) fn byte_encoding_start(&mut self, length: usize) -> Result<()> {
        self.encoding_start(QRMode::EightBitByte, length)
    }

    pub(crate) fn alphanumeric_encoding_start(&mut self, length: usize) -> Result<()> {
        self.encoding_start(QRMode::AlphaNumk, length)
    }

    pub(crate) fn numeric_encoding_start(&mut self, length: usize) -> Result<()> {
        self.encoding_start(QRMode::Number, length)
    }

    pub(crate) fn pad_until(&mut self, prefered_size: usize) {
        while self.get_length_in_bits() % 8 != 0 {
            self.put_bit(false);
        }
        while self.get_length_in_bits() < prefered_size {
            self.put(PAD0, 8);
            if self.get_length_in_bits() < prefered_size {
                self.put(PAD1, 8);
            }
        }
    }

    pub(crate) fn end_of_message(&mut self, max_data_bits: usize) {
        if self.get_length_in_bits() + 4 <= max_data_bits {
            self.put(0, 4);
        }
    }
}
