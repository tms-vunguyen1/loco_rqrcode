// Derived from rqrcode, Copyright (c) 2008 Duncan Robertson.
// MIT License, see LICENSE.

use crate::QRCode;

const TABLE_OPEN: &str = "<table>";
const TABLE_CLOSE: &str = "</table>";
const TR_OPEN: &str = "<tr>";
const TR_CLOSE: &str = "</tr>";
const TD_BLACK: &str = r#"<td class="black"></td>"#;
const TD_WHITE: &str = r#"<td class="white"></td>"#;

impl QRCode {
    /// An HTML `<table>`, one `<td class="black">` or `<td class="white">` per module.
    pub fn as_html(&self) -> String {
        let modules = self.qrcode().modules();
        let n = modules.len();
        let mut result = String::with_capacity(n * n * 26 + n * 9 + 15);
        result.push_str(TABLE_OPEN);
        for row in modules {
            result.push_str(TR_OPEN);
            for &dark in row {
                result.push_str(if dark { TD_BLACK } else { TD_WHITE });
            }
            result.push_str(TR_CLOSE);
        }
        result.push_str(TABLE_CLOSE);
        result
    }
}
