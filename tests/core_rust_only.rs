//! Behaviour where Ruby crashes (NoMethodError) instead of raising a gem
//! error, so there is no fixture: Rust must return an error, never panic.

use loco_rqrcode::{Error, Mode, QRCode, Segment, kw};

#[test]
fn invalid_sizes_return_errors_without_panicking() {
    for max_size in [40, 41, 100, usize::MAX] {
        for size in (0..=45).chain([usize::MAX / 2, usize::MAX]) {
            let ok = (1..=40).contains(&size);
            let r = QRCode::new("hi", kw! {size: size, max_size: max_size});
            if ok && size <= max_size {
                assert!(r.is_ok(), "size {size} max_size {max_size}");
            } else {
                assert!(
                    matches!(r, Err(Error::Argument(_))),
                    "size {size} max_size {max_size}"
                );
            }

            // Ruby raises the writer's error before reaching the crash.
            let r = QRCode::new(
                "abc",
                kw! {mode: Mode::Number, size: size, max_size: max_size},
            );
            if size <= max_size {
                assert_eq!(
                    r.err(),
                    Some(Error::Argument("Not a numeric string `abc`".into()))
                );
            }

            let segs = [Segment {
                data: "ab",
                mode: Mode::Byte8bit,
            }];
            assert!(
                QRCode::new(segs, kw! {size: size, max_size: max_size}).is_ok()
                    == (ok && size <= max_size)
            );
        }
    }
}

#[test]
fn checked_out_of_range_is_an_error() {
    let qr = QRCode::new("hello", kw! {}).unwrap();
    assert!(qr.qrcode().checked(usize::MAX, 0).is_err());
}
