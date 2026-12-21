// Ported from rqrcode 3.2.0, lib/rqrcode/export/png.rb, and the parts of
// chunky_png 1.4.0 it relies on: colour parsing (color.rb), the canvas and the
// nearest-neighbour resize (canvas/resampling.rb).
// rqrcode: Copyright (c) 2008 Duncan Robertson. MIT License.
// chunky_png: Copyright (c) 2010-2019 Willem van Bergen. MIT License. See LICENSE.

use std::path::{Path, PathBuf};

use crate::{Error, QRCode, Result};

/// A colour for `as_png`, parsed with ChunkyPNG's rules (`ChunkyPNG::Color(...)`):
///
/// | Ruby | Rust |
/// |---|---|
/// | `"red"`, `"Light Blue @ 0.5"`, `"#fc0000"`, `"fc0"`, `"123"` | `"red"` (any `&str`/`String`) |
/// | `0xff0000ff` | `0xff0000ffu32` |
/// | `["red", 128]` | `("red", 128)` |
/// | `[255, 0, 0]` | `(255, 0, 0)` |
/// | `[255, 0, 0, 128]` | `(255, 0, 0, 128)` |
///
/// As in ChunkyPNG, a string of digits is a decimal integer: `"000"` is
/// `0`, transparent black, not the hex colour `#000`.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum PngColor {
    Parse(String),
    Int(u32),
    WithAlpha(String, u8),
    Rgb(i64, i64, i64),
    Rgba(i64, i64, i64, i64),
}

impl From<&str> for PngColor {
    fn from(s: &str) -> Self {
        PngColor::Parse(s.into())
    }
}
impl From<String> for PngColor {
    fn from(s: String) -> Self {
        PngColor::Parse(s)
    }
}
impl From<u32> for PngColor {
    fn from(v: u32) -> Self {
        PngColor::Int(v)
    }
}
impl From<(&str, u8)> for PngColor {
    fn from((c, a): (&str, u8)) -> Self {
        PngColor::WithAlpha(c.into(), a)
    }
}
impl From<(i64, i64, i64)> for PngColor {
    fn from((r, g, b): (i64, i64, i64)) -> Self {
        PngColor::Rgb(r, g, b)
    }
}
impl From<(i64, i64, i64, i64)> for PngColor {
    fn from((r, g, b, a): (i64, i64, i64, i64)) -> Self {
        PngColor::Rgba(r, g, b, a)
    }
}

impl PngColor {
    // ruby: ChunkyPNG::Color(*args)
    fn value(&self) -> Result<u32> {
        match self {
            PngColor::Parse(s) => parse(s),
            PngColor::Int(v) => Ok(*v),
            PngColor::WithAlpha(s, a) => Ok((parse(s)? & 0xffffff00) | u32::from(*a)),
            PngColor::Rgb(r, g, b) => rgba(*r, *g, *b, 0xff),
            PngColor::Rgba(r, g, b, a) => rgba(*r, *g, *b, *a),
        }
    }
}

// ruby: Color.rgba; not in Ruby: components outside 0..=255 are an error
// instead of a pixel value that does not fit in 32 bits.
fn rgba(r: i64, g: i64, b: i64, a: i64) -> Result<u32> {
    let all = [r, g, b, a];
    if all.iter().any(|c| !(0..=255).contains(c)) {
        return Err(Error::Png(format!(
            "Colour components must be 0..=255: {all:?}"
        )));
    }
    Ok((r << 24 | g << 16 | b << 8 | a) as u32)
}

// ruby: ChunkyPNG::Color.parse, in the same order: digits, hex, HTML name.
fn parse(source: &str) -> Result<u32> {
    if !source.is_empty() && source.bytes().all(|b| b.is_ascii_digit()) {
        // Not in Ruby: an integer that does not fit in 32 bits is an error.
        return source
            .parse::<u32>()
            .map_err(|_| Error::Png(format!("Colour {source} does not fit in 32 bits")));
    }
    if let Some(v) = from_hex(source) {
        return Ok(v);
    }
    if let Some((name, opacity)) = html_color_parts(source) {
        let base: String = name.chars().filter(char::is_ascii_alphabetic).collect();
        let base = base.to_ascii_lowercase();
        return match PREDEFINED_COLORS.iter().find(|(n, _)| *n == base) {
            Some((_, v)) => Ok(v | opacity),
            None => Err(Error::Png(format!("Unknown color name {source}!"))),
        };
    }
    Err(Error::Png(format!(
        "Don't know how to create a color from {}!",
        ruby_inspect(source)
    )))
}

