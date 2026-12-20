# Quy trình port gem Ruby sang Rust (rút ra từ loco_rqrcode)

Ghi lại trong lúc làm. Chỉ chứa những gì đã thực sự áp dụng và kiểm chứng.

## 1. Khóa phiên bản

- Dùng `Gemfile` có dòng `ruby "x.y.z"`, kèm `Gemfile.lock` và `.ruby-version`. Không cài gem toàn cục.
- Khóa cả interpreter. Đây là biện pháp phòng ngừa: message lỗi (`#inspect`) và RNG có thể phụ thuộc vào bản Ruby. Điểm này chưa được kiểm chứng.

## 2. Fixture từ gem thật

- Lưu input ở dạng **hex** (để giữ được byte không phải UTF-8), kèm bản `text` cho dễ đọc. Mỗi file ghi kèm phiên bản gem và Ruby đã sinh ra nó.
- Mỗi ca ghi lại **output hoặc lỗi** (loại lỗi và message nguyên văn).
- **Dựa vào lưới theo ước lượng dung lượng là chưa đủ.** Code gốc chọn version bằng một ước lượng có biên an toàn, nên còn phải có nhóm "lấp sát dung lượng thật" với size tường minh để chạm các biên terminator, padding và overflow.
- **Tái dùng bộ test gốc mà không cần port tay:** chạy test suite của gem trong khi `prepend` một recorder vào constructor, ghi lại mọi input (`record_upstream.rb`), rồi replay chúng như fixture.
- Generator phải tất định (seed cố định). CI sinh lại fixture rồi kiểm `git status --porcelain` (bắt được cả file mới hoặc file bị xóa, điều mà `git diff` bỏ sót).

## 3. Port

- **Port 1:1:** mỗi file Ruby thành một module, giữ tên hàm, kèm comment `// ruby: ...`.
- Những chỗ ngữ nghĩa Ruby dễ bị mất khi port:
  - **`nil` khác `0`:** ví dụ mảng `Array.new(n)` trong polynomial. Dùng `Option<T>` để giữ.
  - **Truthiness:** chỉ `true` là "dark"; `nil` và `false` đều falsy, nhưng `nil == false` lại là sai.
  - **Integer + Float ra Float:** penalty của mask là số thực. So sánh phải bằng `f64` với cùng thứ tự phép tính.
  - **`step` với biến block:** gán lại biến block không ảnh hưởng vòng lặp kế tiếp.
  - **Thứ tự raise lỗi:** giữ đúng thứ tự kiểm tra như Ruby, vì fixture ghi lỗi nào được raise trước.
- Option kiểu keyword argument: struct có field `Option<T>`, setter chainable, và macro `kw!` sinh closure. Cách này giữ được ngữ nghĩa "có key hay không".

## 4. Kiểm chứng bộ test

- Sau khi xanh lần đầu, **cố tình làm hỏng code (mutation)** để chắc test đỏ được.
- Nếu một mutation không làm test đỏ, kiểm tra xem nó có tương đương về ngữ nghĩa không trước khi thêm ca test. Ví dụ: bỏ terminator 4 bit khi `độ dài + 4 == max` là tương đương, vì bước căn byte sau đó cũng đệm đúng 4 bit 0.
- Báo cáo phủ là assert trong test, không chỉ in ra. Ở đây: đủ version × level, đủ 8 mask (đọc ngược từ format info).

## 5. Tài liệu không lệch khỏi code

- README là trang so sánh Ruby/Rust. Mọi khối ` ```rust ` chạy như doctest (`#![doc = include_str!("../README.md")]`).
- Các ô Rust trong bảng so sánh được chép nguyên văn vào `tests/readme.rs`, nên phải compile và chạy được.
- Số ca trong bảng Fidelity được test đếm lại từ fixture. Sửa fixture mà quên sửa README thì test đỏ.
- Khối ` ```ruby ` được `generate.rb` chạy với gem đã khóa phiên bản. Mỗi chú thích `expr # => value` được so bằng `inspect`.
- Ví dụ phụ thuộc framework (controller Loco) không chạy trong `cargo test` vì crate không phụ thuộc Loco. Ví dụ này được compile thử trong một project tạm với loco-rs 1.4.0, và README ghi rõ điều đó. Lần đầu viết theo trí nhớ thì sai hai chỗ: chuyển đổi lỗi, và `RenderBuilder` không có `content_type`.

## 6. CI

- Runner mới của GitHub chỉ có bản Ruby vá mới nhất của mỗi series. Muốn dùng một bản vá cụ thể đã khóa (3.2.1) thì phải chọn image cũ hơn (`ubuntu-24.04`).
- fixtures-drift xanh trên Linux cho thấy fixture sinh trên macOS tái tạo được giống hệt trên Linux.

## 7. Sau khi port xong: xóa phần Ruby

- Gắn tag (`ruby-fixtures-3.2.0`) trên `main` **sau khi merge**, rồi xóa `fixtures/ruby/` và job fixtures-drift trong một PR riêng. Fixture JSON được giữ lại cho `cargo test`.
- Khôi phục để sinh lại fixture (ví dụ khi nâng phiên bản gem):

  ```sh
  git checkout ruby-fixtures-3.2.0 -- fixtures/ruby
  cd fixtures/ruby && bundle exec ruby generate.rb
  ```

- Giới hạn: sau khi xóa, không còn gì kiểm các khối Ruby trong README, và fixture không còn được đối chiếu lại với gem trên CI.
