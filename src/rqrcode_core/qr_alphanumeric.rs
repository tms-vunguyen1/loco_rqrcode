// Ported from rqrcode_core 2.1.0, lib/rqrcode_core/qrcode/qr_alphanumeric.rb
// Copyright (c) 2008 Duncan Robertson. MIT License, see LICENSE.

use super::qr_bit_buffer::QRBitBuffer;
use super::qr_code::{Error, Result};

const ALPHANUMERIC: &[u8; 45] = b"0123456789ABCDEFGHIJKLMNOPQRSTUVWXYZ $%*+-./:";

pub(crate) struct QRAlphanumeric {
    data: Vec<u8>,
}

impl QRAlphanumeric {
    pub(crate) fn new(data: &[u8]) -> Result<Self> {
        if !Self::valid_data(data) {
            return Err(Error::Argument(format!(
                "Not a alpha numeric uppercase string `{}`",
                String::from_utf8_lossy(data)
            )));
        }
        Ok(Self {
            data: data.to_vec(),
        })
    }

    pub(crate) fn valid_data(data: &[u8]) -> bool {
        data.iter().all(|b| ALPHANUMERIC.contains(b))
    }

    fn index(b: u8) -> u32 {
        ALPHANUMERIC.iter().position(|c| *c == b).unwrap_or(0) as u32
    }

    pub(crate) fn write(&self, buffer: &mut QRBitBuffer) -> Result<()> {
        buffer.alphanumeric_encoding_start(self.data.len())?;
        for pair in self.data.chunks(2) {
            match pair {
                [a, b] => buffer.put(Self::index(*a) * 45 + Self::index(*b), 11),
                [a] => buffer.put(Self::index(*a), 6),
                _ => {}
            }
        }
        Ok(())
    }
}