// ruby: HEX3_COLOR_REGEXP / HEX6_COLOR_REGEXP and Color.from_hex
fn from_hex(source: &str) -> Option<u32> {
    let s = source.strip_prefix('#').or_else(|| {
        source
            .strip_prefix("0x")
            .or_else(|| source.strip_prefix("0X"))
    });
    let s = s.unwrap_or(source);
    if !s.bytes().all(|b| b.is_ascii_hexdigit()) {
        return None;
    }
    match s.len() {
        3 => {
            let doubled: String = s.chars().flat_map(|c| [c, c]).collect();
            Some(u32::from_str_radix(&doubled, 16).ok()? << 8 | 0xff)
        }
        6 => Some(u32::from_str_radix(s, 16).ok()? << 8 | 0xff),
        8 => u32::from_str_radix(s, 16).ok(),
        _ => None,
    }
}

// ruby: HTML_COLOR_REGEXP = /^([a-z][a-z_ ]+[a-z])(?:\ ?\@\ ?(1\.0|0\.\d+))?$/i
// Returns the name part and the opacity byte ((x.to_f * 255.0).round, or 0xff).
fn html_color_parts(source: &str) -> Option<(&str, u32)> {
    let (name, opacity) = match source.find('@') {
        None => (source, 0xff),
        Some(at) => {
            let name = source[..at].strip_suffix(' ').unwrap_or(&source[..at]);
            let rest = &source[at + 1..];
            let num = rest.strip_prefix(' ').unwrap_or(rest);
            let valid = num == "1.0"
                || num
                    .strip_prefix("0.")
                    .is_some_and(|d| !d.is_empty() && d.bytes().all(|b| b.is_ascii_digit()));
            if !valid {
                return None;
            }
            (name, (num.parse::<f64>().ok()? * 255.0).round() as u32)
        }
    };
    let b = name.as_bytes();
    let ok = b.len() >= 3
        && b[0].is_ascii_alphabetic()
        && b[b.len() - 1].is_ascii_alphabetic()
        && b[1..b.len() - 1]
            .iter()
            .all(|c| c.is_ascii_alphabetic() || *c == b'_' || *c == b' ');
    ok.then_some((name, opacity))
}

// Ruby's String#inspect, for the characters a colour string can hold.
fn ruby_inspect(s: &str) -> String {
    let mut out = String::from("\"");
    for c in s.chars() {
        match c {
            '"' => out.push_str("\\\""),
            '\\' => out.push_str("\\\\"),
            '\n' => out.push_str("\\n"),
            '\t' => out.push_str("\\t"),
            '\r' => out.push_str("\\r"),
            '\x1b' => out.push_str("\\e"),
            c if c.is_control() => out.push_str(&format!("\\u{:04X}", c as u32)),
            c => out.push(c),
        }
    }
    out.push('"');
    out
}

