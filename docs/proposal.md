# Đề xuất dự án: loco_rqrcode

Bản v0.2 · 20/12/2026 · Chốt sau buổi grill v0.1

## 1. Mục tiêu

- **Sản phẩm chính: quy trình port** một gem Ruby sang Rust với output khớp tuyệt đối, ghi lại ở `docs/process.md`. Crate `loco_rqrcode` là bài thử đầu tiên.
- Repo này **chỉ làm rqrcode**. Không thiết kế sẵn cho gem khác (đã bỏ mục Pundit/Alba của v0.1).
- Non-goal giữ nguyên: không đua tốc độ, không thêm tính năng ngoài rqrcode, không decode.

## 2. Nguồn gốc và phiên bản

- Port từ **rqrcode 3.2.0 / rqrcode_core 2.1.0** (bản mới nhất trên rubygems tại 20/12/2026).
- Phiên bản được khóa bằng `fixtures/ruby/Gemfile.lock` cùng dòng `ruby "x.y.z"` trong `Gemfile` (CI đọc qua `.ruby-version`), không dùng file VERSIONS viết tay. Cần khóa cả bản interpreter vì message lỗi dùng `#inspect` và RNG của bước sinh ngẫu nhiên đều phụ thuộc vào interpreter. Mỗi file fixture ghi kèm phiên bản gem đã sinh ra nó.
- Crate dùng **semver độc lập** (`0.1.0`), kèm `pub const RQRCODE_VERSION: &str = "3.2.0";` và một dòng trong README.

## 3. Phương án kỹ thuật

- **Khớp tuyệt đối từng byte** là yêu cầu cứng. Vì vậy đi thẳng **phương án B: port rqrcode_core**, không bọc crate `qrcode`. Lý do: crate `qrcode` tự tối ưu segment, nên chuỗi bit khác và ma trận khác. *(Chưa kiểm chứng. Có thể thêm một spike nửa ngày để lấy số liệu cho tài liệu.)*
- **Port 1:1**: mỗi file Ruby thành một module Rust cùng tên, giữ thứ tự và tên hàm, kèm comment `// ruby: <file>#<method>`. Các module `qr_*` để `pub(crate)`.
- Chú ý số học: Ruby dùng số nguyên không giới hạn, có `rszf` (dịch phải không dấu; đã kiểm có ở `qr_util.rb:91`, dùng trong `qr_bit_buffer.rb` và `qr_code.rb:382`). Chọn kiểu số nguyên đúng cho từng chỗ.
- **Không có dependency runtime** ở 0.1. Dependency dev chỉ có `serde_json`. PNG (0.2) nằm sau feature `png`.

## 4. Thiết kế API

| Ruby | Rust |
|---|---|
| `RQRCode::QRCode.new("...", level: :m)` | `QRCode::new("...", kw!{level: Level::M})?` |
| `qr.as_svg(module_size: 4, color: "f00")` | `qr.as_svg(kw!{module_size: 4, color: "f00"})` |
| `qr.as_svg` | `qr.as_svg(kw!{})` |
| `qr.to_s(dark: "#")` | `qr.to_s(kw!{dark: "#"})` |
| `QRCode.new([{ data: "foo", mode: :byte_8bit }, { data: "BAR1", mode: :alphanumeric }])` | `QRCode::new([Segment { data: "foo", mode: Mode::Byte8bit }, Segment { data: "BAR1", mode: Mode::Alphanumeric }], kw!{})?` |
| `qr.qrcode.checked?(r, c)` | `qr.qrcode().checked(r, c)?` |
| `qr.qrcode.modules` | `qr.qrcode().modules()` |
| `rescue RQRCodeCore::QRCodeRunTimeError => e` | `Err(Error::RunTime(msg))` |

- Mỗi struct option có field `Option<T>` riêng tư (tương ứng `nil` của Ruby) và setter chainable trùng tên key Ruby. Giá trị mặc định được tính **trong method**, theo đúng từng dòng Ruby. Cách này giữ được các ngữ nghĩa phụ thuộc vào việc key có mặt hay không: `svg.rb:235` (`key?(:offset_x)`), `svg.rb:240` (`standalone` có ba trạng thái), `png.rb:62` (`options.length == 0`).
- `kw!` là macro một dòng, sinh closure `|o| o.k1(v1).k2(v2)`. Method nhận `impl FnOnce(XOptions) -> XOptions`, nên dev quen Rust có thể viết thẳng closure. Gõ sai tên option sẽ báo lỗi compile rõ ràng (đã kiểm bằng prototype).
- Tham số data của `QRCode::new` là `impl Into<Data>`, trong đó `Data` có hai dạng: byte thô và danh sách segment.
  - `&str` và `&[u8]` chuyển thành byte thô (tương ứng `each_byte` của Ruby).
  - Một `Segment` hoặc một mảng/slice `Segment` chuyển thành danh sách segment.
  - `Segment { data, mode }` là struct với field công khai, viết bằng struct literal nên đọc giống hash `{ data:, mode: }` của Ruby.
  - Mode là enum `Mode::{Number, Alphanumeric, Byte8bit}`.
- Lỗi:

  ```rust
  enum Error {
      Argument(String),  // QRCodeArgumentError
      RunTime(String),   // QRCodeRunTimeError
  }
  ```

  Message trùng nguyên văn với Ruby. Thư viện không panic.

**Những điểm khác Ruby (ghi vào README):**
- `:m` viết thành `Level::M`.
- Các lỗi không thể xảy ra trong Rust vì kiểu dữ liệu đã chặn: level không hợp lệ, data sai kiểu.
- Ruby truyền mode không hợp lệ thì lặng lẽ quay về tự đoán mode (`QRMODE_NAME.dig(...)` trả về nil, rồi `||=`). Rust dùng enum nên không biểu diễn được trường hợp này. Muốn tự đoán thì bỏ trống option `mode`.
- Segment trong mảng bắt buộc có `mode` (Ruby cho phép `mode: nil`).
- Chưa có PNG ở 0.1.

