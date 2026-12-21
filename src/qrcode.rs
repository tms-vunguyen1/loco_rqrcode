// Derived from rqrcode, Copyright (c) 2008 Duncan Robertson.
// MIT License, see LICENSE.

use crate::rqrcode_core::{self, Data, QRCodeOptions, Result, ToSOptions};

/// A QR code, with its renderers: `to_s`, `as_ansi`, `as_html`, `as_svg`, `as_png`.
pub struct QRCode {
    qrcode: rqrcode_core::QRCode,
}

impl QRCode {
    /// Encodes `data` with the options `size`, `max_size`, `level`, `mode`.
    pub fn new(
        data: impl Into<Data>,
        options: impl FnOnce(QRCodeOptions) -> QRCodeOptions,
    ) -> Result<Self> {
        Ok(Self {
            qrcode: rqrcode_core::QRCode::new(data, options)?,
        })
    }

    /// The encoded code: modules, version, mode, error correction level.
    pub fn qrcode(&self) -> &rqrcode_core::QRCode {
        &self.qrcode
    }

    /// The module matrix.
    #[deprecated(note = "use qrcode().modules()")]
    pub fn modules(&self) -> &[Vec<bool>] {
        self.qrcode.modules()
    }

    /// Plain text, one string per module; see [`rqrcode_core::QRCode::to_s`].
    pub fn to_s(&self, options: impl FnOnce(ToSOptions) -> ToSOptions) -> String {
        self.qrcode.to_s(options)
    }
}