const PREDEFINED_COLORS: [(&str, u32); 147] = [
    ("aliceblue", 0xf0f8ff00),
    ("antiquewhite", 0xfaebd700),
    ("aqua", 0x00ffff00),
    ("aquamarine", 0x7fffd400),
    ("azure", 0xf0ffff00),
    ("beige", 0xf5f5dc00),
    ("bisque", 0xffe4c400),
    ("black", 0x00000000),
    ("blanchedalmond", 0xffebcd00),
    ("blue", 0x0000ff00),
    ("blueviolet", 0x8a2be200),
    ("brown", 0xa52a2a00),
    ("burlywood", 0xdeb88700),
    ("cadetblue", 0x5f9ea000),
    ("chartreuse", 0x7fff0000),
    ("chocolate", 0xd2691e00),
    ("coral", 0xff7f5000),
    ("cornflowerblue", 0x6495ed00),
    ("cornsilk", 0xfff8dc00),
    ("crimson", 0xdc143c00),
    ("cyan", 0x00ffff00),
    ("darkblue", 0x00008b00),
    ("darkcyan", 0x008b8b00),
    ("darkgoldenrod", 0xb8860b00),
    ("darkgray", 0xa9a9a900),
    ("darkgrey", 0xa9a9a900),
    ("darkgreen", 0x00640000),
    ("darkkhaki", 0xbdb76b00),
    ("darkmagenta", 0x8b008b00),
    ("darkolivegreen", 0x556b2f00),
    ("darkorange", 0xff8c0000),
    ("darkorchid", 0x9932cc00),
    ("darkred", 0x8b000000),
    ("darksalmon", 0xe9967a00),
    ("darkseagreen", 0x8fbc8f00),
    ("darkslateblue", 0x483d8b00),
    ("darkslategray", 0x2f4f4f00),
    ("darkslategrey", 0x2f4f4f00),
    ("darkturquoise", 0x00ced100),
    ("darkviolet", 0x9400d300),
    ("deeppink", 0xff149300),
    ("deepskyblue", 0x00bfff00),
    ("dimgray", 0x69696900),
    ("dimgrey", 0x69696900),
    ("dodgerblue", 0x1e90ff00),
    ("firebrick", 0xb2222200),
    ("floralwhite", 0xfffaf000),
    ("forestgreen", 0x228b2200),
    ("fuchsia", 0xff00ff00),
    ("gainsboro", 0xdcdcdc00),
    ("ghostwhite", 0xf8f8ff00),
    ("gold", 0xffd70000),
    ("goldenrod", 0xdaa52000),
    ("gray", 0x80808000),
    ("grey", 0x80808000),
    ("green", 0x00800000),
    ("greenyellow", 0xadff2f00),
    ("honeydew", 0xf0fff000),
    ("hotpink", 0xff69b400),
    ("indianred", 0xcd5c5c00),
    ("indigo", 0x4b008200),
    ("ivory", 0xfffff000),
    ("khaki", 0xf0e68c00),
    ("lavender", 0xe6e6fa00),
    ("lavenderblush", 0xfff0f500),
    ("lawngreen", 0x7cfc0000),
    ("lemonchiffon", 0xfffacd00),
    ("lightblue", 0xadd8e600),
    ("lightcoral", 0xf0808000),
    ("lightcyan", 0xe0ffff00),
    ("lightgoldenrodyellow", 0xfafad200),
    ("lightgray", 0xd3d3d300),
    ("lightgrey", 0xd3d3d300),
    ("lightgreen", 0x90ee9000),
    ("lightpink", 0xffb6c100),
    ("lightsalmon", 0xffa07a00),
    ("lightseagreen", 0x20b2aa00),
    ("lightskyblue", 0x87cefa00),
    ("lightslategray", 0x77889900),
    ("lightslategrey", 0x77889900),
    ("lightsteelblue", 0xb0c4de00),
    ("lightyellow", 0xffffe000),
    ("lime", 0x00ff0000),
    ("limegreen", 0x32cd3200),
    ("linen", 0xfaf0e600),
    ("magenta", 0xff00ff00),
    ("maroon", 0x80000000),
    ("mediumaquamarine", 0x66cdaa00),
    ("mediumblue", 0x0000cd00),
    ("mediumorchid", 0xba55d300),
    ("mediumpurple", 0x9370d800),
    ("mediumseagreen", 0x3cb37100),
    ("mediumslateblue", 0x7b68ee00),
    ("mediumspringgreen", 0x00fa9a00),
    ("mediumturquoise", 0x48d1cc00),
    ("mediumvioletred", 0xc7158500),
    ("midnightblue", 0x19197000),
    ("mintcream", 0xf5fffa00),
    ("mistyrose", 0xffe4e100),
    ("moccasin", 0xffe4b500),
    ("navajowhite", 0xffdead00),
    ("navy", 0x00008000),
    ("oldlace", 0xfdf5e600),
    ("olive", 0x80800000),
    ("olivedrab", 0x6b8e2300),
    ("orange", 0xffa50000),
    ("orangered", 0xff450000),
    ("orchid", 0xda70d600),
    ("palegoldenrod", 0xeee8aa00),
    ("palegreen", 0x98fb9800),
    ("paleturquoise", 0xafeeee00),
    ("palevioletred", 0xd8709300),
    ("papayawhip", 0xffefd500),
    ("peachpuff", 0xffdab900),
    ("peru", 0xcd853f00),
    ("pink", 0xffc0cb00),
    ("plum", 0xdda0dd00),
    ("powderblue", 0xb0e0e600),
    ("purple", 0x80008000),
    ("red", 0xff000000),
    ("rosybrown", 0xbc8f8f00),
    ("royalblue", 0x4169e100),
    ("saddlebrown", 0x8b451300),
    ("salmon", 0xfa807200),
    ("sandybrown", 0xf4a46000),
    ("seagreen", 0x2e8b5700),
    ("seashell", 0xfff5ee00),
    ("sienna", 0xa0522d00),
    ("silver", 0xc0c0c000),
    ("skyblue", 0x87ceeb00),
    ("slateblue", 0x6a5acd00),
    ("slategray", 0x70809000),
    ("slategrey", 0x70809000),
    ("snow", 0xfffafa00),
    ("springgreen", 0x00ff7f00),
    ("steelblue", 0x4682b400),
    ("tan", 0xd2b48c00),
    ("teal", 0x00808000),
    ("thistle", 0xd8bfd800),
    ("tomato", 0xff634700),
    ("turquoise", 0x40e0d000),
    ("violet", 0xee82ee00),
    ("wheat", 0xf5deb300),
    ("white", 0xffffff00),
    ("whitesmoke", 0xf5f5f500),
    ("yellow", 0xffff0000),
    ("yellowgreen", 0x9acd3200),
];

