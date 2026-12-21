// Derived from rqrcode, Copyright (c) 2008 Duncan Robertson.
// MIT License, see LICENSE.

use crate::QRCode;

/// Options for `as_ansi`: `light`, `dark`, `fill_character`, `quiet_zone_size`.
#[derive(Default, Clone, Debug)]
pub struct AnsiOptions {
    light: Option<String>,
    dark: Option<String>,
    fill_character: Option<String>,
    quiet_zone_size: Option<usize>,
}

impl AnsiOptions {
    pub fn light(mut self, v: impl Into<String>) -> Self {
        self.light = Some(v.into());
        self
    }
    pub fn dark(mut self, v: impl Into<String>) -> Self {
        self.dark = Some(v.into());
        self
    }
    pub fn fill_character(mut self, v: impl Into<String>) -> Self {
        self.fill_character = Some(v.into());
        self
    }
    pub fn quiet_zone_size(mut self, v: usize) -> Self {
        self.quiet_zone_size = Some(v);
        self
    }
}

impl QRCode {
    /// Text with ANSI colours for a terminal. Defaults: `light` `"\x1b[47m"`,
    /// `dark` `"\x1b[40m"`, `fill_character` `"  "`, `quiet_zone_size` 4.
    pub fn as_ansi(&self, options: impl FnOnce(AnsiOptions) -> AnsiOptions) -> String {
        let options = options(AnsiOptions::default());
        let light = options.light.as_deref().unwrap_or("\x1b[47m");
        let dark = options.dark.as_deref().unwrap_or("\x1b[40m");
        let fill_character = options.fill_character.as_deref().unwrap_or("  ");
        let quiet_zone_size = options.quiet_zone_size.unwrap_or(4);

        let normal = "\x1b[m\n";
        let modules = self.qrcode().modules();
        let mut output: Vec<String> = Vec::with_capacity(modules.len());

        for row_modules in modules {
            let mut row = String::new();
            row.push_str(light);
            row.push_str(&fill_character.repeat(quiet_zone_size));
            let mut previous_dark = false;

            for &is_dark in row_modules {
                if is_dark {
                    if !previous_dark {
                        row.push_str(dark);
                        previous_dark = true;
                    }
                } else if previous_dark {
                    row.push_str(light);
                    previous_dark = false;
                }
                row.push_str(fill_character);
            }

            if previous_dark {
                row.push_str(light);
            }
            row.push_str(&fill_character.repeat(quiet_zone_size));
            row.push_str(normal);
            output.push(row);
        }

        // Width of a quiet row: every non-overlapping match of fill_character
        // in the first row, escape codes included.
        let width = output[0].matches(fill_character).count();

        let quiet_row = format!("{light}{}{normal}", fill_character.repeat(width));
        let quiet_rows = quiet_row.repeat(quiet_zone_size);

        format!("{quiet_rows}{}{quiet_rows}", output.concat())
    }
}
