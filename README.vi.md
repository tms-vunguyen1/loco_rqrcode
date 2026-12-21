# loco_rqrcode

[![crates.io](https://img.shields.io/crates/v/loco_rqrcode.svg)](https://crates.io/crates/loco_rqrcode)
[![docs.rs](https://img.shields.io/docsrs/loco_rqrcode)](https://docs.rs/loco_rqrcode)
[![CI](https://github.com/tms-vunguyen1/loco_rqrcode/actions/workflows/ci.yml/badge.svg)](https://github.com/tms-vunguyen1/loco_rqrcode/actions/workflows/ci.yml)
[![MSRV](https://img.shields.io/crates/msrv/loco_rqrcode)](https://crates.io/crates/loco_rqrcode)
[![Downloads](https://img.shields.io/crates/d/loco_rqrcode)](https://crates.io/crates/loco_rqrcode)
[![License: MIT](https://img.shields.io/crates/l/loco_rqrcode)](https://github.com/tms-vunguyen1/loco_rqrcode/blob/main/LICENSE)

[English](https://github.com/tms-vunguyen1/loco_rqrcode/blob/main/README.md) · [日本語](https://github.com/tms-vunguyen1/loco_rqrcode/blob/main/README.ja.md) · **Tiếng Việt**

**loco_rqrcode** là thư viện tạo mã QR và xuất ra nhiều định dạng khác nhau. Đây là bản port không chính thức sang Rust của gem Ruby [rqrcode](https://github.com/whomwah/rqrcode) (rqrcode 3.2.0 / rqrcode_core 2.1.0), không liên quan đến tác giả gốc.

Đã quen rqrcode thì dùng crate này không cần học thêm: cùng tên method, cùng tên option, cùng giá trị mặc định, và **output trùng từng byte** (với PNG: ảnh trùng từng pixel). Điều này được kiểm chứng bằng fixture sinh từ chính gem thật. Crate được làm cho người dùng [Loco](https://loco.rs), nhưng dùng được trong mọi project Rust.

https://github.com/user-attachments/assets/beb228dd-481c-4c4f-b192-9cd9ba20d039

▶ [Xem video demo 1 phút](https://github.com/tms-vunguyen1/loco_rqrcode/releases/download/v0.1.0/loco_rqrcode-demo.mp4): các renderer trên trình duyệt, QR in ra terminal, cùng một mã SHA-256 từ gem Ruby và từ Rust, và benchmark.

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

Output này trùng từng ký tự với `puts qr.to_s` bên Ruby. Cách này nhanh gọn nhưng khó quét được, nên hãy dùng một trong các [renderer](#các-renderer) bên dưới.

`kw!{...}` là cách viết keyword argument. Chỉ cần ghi các option muốn đổi, các option còn lại giữ giá trị mặc định của rqrcode. Gõ sai tên option sẽ báo lỗi compile. `kw!{}` nghĩa là "không có option nào".

### Option nâng cao

Đây là các option tạo mã QR của phần port `rqrcode_core` bên dưới. Nếu chỉ cần cấu trúc dữ liệu, dùng `qr.qrcode()` (hoặc dùng thẳng `loco_rqrcode::rqrcode_core::QRCode`).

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

Thường bạn sẽ muốn xuất mã QR ra một định dạng cụ thể. Mỗi renderer có bộ option riêng, cùng tên và cùng giá trị mặc định như rqrcode.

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

Màu dạng chuỗi được hiểu là mã hex và được thêm `#` phía trước. `sym("name")` (tương ứng `:name` bên Ruby) được giữ nguyên.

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

### `as_png`

Trả về một `Png`, bản port của `ChunkyPNG::Image` mà rqrcode trả về: một ảnh trong bộ nhớ, có thể đọc từng pixel (`width()`, `height()`, `pixels()`, `get_pixel(x, y)`), mã hóa bằng `to_s()` / `to_blob()`, hoặc lưu bằng `save(path)`. Cần feature `png`, feature này bật sẵn theo mặc định.

```text
Option:

fill  - Màu nền (mặc định "white")
color - Màu module (mặc định "black")
file  - Lưu thêm ảnh ra đường dẫn này, dạng xám 1-bit giống rqrcode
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
                    (láng giềng gần nhất, giống ChunkyPNG)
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

Màu theo quy tắc của ChunkyPNG, viết như sau:

```rust
use loco_rqrcode::{QRCode, kw};

fn main() -> Result<(), loco_rqrcode::Error> {
    let qr = QRCode::new("http://github.com/", kw! {})?;
    qr.as_png(kw! {color: "red"})?;                // "red", "Light Blue @ 0.5"
    qr.as_png(kw! {color: "#fc0000"})?;            // "#fc0000", "fc0", "#fc000080"
    qr.as_png(kw! {color: 0xfc0000ffu32})?;        // 0xfc0000ff
    qr.as_png(kw! {color: ("red", 128)})?;         // ["red", 128]
    qr.as_png(kw! {color: (252, 0, 0)})?;          // [252, 0, 0]
    qr.as_png(kw! {fill: (255, 255, 255, 0)})?;    // [255, 255, 255, 0]
    Ok(())
}
```

Giống ChunkyPNG, chuỗi chỉ gồm chữ số được hiểu là số nguyên thập phân: `"000"` là `0`, tức màu đen trong suốt, không phải `#000`. Muốn màu đen thì viết `"#000"`.

`to_s()` và `save()` ghi PNG không mất dữ liệu: xám 1-bit nếu ảnh chỉ có đen và trắng, ngược lại là RGBA 8-bit. ChunkyPNG có thể chọn cách mã hóa khác (ví dụ màu theo bảng index), nhưng pixel vẫn như nhau. `file` luôn ghi xám 1-bit bất kể màu, giống hệt rqrcode, nên màu sáng có thể thành trắng: muốn giữ màu thì dùng `png.save(path)`.

## Xử lý lỗi

Ở những chỗ rqrcode raise exception, loco_rqrcode trả về `Err` với đúng message đó. `Error` có `#[non_exhaustive]`, nên khi `match` cần thêm nhánh `_`.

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

| Ruby | Rust |
|---|---|
| `RQRCodeCore::QRCodeArgumentError` | `Error::Argument(message)` |
| `RQRCodeCore::QRCodeRunTimeError` | `Error::RunTime(message)` |
| `ArgumentError` (màu không hợp lệ), `ZeroDivisionError` (`resize_exactly_to: 0`) của `as_png` | `Error::Png(message)` |

## Ruby → Rust

| Ruby | Rust |
|---|---|
| `qr = RQRCode::QRCode.new("hello")` | `let qr = QRCode::new("hello", kw!{})?;` |
| `RQRCode::QRCode.new("hello", level: :m, size: 4)` | `QRCode::new("hello", kw!{level: Level::M, size: 4})?` |
| `RQRCode::QRCode.new("123", mode: :number)` | `QRCode::new("123", kw!{mode: Mode::Number})?` |
| `RQRCode::QRCode.new([{data: "foo", mode: :byte_8bit}, {data: "BAR1", mode: :alphanumeric}])` | `QRCode::new([Segment { data: "foo", mode: Mode::Byte8bit }, Segment { data: "BAR1", mode: Mode::Alphanumeric }], kw!{})?` |
| `qr.to_s(dark: "#", light: ".")` | `qr.to_s(kw!{dark: "#", light: "."})` |
| `qr.as_ansi(quiet_zone_size: 2)` | `qr.as_ansi(kw!{quiet_zone_size: 2})` |
| `qr.as_html` | `qr.as_html()` |
| `qr.as_svg(module_size: 4, color: "f00")` | `qr.as_svg(kw!{module_size: 4, color: "f00"})` |
| `qr.as_svg(color: :red)` | `qr.as_svg(kw!{color: sym("red")})` |
| `qr.as_svg(svg_attributes: {id: "qr"})` | `qr.as_svg(kw!{svg_attributes: [("id", "qr")]})` |
| `qr.qrcode.checked?(row, col)` | `qr.qrcode().checked(row, col)?` |
| `qr.qrcode.modules`, `.version`, `.mode` | `qr.qrcode().modules()`, `.version()`, `.mode()` |
| `rescue RQRCodeCore::QRCodeArgumentError => e` | `Err(Error::Argument(message))` |
| `rescue RQRCodeCore::QRCodeRunTimeError => e` | `Err(Error::RunTime(message))` |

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

## Độ tương thích

Mọi ca dưới đây được sinh bằng cách chạy gem thật (Ruby 3.2.1, rqrcode 3.2.0, rqrcode_core 2.1.0), và output Rust phải trùng từng byte (với file PNG: giải mã ra cùng pixel). Script sinh fixture được giữ ở tag [`ruby-fixtures-3.2.0-png`](https://github.com/tms-vunguyen1/loco_rqrcode/tree/ruby-fixtures-3.2.0-png/fixtures/ruby).

| Tính năng | Số ca | Khớp |
|---|---|---|
| `new`, `modules`, `version`, `mode`, errors | 2,335 (gồm 185 input từ bộ test của rqrcode_core) | 100% |
| `checked` | 6 | 100% |
| `to_s` | 72 | 100% |
| `as_ansi` | 71 | 100% |
| `as_html` | 8 | 100% |
| `as_svg` (rect and path) | 228 | 100% |
| `as_png` (image, `to_s`, `file`) | 187 | 100% |

Với `as_png`, ảnh trả về được so tuyệt đối (kích thước và từng pixel), và mỗi file PNG ghi ra (`to_s` và `file`) khi giải mã phải ra đúng các pixel như của gem.

Test cũng sẽ fail nếu fixture thiếu bất kỳ tổ hợp nào trong 40 version × 4 level, hoặc thiếu một trong 8 mask.

Mọi lời gọi trong bộ test gốc của hai gem đều được chạy lại, trừ 30 lời gọi của rqrcode_core không viết được bằng Rust: 23 lời gọi có level không hợp lệ (`level: :a`...) và 7 lời gọi có data không phải chuỗi hay mảng segment (xem [Khác biệt so với Ruby](#khác-biệt-so-với-ruby)). Từ bộ spec của rqrcode, có 1 lời gọi `as_png` bị bỏ: nó yêu cầu `file` ghi ra PNG truecolor 8-bit có interlace, điều mà encoder PNG đơn giản không hỗ trợ.

## Benchmark

Hai bên dùng cùng các ca và cùng cách đo (trung vị của 15 batch, mỗi batch khoảng 100 ms), lấy trung bình hai lần chạy. Máy Intel Core i5-8257U (1.4 GHz), macOS, Ruby 3.2.1 không bật YJIT, Rust 1.98 bản release. Các renderer vẽ một URL 45 byte (version 6, level H).

| Ca | Ruby (rqrcode) | Rust (loco_rqrcode) | Nhanh hơn |
|---|---|---|---|
| `new("hello")` | 5.04 ms | 161 µs | 31× |
| `new(URL)`, 45 bytes | 20.8 ms | 708 µs | 29× |
| `new`, 1000 bytes, level L | 149 ms | 4.32 ms | 34× |
| `to_s` | 267 µs | 25.3 µs | 11× |
| `as_ansi` | 698 µs | 46.7 µs | 15× |
| `as_html` | 531 µs | 4.65 µs | 114× |
| `as_svg` (rect) | 1.13 ms | 260 µs | 4.3× |
| `as_svg` (path) | 1.68 ms | 325 µs | 5.2× |

Bản port bám sát từng dòng code Ruby để output khớp tuyệt đối, nên chưa được tối ưu tốc độ. Chạy lại bằng:

```sh
cargo bench --bench compare
cd benches/ruby && bundle install && bundle exec ruby bench.rb
```

## Khác biệt so với Ruby

Mọi hành vi Ruby dưới đây đều đã được kiểm bằng cách chạy gem thật.

| Ruby | Rust | Lý do |
|---|---|---|
| `level: :m`, cũng nhận `level: "m"` | `level: Level::M` | Rust không có symbol |
| `color: :red` | `color: sym("red")` | Rust không có symbol |
| `svg_attributes: {id: "qr"}` | `svg_attributes: [("id", "qr")]` | Dùng danh sách cặp có thứ tự thay cho hash |
| `qr.qrcode.mode` trả về `:mode_number`, `:mode_alpha_numk`, `:mode_8bit_byte` | `qr.qrcode().mode()` trả về `Mode::Number`, `Mode::Alphanumeric`, `Mode::Byte8bit` | Dùng chung enum với option `mode` |
| `size: 0`, hoặc `size: 41, max_size: 41`: `NoMethodError` | `Error::Argument("Given size must be between 1 and 40")` (message tự đặt, không có trong gem) | Rust trả về lỗi thay vì crash |
| `to_s(light: "", quiet_zone_size: 1)`: `ZeroDivisionError` | Các dòng quiet zone là chuỗi rỗng | Rust không panic |
| `checked?(-1, 0)`: `QRCodeRunTimeError` | Chỉ số kiểu `usize`, không truyền được số âm | Hệ thống kiểu |
| Level không hợp lệ (`level: :z`) hoặc data không phải String/Array: `QRCodeArgumentError`; mode không phải symbol (`mode: 5`): `NoMethodError` | Không viết được | Enum và kiểu dữ liệu |
| Mode là symbol hoặc chuỗi không hợp lệ (`mode: :foo`) thì lặng lẽ chuyển sang tự đoán | Bỏ trống `mode` để tự đoán | `Mode` là enum |
| Data của segment có thể là byte bất kỳ; `{data: "123", mode: nil}` tự đoán mode | `Segment { data: &str, mode: Mode }` | Struct có kiểu |
| Message lỗi khi đưa data không phải UTF-8 vào mode number/alphanumeric chứa byte thô | Byte lỗi hiển thị thành U+FFFD | Chuỗi Rust là UTF-8 |
| `offset`/`offset_x`/`offset_y` của `as_svg` đi qua `.to_i` (chuỗi, số thực bị cắt phần lẻ); `module_size: 1.5` cho ra `width="31.5"`, `module_size: "5"` raise `TypeError` | Chỉ nhận số nguyên | Option có kiểu |
| `inspect`, `dark?` (đã deprecated) | Không port | `inspect` in ra địa chỉ object |
| Màu của `as_png` dạng `[r, g, b]`, `[r, g, b, a]`, `["red", 128]` | `(r, g, b)`, `(r, g, b, a)`, `("red", 128)` | Dùng tuple thay cho mảng |
| `as_png(color_mode:, bit_depth:, interlace:)` cho `file` | Không có; `file` luôn ghi xám 1-bit (mặc định của gem) | Encoder PNG được làm đơn giản; muốn giữ màu thì dùng `png.save(path)` |
| `png.to_s` chọn cách mã hóa nhỏ nhất (xám, bảng index, RGB...) | Xám 1-bit nếu chỉ có đen trắng, ngược lại RGBA 8-bit | Pixel như nhau, file có thể lớn hơn |
| Thành phần màu lớn hơn 255, hoặc chuỗi số vượt 32 bit, cho ra pixel không vừa 32 bit | `Error::Png` | Pixel kiểu `u32` |
| Kích thước `as_png` làm tràn số pixel hoặc không cấp phát nổi (ví dụ `size: 2**40`) vẫn cố tạo ảnh | `Error::Png("PNG size is too large")` (message tự đặt, không có trong gem) | Rust không panic |

## Tài liệu API

[https://docs.rs/loco_rqrcode](https://docs.rs/loco_rqrcode)

## Giấy phép

MIT. Có chứa code port từ rqrcode và rqrcode_core, Copyright (c) 2008 Duncan Robertson, MIT License. Xem [LICENSE](https://github.com/tms-vunguyen1/loco_rqrcode/blob/main/LICENSE).

QR Code là nhãn hiệu đã đăng ký của DENSO WAVE INCORPORATED.