/// Options for `as_png`, with rqrcode's names and defaults.
///
/// With no option at all, or with `size`, the image is sized like Google's
/// Chart API (`size`, `border_modules`). With any other option it uses the
/// original sizing (`module_px_size`, `border_modules`, `resize_gte_to`,
/// `resize_exactly_to`), exactly as in Ruby.
#[derive(Default, Clone, Debug)]
pub struct PngOptions {
    fill: Option<PngColor>,
    color: Option<PngColor>,
    size: Option<usize>,
    border_modules: Option<usize>,
    module_px_size: Option<usize>,
    resize_exactly_to: Option<usize>,
    resize_gte_to: Option<usize>,
    border: Option<usize>,
    file: Option<PathBuf>,
    compression: Option<u8>,
}

impl PngOptions {
    /// Background colour (default `"white"`).
    pub fn fill(mut self, v: impl Into<PngColor>) -> Self {
        self.fill = Some(v.into());
        self
    }
    /// Module colour (default `"black"`).
    pub fn color(mut self, v: impl Into<PngColor>) -> Self {
        self.color = Some(v.into());
        self
    }
    /// Total image size in pixels, Google sizing (default 120).
    pub fn size(mut self, v: usize) -> Self {
        self.size = Some(v);
        self
    }
    /// Quiet zone, in modules (default 4).
    pub fn border_modules(mut self, v: usize) -> Self {
        self.border_modules = Some(v);
        self
    }
    /// Pixels per module, original sizing (default 6).
    pub fn module_px_size(mut self, v: usize) -> Self {
        self.module_px_size = Some(v);
        self
    }
    /// Resize the finished image to exactly this many pixels (nearest neighbour).
    pub fn resize_exactly_to(mut self, v: usize) -> Self {
        self.resize_exactly_to = Some(v);
        self
    }
    /// Pick the module size so the image is at least this many pixels.
    pub fn resize_gte_to(mut self, v: usize) -> Self {
        self.resize_gte_to = Some(v);
        self
    }
    /// Documented by rqrcode but never read by it: passing it only switches
    /// to the original sizing, as any option other than `size` does.
    pub fn border(mut self, v: usize) -> Self {
        self.border = Some(v);
        self
    }
    /// Also save the image to this path, as 1-bit grayscale (rqrcode's
    /// `color_mode: ChunkyPNG::COLOR_GRAYSCALE, bit_depth: 1`).
    pub fn file(mut self, v: impl Into<PathBuf>) -> Self {
        self.file = Some(v.into());
        self
    }
    /// Zlib level 0..=9 for `file` (default 6, Zlib's default).
    pub fn compression(mut self, v: u8) -> Self {
        self.compression = Some(v);
        self
    }

    fn is_empty(&self) -> bool {
        self.fill.is_none()
            && self.color.is_none()
            && self.size.is_none()
            && self.border_modules.is_none()
            && self.module_px_size.is_none()
            && self.resize_exactly_to.is_none()
            && self.resize_gte_to.is_none()
            && self.border.is_none()
            && self.file.is_none()
            && self.compression.is_none()
    }
}

/// Port of `ChunkyPNG::Image`, what `as_png` returns: RGBA pixels, row by
/// row, each one `0xRRGGBBAA`.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Png {
    width: usize,
    height: usize,
    pixels: Vec<u32>,
}

impl Png {
    // Not in Ruby: sizes whose pixel count does not fit in memory are an
    // error here instead of a panic.
    fn new(width: usize, height: usize, fill: u32) -> Result<Self> {
        let mut pixels = alloc_pixels(width, height)?;
        pixels.resize(width * height, fill);
        Ok(Png {
            width,
            height,
            pixels,
        })
    }

    pub fn width(&self) -> usize {
        self.width
    }

    pub fn height(&self) -> usize {
        self.height
    }

