# Tiến độ loco_rqrcode

## 20/12/2026: Xong phase thiết kế

- Đã grill đề xuất v0.1 qua 15 câu. Mọi quyết định nằm ở `docs/proposal.md` (v0.2). Đó là nguồn sự thật duy nhất.

## 20/12/2026: Xong mốc 1 (`new` + `modules` + `checked`)

### Đã làm

- **Dựng repo:** git, Cargo (edition 2024, `rust-version = 1.85`, `include` chỉ gồm `src/`, README, LICENSE), LICENSE (MIT, kèm license gốc), CI hai job (`.github/workflows/ci.yml`).
- **Phía Ruby** (`fixtures/ruby/`):
  - `Gemfile`: ruby 3.2.1, rqrcode 3.2.0, rqrcode_core 2.1.0, minitest.
  - `generate.rb` sinh `fixtures/cases/core_*.json`, chạy mất khoảng 2,5 phút.
  - `record_upstream.rb` chạy bộ test gốc của rqrcode_core v2.1.0 và ghi lại mọi input của `QRCode.new` vào `upstream_inputs.json` (185 input). `generate.rb` replay các input này thành `core_upstream.json`.
- **Port 1:1** rqrcode_core vào `src/rqrcode_core/` (mỗi file Ruby thành một module) và wrapper `src/qrcode.rs`.
- **Fixture:**

  | Nhóm | Số ca | Nội dung |
  |---|---|---|
  | `core_grid` | 1440 | Lưới version × level × mode |
  | `core_fit` | 185 | Lấp sát dung lượng thật với `size` tường minh |
  | `core_random` | 500 | Chuỗi ngẫu nhiên có seed |
  | `core_edge` | 25 | Ca biên |
  | `core_checked` | 6 | `checked` |
  | `core_upstream` | 185 | Input từ bộ test gốc |

  Tất cả đều xanh: ma trận, version, module_count, mode, multi_segment, error_correction_level, và lỗi (loại lỗi và message). Báo cáo phủ đạt: đủ 40 × 4 tổ hợp version × level, đủ 8 mask (đọc ngược từ format info).
- **Đã kiểm chứng:**
  - Generator tất định: chạy lại cho shasum trùng khớp.
  - MSRV 1.85: `rustup run 1.85 cargo test` xanh.
- **Chưa kiểm chứng:** CI chưa từng chạy, vì chưa có remote. Chưa biết `setup-ruby` có Ruby 3.2.1 trên ubuntu-latest hay không. Gemfile.lock đã thêm platform `x86_64-linux`.
- **Chưa commit:** fixture chỉ có giá trị đối chiếu (job fixtures-drift) sau khi đã commit.
- **Mutation test:** cố tình làm hỏng công thức mask, so sánh ở `minimum_version` và chỉ số EC. Cả ba đều làm test đỏ.

### Khác biệt so với Ruby phát sinh khi port (đưa vào bảng khác biệt trong README ở mốc 6)

- `size` nằm ngoài 1..=40 nhưng lọt qua được kiểm tra `max_size` (ví dụ `size: 0`, hoặc `size: 41, max_size: 41`): Ruby crash với NoMethodError bên trong `make` (đã kiểm bằng probe). Rust trả về `Error::Argument("Given size must be between 1 and 40")`, kiểm ở đúng vị trí đó, nên lỗi do writer raise trước (như "Not a numeric string") vẫn giống Ruby. Không panic với mọi giá trị, kể cả `usize::MAX` (có test riêng trong `tests/core_rust_only.rs`).
- `checked` với chỉ số âm: Ruby trả về RunTime error. Rust dùng `usize` nên không biểu diễn được chỉ số âm.
- `Segment.data` là `&str`, và `Data` không lộ variant ra ngoài, nên segment byte thô không phải UTF-8 không biểu diễn được. Dữ liệu đơn (không phải segment) thì nhận được `&[u8]`.
- Dữ liệu không phải UTF-8 bị ép sang mode number hoặc alphanumeric: message lỗi bên Rust đi qua `from_utf8_lossy` (thay byte lỗi bằng U+FFFD), còn Ruby nhúng byte thô.
- Không port `inspect` (Ruby in ra địa chỉ object, không tất định) và `dark?` (đã deprecated).
- `level` dạng chuỗi (`"m"`) không có trong Rust, phải dùng `Level::M`.

## 20/12/2026: Mốc 2–6 (renderers và docs), nhánh `feat/renderers`, PR #1

- Đã push mốc 1 lên `main` (được bạn duyệt). CI lần đầu: job rust xanh, fixtures-drift đỏ vì ubuntu-26.04 không có Ruby 3.2.1. Đã sửa bằng cách cho job chạy trên `ubuntu-24.04`. CI trên PR #1 xanh cả 3 job.
- Port `to_s`, `as_ansi`, `as_html`, `as_svg` (rect và path) 1:1.
  - Fixture `render.json` có 343 ca. `render_upstream.json` có 36 lời gọi ghi lại từ bộ rspec gốc của rqrcode v3.2.0.
  - Tất cả khớp tuyệt đối.
  - Mutation test: 5 trên 6 mutation làm test đỏ. Mutation còn lại (dòng quiet dưới của `to_s`) tương đương về ngữ nghĩa.
- README: bảng Ruby → Rust, ví dụ (doctest), ví dụ Loco (đã compile thử với loco-rs 1.4.0), bảng Fidelity (test đếm lại từ fixture), bảng khác biệt.
- `generate.rb` chạy các khối Ruby trong README và kiểm các chú thích `# =>`.

- Bảng khác biệt trong README được viết lại theo kết quả probe gem thật. Probe phát hiện bản trước sai ở `module_size` (String raise TypeError, Float cho ra kích thước lẻ) và ở mode sai kiểu (NoMethodError, không phải ArgumentError).
- `record_upstream.rb` in ra số lời gọi bị bỏ và lý do. Bỏ 30 lời gọi của rqrcode_core: 23 với level không hợp lệ, 7 với data sai kiểu. Bộ spec rqrcode không bị bỏ lời gọi nào. Ghi lại xong, JSON không đổi.
- **Quyết định tôi tự đưa ra (bạn có thể đổi):**
  - `to_s` với `light: ""` và `quiet_zone_size > 0` trả về các dòng quiet rỗng, vì Ruby raise ZeroDivisionError ở đây.
  - Message `"Given size must be between 1 and 40"` là tự đặt, vì Ruby crash ở trường hợp này.

### Đóng 0.1

- PR #1 đã merge vào `main` (merge commit b48ed55, được bạn duyệt).
- Đã gắn tag `ruby-fixtures-3.2.0` trên b48ed55 và push.
- PR xóa phần Ruby: xóa `fixtures/ruby/` và job fixtures-drift. Cách khôi phục ghi ở `docs/process.md` mục 7.
- `cargo publish 0.1.0`: bạn đã duyệt. Máy này chưa có token crates.io nên cần `cargo login` trước.
- Issue ở whomwah/rqrcode: bạn chưa chọn, nên không làm.
