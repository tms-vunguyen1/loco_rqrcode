// Ported from rqrcode 3.2.0, lib/rqrcode/qrcode/qrcode.rb
// Copyright (c) 2008 Duncan Robertson. MIT License, see LICENSE.

use crate::rqrcode_core::{self, Data, QRCodeOptions, Result, ToSOptions};

/// Port of `RQRCode::QRCode`: wraps the core code and adds the renderers.
pub struct QRCode {
    qrcode: rqrcode_core::QRCode,
}

impl QRCode {
    /// Ruby: `RQRCode::QRCode.new(data, size:, max_size:, level:, mode:)`.
    pub fn new(
        data: impl Into<Data>,
        options: impl FnOnce(QRCodeOptions) -> QRCodeOptions,
    ) -> Result<Self> {
        Ok(Self {
            qrcode: rqrcode_core::QRCode::new(data, options)?,
        })
    }

    /// Ruby: `qr.qrcode`.
    pub fn qrcode(&self) -> &rqrcode_core::QRCode {
        &self.qrcode
    }

    /// Ruby: `qr.modules` (deprecated there too).
    #[deprecated(note = "use qrcode().modules()")]
    pub fn modules(&self) -> &[Vec<bool>] {
        self.qrcode.modules()
    }

    /// Ruby: `qr.to_s(dark:, light:, quiet_zone_size:)`, delegated to the core.
    pub fn to_s(&self, options: impl FnOnce(ToSOptions) -> ToSOptions) -> String {
        self.qrcode.to_s(options)
    }
}