    /// Ruby: `png.pixels`.
    pub fn pixels(&self) -> &[u32] {
        &self.pixels
    }

    /// Ruby: `png[x, y]`.
    pub fn get_pixel(&self, x: usize, y: usize) -> Option<u32> {
        (x < self.width && y < self.height).then(|| self.pixels[y * self.width + x])
    }

    /// Ruby: `png.to_s` / `png.to_blob`. Lossless: 1-bit grayscale when the
    /// image is only opaque black and white, 8-bit RGBA otherwise. (ChunkyPNG
    /// may pick another encoding, e.g. indexed; the pixels decoded are the same.)
    pub fn to_blob(&self) -> Vec<u8> {
        let gray = self
            .pixels
            .iter()
            .all(|p| *p == 0x000000ff || *p == 0xffffffff);
        encode(self, gray, DEFAULT_COMPRESSION)
    }

    /// Ruby: `png.to_s`, same as [`Png::to_blob`].
    pub fn to_s(&self) -> Vec<u8> {
        self.to_blob()
    }

    /// Ruby: `png.save(path)`, with the encoding of [`Png::to_blob`].
    pub fn save(&self, path: impl AsRef<Path>) -> Result<()> {
        write_file(path.as_ref(), &self.to_blob())
    }

    // ruby: Canvas::Resampling#steps_residues and #steps, with Ruby's
    // floored integer division (the offset is negative when enlarging).
    fn steps(width: usize, new_width: usize) -> Vec<i64> {
        let (width, new_width) = (width as i64, new_width as i64);
        let base_step = width / new_width;
        let err_step = (width % new_width) << 1;
        let denominator = new_width << 1;
        let mut index = (width - new_width).div_euclid(denominator);
        let mut err = (width - new_width).rem_euclid(denominator);
        let mut steps = Vec::with_capacity(new_width as usize);
        for _ in 0..new_width {
            let residue = (255.0 * err as f64 / denominator as f64).round() as i64;
            steps.push(index + (residue + 127) / 255);
            index += base_step;
            err += err_step;
            if err >= denominator {
                index += 1;
                err -= denominator;
            }
        }
        steps
    }

    // ruby: Canvas::Resampling#resample_nearest_neighbor (alias resize)
    fn resize(&self, new_width: usize, new_height: usize) -> Result<Png> {
        if new_width == 0 || new_height == 0 {
            return Err(Error::Png("divided by 0".into()));
        }
        // Allocated first: it rejects sizes too large for the i64 maths in steps().
        let mut pixels = alloc_pixels(new_width, new_height)?;
        let steps_x = Self::steps(self.width, new_width);
        let steps_y = Self::steps(self.height, new_height);
        let len = self.pixels.len() as i64;
        for &y in &steps_y {
            for &x in &steps_x {
                // ruby: @pixels[y * width + x], where a negative index counts
                // from the end. Not in Ruby: past either end it is nil there.
                let mut i = y * self.width as i64 + x;
                if i < 0 {
                    i += len;
                }
                let p = usize::try_from(i).ok().and_then(|i| self.pixels.get(i));
                pixels.push(*p.ok_or_else(|| Error::Png("resize read outside the image".into()))?);
            }
        }
        Ok(Png {
            width: new_width,
            height: new_height,
            pixels,
        })
    }
}

