//! as_png inputs whose sizes overflow: Ruby would build bignum-sized images or
//! run out of memory; Rust must return Error::Png, never panic.
#![cfg(feature = "png")]

use loco_rqrcode::{Error, QRCode, kw};

#[test]
fn overflowing_sizes_return_errors_without_panicking() {
    let qr = QRCode::new("hi", kw! {}).unwrap();
    for n in [usize::MAX, usize::MAX / 2, usize::MAX / 4 + 1, 1 << 40] {
        let must_fail = [
            qr.as_png(kw! {size: n}),
            qr.as_png(kw! {border_modules: n}),
            qr.as_png(kw! {module_px_size: n}),
            qr.as_png(kw! {resize_gte_to: n}),
            qr.as_png(kw! {resize_exactly_to: n}),
        ];
        for (i, r) in must_fail.into_iter().enumerate() {
            assert!(
                matches!(r, Err(Error::Png(_))),
                "n = {n}, case {i}: {:?}",
                r.map(|p| p.width())
            );
        }
        // A huge quiet zone in a 120 px image leaves 0 px per module: a blank
        // 120 x 120 image, as in Ruby, unless 2 * n itself overflows.
        match qr.as_png(kw! {size: 120, border_modules: n}) {
            Ok(png) => assert_eq!((png.width(), png.height()), (120, 120)),
            Err(e) => assert!(matches!(e, Error::Png(_))),
        }
    }
}