## 5. Phạm vi

- **0.1**: `new` (size, max_size, level, mode, multi-segment), `qrcode().modules/checked`, `to_s`, `as_ansi`, `as_svg`, `as_html`. Tất cả **khớp từng byte**.
- **0.2**: `as_png`, với tiêu chí **khớp từng pixel**: giải mã cả hai file PNG rồi so pixel và kích thước. Đây là ngoại lệ duy nhất của quy tắc khớp tuyệt đối, vì ChunkyPNG và Zlib nhiều khả năng cho ra luồng nén khác byte *(chưa kiểm chứng; sẽ đo ở 0.2)*.
- `"loco"` chỉ là tên thương hiệu: crate không phụ thuộc `loco-rs`. Docs có thêm một ví dụ trả SVG từ controller Loco.

## 6. Fixture

| Nhóm | Nội dung |
|---|---|
| 1. Lưới | 40 version × 4 level × 3 mode, dữ liệu dài đúng bằng dung lượng tối đa, cộng một ca vượt dung lượng 1 ký tự với `size:` tường minh (nếu không, Ruby tự chọn version lớn hơn và không báo lỗi) |
| 2. Ngẫu nhiên | Khoảng 500 chuỗi với seed cố định: ASCII, UTF-8, emoji, byte thô, chuỗi rỗng, chuỗi chỉ có số |
| 3. Renderer | Khoảng 10 mã QR × các tổ hợp option, gồm cả các ca có key và không có key |
| 4. Biên | Multi-segment, `size`/`max_size` tường minh, `checked` ngoài phạm vi, mode sai dữ liệu |
| Spec gốc | Các ca trong `spec/` của repo whomwah/rqrcode và rqrcode_core tại tag tương ứng |

- **Báo cáo phủ** chạy trong `cargo test`: fail nếu thiếu một trong 8 mask hoặc thiếu tổ hợp version × level.
- Ma trận lưu dạng chuỗi `0/1`, file JSON không nén, commit vào repo (ước 10–15 MB).

## 7. Cấu trúc repo

```
loco_rqrcode/
├── Cargo.toml           # include = ["src/**", "README.md", "LICENSE"]
├── src/                 # lib.rs: #![doc = include_str!("../README.md")]
├── tests/               # chạy fixture và báo cáo phủ
├── fixtures/
│   ├── ruby/            # Gemfile, Gemfile.lock, generate.rb (xóa khi xong, xem mục 9)
│   └── cases/*.json
└── docs/
    ├── proposal.md
    └── process.md
```

## 8. Tài liệu

- **Không làm landing page ở 0.1.** README là trang so sánh Ruby/Rust, gồm cả bảng khác biệt.
- Ví dụ Rust trong README chạy như doctest. Ví dụ Ruby được `generate.rb` chạy và so output với README.
- Tài liệu API do docs.rs tự build khi publish.

## 9. CI và vòng đời phần Ruby

- GitHub Actions, job **rust**: `cargo fmt --check`, `cargo clippy -D warnings`, `cargo test`, trên stable và MSRV (khai báo trong `rust-version`).
- Job **fixtures-drift**: `bundle exec ruby generate.rb`, rồi `git diff --exit-code fixtures/`.
- Khi xong 0.1:
  1. Gắn tag `ruby-fixtures-3.2.0`.
  2. Xóa `fixtures/ruby/` và gỡ job fixtures-drift.
  3. Ghi vào `docs/process.md` cách khôi phục: `git checkout ruby-fixtures-3.2.0 -- fixtures/ruby`. Ghi thêm giới hạn: sau khi xóa thì không còn gì kiểm các ví dụ Ruby trong README.
- Fixture JSON được giữ lại.

## 10. Mốc và DoD

**Thứ tự mốc** (fixture của mốc nào phải xanh thì mới sang mốc kế tiếp):

1. `new` + `modules` + `checked`
2. `to_s`
3. `as_ansi`
4. `as_svg`
5. `as_html`
6. Docs và publish

**DoD cho 0.1:**
1. 100% fixture và spec gốc xanh. Báo cáo phủ đạt.
2. README có bảng so sánh và bảng khác biệt. Doctest xanh.
3. CI xanh. Phần Ruby đã gắn tag rồi mới xóa.
4. `docs/process.md` hoàn chỉnh.

**Phát hành:**
- Repo public trên GitHub. Publish `loco_rqrcode 0.1.0` lên crates.io sau khi đạt DoD. Không publish trước để giữ tên.
- Mở một issue lịch sự ở whomwah/rqrcode để báo có bản port.

## 11. Pháp lý

- MIT. Giữ thông báo bản quyền của rqrcode/rqrcode_core trong `LICENSE` và đầu mỗi file port.
- Ghi "QR Code is a registered trademark of DENSO WAVE INCORPORATED."
- Ghi rõ: *"Unofficial Rust port of the rqrcode Ruby gem. Not affiliated with its author."*

## 12. Đã kiểm chứng tại thời điểm viết

- `rszf` có trong rqrcode_core 2.1.0.
- Tên `loco_rqrcode` và `loco-rqrcode` còn trống trên crates.io (API trả về 404).
- Bản mới nhất trên rubygems: rqrcode 3.2.0, rqrcode_core 2.1.0.
- Đã có `as_html` trong gem. `RQRCode::QRCode` không có `checked?`.
- Prototype `kw!` compile và chạy đúng. Gõ sai tên option báo lỗi E0599.