impl QRCode {
    /// Ruby: `as_png(fill:, color:, size:, border_modules:, module_px_size:,
    /// resize_exactly_to:, resize_gte_to:, file:, compression:)`.
    pub fn as_png(&self, options: impl FnOnce(PngOptions) -> PngOptions) -> Result<Png> {
        let options = options(PngOptions::default());
        let googleis = options.is_empty() || options.size.is_some();
        let fill = options
            .fill
            .clone()
            .unwrap_or_else(|| "white".into())
            .value()?;
        let color = options
            .color
            .clone()
            .unwrap_or_else(|| "black".into())
            .value()?;
        let border_modules = options.border_modules.unwrap_or(4);
        let module_count = self.qrcode().module_count();

        let (mut png, module_px_size, border_px) = if googleis {
            let total_image_size = options.size.unwrap_or(120);
            let module_px_size = total_image_size
                / border_modules
                    .checked_mul(2)
                    .and_then(|b| b.checked_add(module_count))
                    .ok_or_else(too_large)?;
            let img_size = module_px_size * module_count;
            let border_px = (total_image_size - img_size) / 2;
            (
                Png::new(total_image_size, total_image_size, fill)?,
                module_px_size,
                border_px,
            )
        } else {
            let total_border = border_modules.checked_mul(2).ok_or_else(too_large)?;
            let module_px_size = match options.resize_gte_to {
                Some(gte) => gte.div_ceil(
                    module_count
                        .checked_add(total_border)
                        .ok_or_else(too_large)?,
                ),
                None => options.module_px_size.unwrap_or(6),
            };
            let border_px = border_modules
                .checked_mul(module_px_size)
                .ok_or_else(too_large)?;
            let total = module_px_size
                .checked_mul(module_count)
                .and_then(|img| border_px.checked_mul(2)?.checked_add(img))
                .ok_or_else(too_large)?;
            (Png::new(total, total, fill)?, module_px_size, border_px)
        };

        for (x, row) in self.qrcode().modules().iter().enumerate() {
            for (y, &dark) in row.iter().enumerate() {
                if !dark {
                    continue;
                }
                for i in 0..module_px_size {
                    for j in 0..module_px_size {
                        let px = y * module_px_size + border_px + j;
                        let py = x * module_px_size + border_px + i;
                        png.pixels[py * png.width + px] = color;
                    }
                }
            }
        }

        if !googleis {
            if let Some(n) = options.resize_exactly_to {
                png = png.resize(n, n)?;
            }
        }

        if let Some(path) = &options.file {
            let level = options.compression.unwrap_or(DEFAULT_COMPRESSION);
            write_file(path, &encode(&png, true, level))?;
        }
        Ok(png)
    }
}

const DEFAULT_COMPRESSION: u8 = 6;

fn too_large() -> Error {
    Error::Png("PNG size is too large".into())
}

// An empty buffer able to hold width * height pixels, or an error when that
// count overflows or cannot be allocated.
fn alloc_pixels(width: usize, height: usize) -> Result<Vec<u32>> {
    let count = width
        .checked_mul(height)
        .filter(|n| *n <= isize::MAX as usize / 8)
        .ok_or_else(too_large)?;
    let mut pixels = Vec::new();
    pixels.try_reserve_exact(count).map_err(|_| too_large())?;
    Ok(pixels)
}

fn write_file(path: &Path, bytes: &[u8]) -> Result<()> {
    std::fs::write(path, bytes).map_err(|e| Error::Png(format!("{}: {e}", path.display())))
}

// A minimal PNG writer: no filtering, no interlacing. `gray` writes 1-bit
// grayscale with ChunkyPNG's rule (the top bit of the blue channel, which is
// what `file:` produces in Ruby); otherwise 8-bit RGBA.
fn encode(png: &Png, gray: bool, level: u8) -> Vec<u8> {
    let (bit_depth, color_type) = if gray { (1u8, 0u8) } else { (8, 6) };
    let mut raw = Vec::new();
    for row in png.pixels.chunks(png.width.max(1)).take(png.height) {
        raw.push(0); // filter: none
        if gray {
            for byte in row.chunks(8) {
                let mut b = 0u8;
                for (k, p) in byte.iter().enumerate() {
                    b |= (((p & 0xffff) >> 15) as u8) << (7 - k);
                }
                raw.push(b);
            }
        } else {
            for p in row {
                raw.extend_from_slice(&p.to_be_bytes());
            }
        }
    }

    let mut ihdr = Vec::with_capacity(13);
    ihdr.extend_from_slice(&(png.width as u32).to_be_bytes());
    ihdr.extend_from_slice(&(png.height as u32).to_be_bytes());
    ihdr.extend_from_slice(&[bit_depth, color_type, 0, 0, 0]);

    let mut out = b"\x89PNG\r\n\x1a\n".to_vec();
    chunk(&mut out, b"IHDR", &ihdr);
    chunk(
        &mut out,
        b"IDAT",
        &miniz_oxide::deflate::compress_to_vec_zlib(&raw, level.min(10)),
    );
    chunk(&mut out, b"IEND", &[]);
    out
}

fn chunk(out: &mut Vec<u8>, kind: &[u8; 4], data: &[u8]) {
    out.extend_from_slice(&(data.len() as u32).to_be_bytes());
    out.extend_from_slice(kind);
    out.extend_from_slice(data);
    let mut crc = !0u32;
    for &b in kind.iter().chain(data) {
        crc ^= u32::from(b);
        for _ in 0..8 {
            crc = if crc & 1 == 1 {
                (crc >> 1) ^ 0xedb8_8320
            } else {
                crc >> 1
            };
        }
    }
    out.extend_from_slice(&(!crc).to_be_bytes());
}
