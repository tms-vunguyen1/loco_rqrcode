# loco_rqrcode

[![crates.io](https://img.shields.io/crates/v/loco_rqrcode.svg)](https://crates.io/crates/loco_rqrcode)
[![docs.rs](https://img.shields.io/docsrs/loco_rqrcode)](https://docs.rs/loco_rqrcode)
[![CI](https://github.com/tms-vunguyen1/loco_rqrcode/actions/workflows/ci.yml/badge.svg)](https://github.com/tms-vunguyen1/loco_rqrcode/actions/workflows/ci.yml)
[![MSRV](https://img.shields.io/crates/msrv/loco_rqrcode)](https://crates.io/crates/loco_rqrcode)
[![Downloads](https://img.shields.io/crates/d/loco_rqrcode)](https://crates.io/crates/loco_rqrcode)
[![License: MIT](https://img.shields.io/crates/l/loco_rqrcode)](https://github.com/tms-vunguyen1/loco_rqrcode/blob/main/LICENSE)

[English](https://github.com/tms-vunguyen1/loco_rqrcode/blob/main/README.md) · [日本語](https://github.com/tms-vunguyen1/loco_rqrcode/blob/main/README.ja.md) · **Tiếng Việt**

**loco_rqrcode** là thư viện Rust để tạo mã QR và xuất ra SVG, PNG, HTML, terminal ANSI hoặc văn bản thuần. API gọn, dùng option: tạo mã bằng `QRCode::new`, gọi renderer cần dùng, và chỉ truyền những option muốn đổi.

Crate được làm với các app [Loco](https://loco.rs) làm mục tiêu, nhưng dùng được trong mọi project Rust. Phần lõi không có dependency nào; bật hỗ trợ PNG thì thêm `miniz_oxide`. Lấy cảm hứng từ gem Ruby [rqrcode](https://github.com/whomwah/rqrcode).

## Cài đặt

Thêm vào `Cargo.toml` của ứng dụng:

```toml
[dependencies]
loco_rqrcode = "0.2"
```

hoặc chạy:

```sh
cargo add loco_rqrcode
```

Muốn bỏ hỗ trợ PNG và các dependency của nó:

```toml
[dependencies]
loco_rqrcode = { version = "0.2", default-features = false }
```

## Cách dùng cơ bản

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

Cách này nhanh gọn nhưng máy quét khó đọc được, nên hãy dùng một trong các [renderer](#các-renderer) bên dưới.

`kw!{...}` là cách viết option: chỉ cần ghi các option muốn đổi, các option còn lại giữ giá trị mặc định. Gõ sai tên option sẽ báo lỗi compile. `kw!{}` nghĩa là "không có option nào".

### Option nâng cao

Đây là các option tạo mã QR. Nếu chỉ cần cấu trúc dữ liệu, dùng `qr.qrcode()` (hoặc dùng thẳng `loco_rqrcode::rqrcode_core::QRCode`).

```text
QRCode::new(data, kw!{...}) -> Result<QRCode, Error>

  data - dữ liệu cần mã hóa: &str / String / &[u8] / Vec<u8>, hoặc các segment
         (mảng, slice hoặc Vec gồm Segment { data, mode })

  size - kích thước (usize) của mã QR, từ 1 đến 40
         (mặc định là kích thước nhỏ nhất chứa vừa dữ liệu)

  max_size - kích thước lớn nhất (usize) được phép tự chọn
         (mặc định 40)

  level - mức sửa lỗi:
    * Level::L khôi phục được  7% mã
    * Level::M khôi phục được 15% mã
    * Level::Q khôi phục được 25% mã
    * Level::H khôi phục được 30% mã (mặc định Level::H)

  mode - mode của mã QR (mặc định là Number, Alphanumeric hoặc Byte8bit tùy dữ liệu
         đầu vào; chỉ dùng khi data không phải segment):
    * Mode::Number
    * Mode::Alphanumeric
    * Mode::Byte8bit
```

Ví dụ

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

## Các renderer

Mỗi renderer có bộ option riêng.

### `as_svg`

Xuất ra một file SVG hoàn chỉnh dưới dạng `String`.

```text
Option:

offset          - Khoảng đệm quanh mã QR, tính bằng pixel
                  (mặc định 0)
offset_x        - Khoảng đệm theo trục X, tính bằng pixel
                  (mặc định bằng offset)
offset_y        - Khoảng đệm theo trục Y, tính bằng pixel
                  (mặc định bằng offset)
fill            - Màu nền, ví dụ "ffffff", sym("white") hoặc sym("currentColor")
                  (mặc định không có)
color           - Màu module, ví dụ "000", sym("black") hoặc sym("currentColor")
                  (mặc định "000")
module_size     - Kích thước mỗi module, tính bằng pixel
                  (mặc định 11)
shape_rendering - Thuộc tính SVG: auto | optimizeSpeed | crispEdges | geometricPrecision
                  (mặc định crispEdges)
standalone      - Xuất file SVG đầy đủ, hay chỉ thẻ svg để nhúng vào SVG khác
                  (mặc định true)
use_path        - Vẽ bằng <path> thay cho <rect> để giảm mạnh dung lượng
                  (mặc định false)
viewbox         - Dùng svg.viewBox thay cho svg.width và svg.height để co giãn được
                  bằng CSS
                  (mặc định false)
svg_attributes  - Các thuộc tính <svg> thêm vào, dạng danh sách cặp (khóa, giá trị) có
                  thứ tự. Các thuộc tính sẵn có vẫn được giữ.
                  (mặc định không có)
```

Màu dạng chuỗi được hiểu là mã hex và được thêm `#` phía trước. `sym("name")` là tên màu (hoặc `currentColor`), được giữ nguyên.

Ví dụ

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

![Mã QR chứa URL github](https://raw.githubusercontent.com/tms-vunguyen1/loco_rqrcode/main/assets/github-qrcode.svg)

### `as_png`

Trả về một `Png`, tức một ảnh trong bộ nhớ: có thể đọc từng pixel (`width()`, `height()`, `pixels()`, `get_pixel(x, y)`), mã hóa bằng `to_s()` / `to_blob()`, hoặc lưu bằng `save(path)`. Cần feature `png`, feature này bật sẵn theo mặc định.

```text
Option:

fill  - Màu nền (mặc định "white")
color - Màu module (mặc định "black")
file  - Lưu thêm ảnh ra đường dẫn này, dạng xám 1-bit
compression - Mức nén Zlib 0..=9 dùng cho `file`
              (mặc định 6)

Có hai thuật toán tính kích thước.

* Kiểu gốc, có thể cho ảnh mờ, khó quét
* Kiểu Google Chart API, chọn kích thước module để vừa với kích thước ảnh đã cho

Kiểu Google được dùng khi không truyền option nào, hoặc khi có option size.

*Kiểu Google*

size            - Kích thước cả ảnh PNG, tính bằng pixel. Kích thước module được tính để vừa.
                  (mặc định 120)
border_modules  - Độ rộng viền trắng quanh các module, tính bằng số module
                  (mặc định 4)

-- ĐỪNG ĐỔI border_modules NẾU KHÔNG NẮM RÕ YÊU CẦU VỀ QUIET ZONE CỦA MÃ QR --

*Kiểu gốc*

module_px_size    - Số pixel cho mỗi module
                    (mặc định 6)
border_modules    - Độ rộng viền, tính bằng số module
                    (mặc định 4)
resize_gte_to     - Chọn module_px_size để ảnh có ít nhất ngần này pixel
resize_exactly_to - Resize ảnh đã vẽ về đúng ngần này pixel
                    (láng giềng gần nhất)
```

Ví dụ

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

![Mã QR chứa URL github](https://raw.githubusercontent.com/tms-vunguyen1/loco_rqrcode/main/assets/github-qrcode.png)

Màu viết theo các dạng sau:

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

Chuỗi chỉ gồm chữ số được hiểu là số nguyên thập phân: `"000"` là `0`, tức màu đen trong suốt, không phải `#000`. Muốn màu đen thì viết `"#000"`.

`to_s()` và `save()` ghi PNG không mất dữ liệu: xám 1-bit nếu ảnh chỉ có đen và trắng, ngược lại là RGBA 8-bit. `file` luôn ghi xám 1-bit (pixel là trắng khi bit cao nhất của kênh blue được bật), nên màu sáng có thể thành trắng: muốn giữ màu thì dùng `png.save(path)`.

### `as_html`

Xuất ra một `<table>`, mỗi module là một `<td class="black">` hoặc `<td class="white">`. Bạn tự định dạng hai class này bằng CSS của mình. Renderer này không có option.

Ví dụ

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

Xuất ra chuỗi có mã màu ANSI để in ra terminal.

```text
Option:

light           - Mã ANSI cho module sáng
                  (mặc định "\x1b[47m")
dark            - Mã ANSI cho module tối
                  (mặc định "\x1b[40m")
fill_character  - Ký tự được in ra
                  (mặc định "  ")
quiet_zone_size - Khoảng đệm quanh mã
                  (mặc định 4)
```

Ví dụ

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

Văn bản thuần, mỗi module là một ký tự, như trong [ví dụ cơ bản](#cách-dùng-cơ-bản).

```text
Option:

dark            - Chuỗi cho module tối
                  (mặc định "x")
light           - Chuỗi cho module sáng
                  (mặc định " ")
quiet_zone_size - Khoảng đệm quanh mã, tính bằng số module
                  (mặc định 0)
```

## Xử lý lỗi

`QRCode::new`, `checked` và `as_png` trả về `Result<_, loco_rqrcode::Error>`: đầu vào không hợp lệ cho các hàm này ra lỗi chứ không panic. Các renderer văn bản, ANSI, HTML và SVG trả về `String`.

| Variant | Khi nào |
|---|---|
| `Error::Argument(message)` | Đầu vào không hợp lệ: dữ liệu không hợp với mode đã chọn, kích thước ngoài phạm vi |
| `Error::RunTime(message)` | Dữ liệu không vừa: quá dài so với `size`, hoặc với mọi kích thước đến `max_size` |
| `Error::Png(message)` | Từ `as_png`: màu không hợp lệ, `resize_exactly_to: 0`, kích thước quá lớn, lỗi I/O khi ghi `file` |

`Error` có `#[non_exhaustive]`, nên khi `match` cần thêm nhánh `_`.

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

## Dùng trong Loco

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

(Ví dụ này không chạy trong `cargo test` vì crate không phụ thuộc Loco. Nó đã được compile thử với loco-rs 1.4.0.)

## Kiểm thử

`cargo test` kiểm output theo ba cách:

- **Giải mã.** Mọi mã sinh ra đều được đọc lại bằng [rqrr](https://crates.io/crates/rqrr), một bộ giải mã QR độc lập, và phải ra đúng dữ liệu đầu vào, version và mức sửa lỗi: đủ 40 version × 4 level ở mức lấp đầy dung lượng (lần lượt cả 3 mode), 300 đầu vào ngẫu nhiên, dữ liệu nhiều segment. Ảnh PNG cũng được quét lại theo cách đó, và test yêu cầu gặp đủ 8 mask.
- **Render.** Output của từng renderer được đọc lại và so với ma trận module (SVG path được raster hóa lại), còn PNG mã hóa ra thì được giải mã bằng crate [png](https://crates.io/crates/png).
- **Snapshot.** Một mã SHA-256 trên tập mã, bản render và ảnh cố định khóa chặt output, nên output chỉ thay đổi khi có chủ đích.

## Benchmark

`cargo bench`, Intel Core i5-8257U (1.4 GHz), macOS, Rust 1.98, bản release. Các renderer vẽ một URL 45 byte (version 6, level H).

| Ca | Thời gian |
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

## Tài liệu API

[https://docs.rs/loco_rqrcode](https://docs.rs/loco_rqrcode)

## Giấy phép

MIT. Lấy cảm hứng từ [rqrcode](https://github.com/whomwah/rqrcode), và một phần được phát triển từ rqrcode, rqrcode_core (Copyright (c) 2008 Duncan Robertson) cùng chunky_png (Copyright (c) 2010-2019 Willem van Bergen), đều theo giấy phép MIT. Xem [LICENSE](https://github.com/tms-vunguyen1/loco_rqrcode/blob/main/LICENSE).

QR Code là nhãn hiệu đã đăng ký của DENSO WAVE INCORPORATED.
