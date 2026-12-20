# loco_rqrcode

[![crates.io](https://img.shields.io/crates/v/loco_rqrcode.svg)](https://crates.io/crates/loco_rqrcode)
[![docs.rs](https://img.shields.io/docsrs/loco_rqrcode)](https://docs.rs/loco_rqrcode)
[![CI](https://github.com/tms-vunguyen1/loco_rqrcode/actions/workflows/ci.yml/badge.svg)](https://github.com/tms-vunguyen1/loco_rqrcode/actions/workflows/ci.yml)
[![MSRV](https://img.shields.io/crates/msrv/loco_rqrcode)](https://crates.io/crates/loco_rqrcode)
[![Downloads](https://img.shields.io/crates/d/loco_rqrcode)](https://crates.io/crates/loco_rqrcode)
[![License: MIT](https://img.shields.io/crates/l/loco_rqrcode)](https://github.com/tms-vunguyen1/loco_rqrcode/blob/main/LICENSE)

[English](https://github.com/tms-vunguyen1/loco_rqrcode/blob/main/README.md) · [日本語](https://github.com/tms-vunguyen1/loco_rqrcode/blob/main/README.ja.md) · **Tiếng Việt**

Bản port không chính thức sang Rust của gem Ruby [rqrcode](https://github.com/whomwah/rqrcode) (rqrcode 3.2.0 / rqrcode_core 2.1.0). Dự án không liên quan đến tác giả gốc.

Crate được làm cho người dùng [Loco](https://loco.rs), nhưng dùng được trong mọi project Rust. Đã quen rqrcode thì dùng crate này không cần học thêm: cùng tên method, cùng tên option, cùng giá trị mặc định, và **output trùng từng byte**. Điều này được kiểm chứng bằng fixture sinh từ chính gem thật.

```toml
[dependencies]
loco_rqrcode = "0.1"
```

[![Demo: các renderer trên trình duyệt, và cùng mã băm SVG từ Ruby và Rust](https://raw.githubusercontent.com/tms-vunguyen1/loco_rqrcode/main/assets/demo.png)](https://github.com/tms-vunguyen1/loco_rqrcode/releases/download/v0.1.0/loco_rqrcode-demo.mp4)

▶ [Xem video demo 1 phút](https://github.com/tms-vunguyen1/loco_rqrcode/releases/download/v0.1.0/loco_rqrcode-demo.mp4): các renderer trên trình duyệt, QR in ra terminal, cùng một mã SHA-256 từ gem Ruby và từ Rust, và benchmark.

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

`kw!{...}` là cách viết keyword argument. Chỉ cần ghi các option muốn đổi, các option còn lại giữ giá trị mặc định của rqrcode. Gõ sai tên option sẽ báo lỗi compile. `kw!{}` nghĩa là "không có option nào".

## Ví dụ

Mọi ví dụ Rust dưới đây đều được `cargo test` compile và chạy.

**Ruby**

```ruby
require "rqrcode"

qr = RQRCode::QRCode.new("https://kyan.com")
puts qr.to_s(dark: "#", light: " ")
svg = qr.as_svg(color: "000", shape_rendering: "crispEdges", module_size: 6, standalone: true, use_path: true)
```

**Rust**

```rust
use loco_rqrcode::{QRCode, kw};

fn main() -> Result<(), loco_rqrcode::Error> {
    let qr = QRCode::new("https://kyan.com", kw! {})?;
    println!("{}", qr.to_s(kw! {dark: "#", light: " "}));
    let svg = qr.as_svg(kw! {
        color: "000",
        shape_rendering: "crispEdges",
        module_size: 6,
        standalone: true,
        use_path: true,
    });
    assert!(svg.starts_with("<?xml"));
    Ok(())
}
```

**Ruby**

```ruby
require "rqrcode"

qr = RQRCode::QRCode.new("HELLO WORLD", level: :l, mode: :alphanumeric)
qr.qrcode.version            # => 1
qr.qrcode.checked?(0, 0)     # => true
begin
  RQRCode::QRCode.new("abc", mode: :number)
rescue RQRCodeCore::QRCodeArgumentError => e
  e.message                  # => "Not a numeric string `abc`"
end
```

**Rust**

```rust
use loco_rqrcode::{Error, Level, Mode, QRCode, kw};

fn main() -> Result<(), Error> {
    let qr = QRCode::new("HELLO WORLD", kw! {level: Level::L, mode: Mode::Alphanumeric})?;
    assert_eq!(qr.qrcode().version(), 1);
    assert!(qr.qrcode().checked(0, 0)?);

    let err = QRCode::new("abc", kw! {mode: Mode::Number}).err();
    assert_eq!(err, Some(Error::Argument("Not a numeric string `abc`".into())));
    Ok(())
}
```

### Dùng trong controller Loco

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

Mọi ca dưới đây được sinh bằng cách chạy gem thật (Ruby 3.2.1, rqrcode 3.2.0, rqrcode_core 2.1.0), và output Rust phải trùng từng byte. Script sinh fixture được giữ ở tag [`ruby-fixtures-3.2.0`](https://github.com/tms-vunguyen1/loco_rqrcode/tree/ruby-fixtures-3.2.0/fixtures/ruby).

| Tính năng | Số ca | Khớp |
|---|---|---|
| `new`, `modules`, `version`, `mode`, errors | 2,335 (gồm 185 input từ bộ test của rqrcode_core) | 100% |
| `checked` | 6 | 100% |
| `to_s` | 72 | 100% |
| `as_ansi` | 71 | 100% |
| `as_html` | 8 | 100% |
| `as_svg` (rect and path) | 228 | 100% |

Test cũng sẽ fail nếu fixture thiếu bất kỳ tổ hợp nào trong 40 version × 4 level, hoặc thiếu một trong 8 mask.

Mọi lời gọi trong bộ test gốc của hai gem đều được chạy lại, trừ 30 lời gọi của rqrcode_core không viết được bằng Rust: 23 lời gọi có level không hợp lệ (`level: :a`...) và 7 lời gọi có data không phải chuỗi hay mảng segment (xem [Khác biệt so với Ruby](#khác-biệt-so-với-ruby)). Không bỏ lời gọi nào từ bộ spec của rqrcode.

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
| `as_png` | Chưa có (dự kiến ở 0.2, khớp từng pixel) | |

## Giấy phép

MIT. Có chứa code port từ rqrcode và rqrcode_core, Copyright (c) 2008 Duncan Robertson, MIT License. Xem [LICENSE](https://github.com/tms-vunguyen1/loco_rqrcode/blob/main/LICENSE).

QR Code là nhãn hiệu đã đăng ký của DENSO WAVE INCORPORATED.
