# loco_rqrcode

[![crates.io](https://img.shields.io/crates/v/loco_rqrcode.svg)](https://crates.io/crates/loco_rqrcode)
[![docs.rs](https://img.shields.io/docsrs/loco_rqrcode)](https://docs.rs/loco_rqrcode)
[![CI](https://github.com/tms-vunguyen1/loco_rqrcode/actions/workflows/ci.yml/badge.svg)](https://github.com/tms-vunguyen1/loco_rqrcode/actions/workflows/ci.yml)
[![MSRV](https://img.shields.io/crates/msrv/loco_rqrcode)](https://crates.io/crates/loco_rqrcode)
[![Downloads](https://img.shields.io/crates/d/loco_rqrcode)](https://crates.io/crates/loco_rqrcode)
[![License: MIT](https://img.shields.io/crates/l/loco_rqrcode)](https://github.com/tms-vunguyen1/loco_rqrcode/blob/main/LICENSE)

**English** · [日本語](https://github.com/tms-vunguyen1/loco_rqrcode/blob/main/README.ja.md) · [Tiếng Việt](https://github.com/tms-vunguyen1/loco_rqrcode/blob/main/README.vi.md)

**loco_rqrcode** is a Rust library for creating QR codes and rendering them as SVG,
PNG, HTML, ANSI terminal output or plain text. It has a small, option-based API:
build a code with `QRCode::new`, then call the renderer you need, passing only the
options you want to change.

Built with [Loco](https://loco.rs) apps in mind, it works in any Rust project. The
core has no dependencies; PNG support adds `miniz_oxide`. Inspired by the
[rqrcode](https://github.com/whomwah/rqrcode) Ruby gem.

## Installing

Add this to your application's `Cargo.toml`:

```toml
[dependencies]
loco_rqrcode = "0.2"
```

or run:

```sh
cargo add loco_rqrcode
```

To leave out PNG support and its dependencies:

```toml
[dependencies]
loco_rqrcode = { version = "0.2", default-features = false }
```

## Basic usage example

```rust
use loco_rqrcode::{QRCode, kw};

fn main() -> Result<(), loco_rqrcode::Error> {
    let qr = QRCode::new("https://kyan.com", kw! {})?;

    println!("{}", qr.to_s(kw! {}));
    // to_s(kw!{dark: "x", light: " "}) // defaults
    Ok(())
}
```

```text
xxxxxxx xxxxxxx  xxx  xxxxxxx
x     x  x  xxx   xx  x     x
x xxx x xx x x     xx x xxx x
x xxx x      xx xx xx x xxx x
x xxx x x x       xxx x xxx x
x     x  xxx x xx x x x     x
...
```

Easy, but unlikely to be readable by a scanner: for that, use one of the
[render types](#render-types) below.

`kw!{...}` is how options are written: list only the options you want to change,
everything else keeps its default. A misspelt option name is a compile error.
`kw!{}` means "no options".

### Advanced options

These are the QR code generation options. If you only need the data structure,
use `qr.qrcode()` (or `loco_rqrcode::rqrcode_core::QRCode` directly).

```text
QRCode::new(data, kw!{...}) -> Result<QRCode, Error>

  data - what to encode: a &str / String / &[u8] / Vec<u8>, or segments
         (an array, slice or Vec of Segment { data, mode })

  size - the size (usize) of the QR code, 1..=40
         (defaults to the smallest size needed to encode the data)

  max_size - the maximum size (usize) to pick automatically
         (default 40)

  level - the error correction level, can be:
    * Level::L  7% of code can be restored
    * Level::M 15% of code can be restored
    * Level::Q 25% of code can be restored
    * Level::H 30% of code can be restored (default Level::H)

  mode - the mode of the QR code (defaults to Number, Alphanumeric or Byte8bit,
         depending on the input data; only used when data is not segments):
    * Mode::Number
    * Mode::Alphanumeric
    * Mode::Byte8bit
```

Example

```rust
use loco_rqrcode::{Level, Mode, QRCode, Segment, kw};

fn main() -> Result<(), loco_rqrcode::Error> {
    let simple_qrcode = QRCode::new(
        "https://kyan.com",
        kw! {size: 2, level: Level::M, mode: Mode::Byte8bit},
    )?;

    let segment_qrcode = QRCode::new([Segment { data: "foo", mode: Mode::Byte8bit }], kw! {})?;

    let multi_qrcode = QRCode::new(
        [
            Segment { data: "foo", mode: Mode::Byte8bit },
            Segment { data: "BAR1", mode: Mode::Alphanumeric },
        ],
        kw! {},
    )?;

    // The data structure: modules, version, mode, error correction level
    let core = multi_qrcode.qrcode();
    println!("version {} with {} modules per side", core.version(), core.module_count());
    println!("dark at (0, 0)? {}", core.checked(0, 0)?);
    let _ = (simple_qrcode, segment_qrcode, core.modules());
    Ok(())
}
```

## Render types

Each renderer has its own set of options.

### `as_svg`

The SVG renderer produces a stand-alone SVG as a `String`.

```text
Options:

offset          - Padding around the QR Code in pixels
                  (default 0)
offset_x        - X Padding around the QR Code in pixels
                  (default offset)
offset_y        - Y Padding around the QR Code in pixels
                  (default offset)
fill            - Background color e.g "ffffff" or sym("white") or sym("currentColor")
                  (default none)
color           - Foreground color e.g "000" or sym("black") or sym("currentColor")
                  (default "000")
module_size     - The Pixel size of each module
                  (default 11)
shape_rendering - SVG Attribute: auto | optimizeSpeed | crispEdges | geometricPrecision
                  (default crispEdges)
standalone      - Whether to make this a full SVG file, or only an svg to embed in other svg
                  (default true)
use_path        - Use <path> to render SVG rather than <rect> to significantly reduce size
                  (default false)
viewbox         - Replace the `svg.width` and `svg.height` attribute with `svg.viewBox` to
                  allow CSS scaling
                  (default false)
svg_attributes  - Custom <svg> attributes as ordered (key, value) pairs. Existing
                  attributes will remain.
                  (default none)
```

A string colour is a hex colour and gets a `#` prefix; `sym("name")` is a named
colour (or `currentColor`) used as is.

Example

```rust
use loco_rqrcode::{QRCode, kw};

fn main() -> Result<(), loco_rqrcode::Error> {
    let qrcode = QRCode::new("http://github.com/", kw! {})?;

    // NOTE: showing with default options specified explicitly
    let svg = qrcode.as_svg(kw! {
        color: "000",
        shape_rendering: "crispEdges",
        module_size: 11,
        standalone: true,
        use_path: true,
    });
    std::fs::write(std::env::temp_dir().join("github-qrcode.svg"), svg).unwrap();
    Ok(())
}
```

![QR code with github url](https://raw.githubusercontent.com/tms-vunguyen1/loco_rqrcode/main/assets/github-qrcode.svg)

### `as_png`

Renders a `Png`, an image in memory that you read pixel by pixel (`width()`,
`height()`, `pixels()`, `get_pixel(x, y)`), encode with `to_s()` / `to_blob()`, or
`save(path)`. It needs the `png` feature, which is on by default.

```text
Options:

fill  - Background colour (default "white")
color - Foreground colour (default "black")
file  - Also save the image to this path, as 1-bit grayscale
compression - Zlib level 0..=9 used for `file`
              (default 6)

There are two sizing algorithms.

* Original that can result in blurry and hard to scan images
* Google's Chart API inspired sizing that resizes the module size to fit within the given image size.

The Google one is used when no options are given or when the size option is used.

*Google Sizing*

size            - Total size of PNG in pixels. The module size is calculated so it fits.
                  (default 120)
border_modules  - Width of white border around the modules.
                  (default 4)

-- DONT USE border_modules OPTION UNLESS YOU KNOW ABOUT THE QUIET ZONE NEEDS OF QR CODES --

*Original Sizing*

module_px_size    - Pixels per module
                    (default 6)
border_modules    - Width of the border, in modules
                    (default 4)
resize_gte_to     - Pick module_px_size so the image is at least this many pixels
resize_exactly_to - Resize the finished image to exactly this many pixels
                    (nearest neighbour)
```

Example

```rust
use loco_rqrcode::{QRCode, kw};

fn main() -> Result<(), loco_rqrcode::Error> {
    let qrcode = QRCode::new("http://github.com/", kw! {})?;

    // NOTE: showing with default options specified explicitly
    let png = qrcode.as_png(kw! {
        border_modules: 4,
        color: "black",
        fill: "white",
        module_px_size: 6,
        size: 120,
    })?;

    assert_eq!((png.width(), png.height()), (120, 120));
    std::fs::write(std::env::temp_dir().join("github-qrcode.png"), png.to_s()).unwrap();
    Ok(())
}
```

![QR code with github url](https://raw.githubusercontent.com/tms-vunguyen1/loco_rqrcode/main/assets/github-qrcode.png)

Colours can be written like this:

```rust
use loco_rqrcode::{QRCode, kw};

fn main() -> Result<(), loco_rqrcode::Error> {
    let qr = QRCode::new("http://github.com/", kw! {})?;
    qr.as_png(kw! {color: "red"})?;                // a name: "red", "Light Blue @ 0.5"
    qr.as_png(kw! {color: "#fc0000"})?;            // hex: "#fc0000", "fc0", "#fc000080"
    qr.as_png(kw! {color: 0xfc0000ffu32})?;        // 0xRRGGBBAA
    qr.as_png(kw! {color: ("red", 128)})?;         // a colour and an alpha
    qr.as_png(kw! {color: (252, 0, 0)})?;          // RGB
    qr.as_png(kw! {fill: (255, 255, 255, 0)})?;    // RGBA
    Ok(())
}
```

A string of digits is a decimal integer: `"000"` is `0`, a transparent black, not
`#000`. Write `"#000"` for black.

`to_s()` and `save()` write lossless PNGs: 1-bit grayscale when the image is only black
and white, 8-bit RGBA otherwise. `file` always writes 1-bit grayscale (a pixel is
white when the top bit of its blue channel is set), so a light colour can come out
white: use `png.save(path)` to keep colours.

### `as_html`

The HTML renderer produces a `<table>` with one `<td class="black">` or
`<td class="white">` per module. Style the two classes in your own CSS. It takes no
options.

Example

```rust
use loco_rqrcode::{QRCode, kw};

fn main() -> Result<(), loco_rqrcode::Error> {
    let qrcode = QRCode::new("http://github.com/", kw! {})?;
    let html = qrcode.as_html();
    assert!(html.starts_with(r#"<table><tr><td class="black"></td>"#));
    Ok(())
}
```

### `as_ansi`

The ANSI renderer produces a string with ANSI color codes, to print in a terminal.

```text
Options:

light           - Foreground ANSI code
                  (default "\x1b[47m")
dark            - Background ANSI code
                  (default "\x1b[40m")
fill_character  - The written character
                  (default "  ")
quiet_zone_size - Padding around the edge
                  (default 4)
```

Example

```rust
use loco_rqrcode::{QRCode, kw};

fn main() -> Result<(), loco_rqrcode::Error> {
    let qrcode = QRCode::new("http://github.com/", kw! {})?;

    // NOTE: showing with default options specified explicitly
    let ansi = qrcode.as_ansi(kw! {
        light: "\x1b[47m",
        dark: "\x1b[40m",
        fill_character: "  ",
        quiet_zone_size: 4,
    });
    print!("{ansi}");
    Ok(())
}
```

### `to_s`

Plain text, one character per module, as in the [basic example](#basic-usage-example).

```text
Options:

dark            - The string for a dark module
                  (default "x")
light           - The string for a light module
                  (default " ")
quiet_zone_size - Padding around the edge, in modules
                  (default 0)
```

## Errors

`QRCode::new`, `checked` and `as_png` return `Result<_, loco_rqrcode::Error>`:
invalid input to them gives an error rather than a panic. The text, ANSI, HTML and
SVG renderers return a `String`.

| Variant | When |
|---|---|
| `Error::Argument(message)` | Invalid input: data that does not fit the chosen mode, a size out of range |
| `Error::RunTime(message)` | The data does not fit: too long for `size`, or for any size up to `max_size` |
| `Error::Png(message)` | From `as_png`: an unknown colour, `resize_exactly_to: 0`, a size too large, an I/O error writing `file` |

`Error` is `#[non_exhaustive]`, so a `match` on it needs a `_` arm.

```rust
use loco_rqrcode::{Error, Mode, QRCode, kw};

fn main() {
    match QRCode::new("abc", kw! {mode: Mode::Number}) {
        Err(Error::Argument(message)) => assert_eq!(message, "Not a numeric string `abc`"),
        Err(other) => panic!("unexpected: {other}"),
        Ok(_) => panic!("expected an error"),
    }

    let too_long = "x".repeat(40);
    let err = QRCode::new(too_long.as_str(), kw! {size: 1}).err().unwrap();
    assert_eq!(err.to_string(), "code length overflow. (332>72). (Try a larger size!)");
}
```

## Using it in Loco

```rust,ignore
use loco_rqrcode::{QRCode, kw};
use loco_rs::prelude::*;

pub async fn qr() -> Result<Response> {
    let qr = QRCode::new("https://loco.rs", kw! {}).map_err(Error::wrap)?;
    let svg = qr.as_svg(kw! {use_path: true, viewbox: true});
    Ok(([("content-type", "image/svg+xml")], svg).into_response())
}

pub fn routes() -> Routes {
    Routes::new().add("/qr", get(qr))
}
```

(Not run by `cargo test`, because this crate does not depend on Loco. It was
compile-checked against loco-rs 1.4.0.)

## Testing

`cargo test` checks the output in three ways:

- **Decoding.** Every generated code is read back with [rqrr](https://crates.io/crates/rqrr),
  an independent QR decoder, and must give back the input, version and error
  correction level: all 40 versions × 4 levels at full capacity (the 3 modes in turn), 300
  random inputs, multi-segment data. PNG images are scanned back the same way, and the
  tests require all 8 mask patterns to appear.
- **Rendering.** Each renderer's output is read back and compared with the module
  matrix (the SVG path is rasterised again), and the encoded PNGs are decoded with
  the [png](https://crates.io/crates/png) crate.
- **Snapshots.** A SHA-256 over a fixed set of codes, renderings and images pins
  the exact output, so any change to it is deliberate.

## Benchmark

`cargo bench`, Intel Core i5-8257U (1.4 GHz), macOS, Rust 1.98, release build. The
renderers render a 45-byte URL (version 6, level H).

| Case | Time |
|---|---|
| `new("hello")` | 151 µs |
| `new(URL)`, 45 bytes | 658 µs |
| `new`, 1000 bytes, level L | 3.94 ms |
| `to_s` | 24.7 µs |
| `as_ansi` | 45.9 µs |
| `as_html` | 4.60 µs |
| `as_svg` (rect) | 260 µs |
| `as_svg` (path) | 317 µs |
| `as_png` | 11.5 µs |
| `png.to_s()` | 81.8 µs |

## API documentation

[https://docs.rs/loco_rqrcode](https://docs.rs/loco_rqrcode)

## License

MIT. Inspired by [rqrcode](https://github.com/whomwah/rqrcode) and partly derived
from rqrcode, rqrcode_core (Copyright (c) 2008 Duncan Robertson) and chunky_png
(Copyright (c) 2010-2019 Willem van Bergen), all MIT. See
[LICENSE](https://github.com/tms-vunguyen1/loco_rqrcode/blob/main/LICENSE).

QR Code is a registered trademark of DENSO WAVE INCORPORATED.
