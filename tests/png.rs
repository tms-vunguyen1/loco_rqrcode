//! as_png: colour parsing, both sizing algorithms, every module's pixels, the
//! encoded PNGs (decoded with the independent `png` crate), and a full round
//! trip: the image is scanned back into text with `rqrr`.
#![cfg(feature = "png")]

use loco_rqrcode::{Error, Png, QRCode, kw};

fn qr(data: &str) -> QRCode {
    QRCode::new(data, kw! {}).unwrap()
}

fn colour_of(color: impl Into<loco_rqrcode::PngColor>) -> Result<u32, Error> {
    let png = qr("hi").as_png(kw! {size: 21 + 8, color: color})?;
    // size 29 with a 4-module border: 1 px per module, top-left finder module at (4, 4).
    Ok(png.get_pixel(4, 4).unwrap())
}

#[test]
fn colours_follow_chunky_png_rules() {
    let cases: [(loco_rqrcode::PngColor, u32); 14] = [
        ("red".into(), 0xff0000ff),
        ("Light Blue".into(), 0xadd8e6ff),
        ("dark_slate_gray".into(), 0x2f4f4fff),
        ("red @ 0.5".into(), 0xff000080),
        ("#fc0000".into(), 0xfc0000ff),
        ("0x112233".into(), 0x112233ff),
        ("fc0".into(), 0xffcc00ff),
        ("#abcdef80".into(), 0xabcdef80),
        // A string of digits is a decimal integer: "000" is transparent, not black.
        ("000".into(), 0),
        ("123456".into(), 123456),
        (0x0a141eff_u32.into(), 0x0a141eff),
        (("red", 128).into(), 0xff000080),
        ((10, 20, 30).into(), 0x0a141eff),
        ((10, 20, 30, 40).into(), 0x0a141e28),
    ];
    for (color, expected) in cases {
        assert_eq!(colour_of(color.clone()), Ok(expected), "{color:?}");
    }
    let err = |c: &str| colour_of(c).err().map(|e| e.to_string());
    assert_eq!(err("nope"), Some("Unknown color name nope!".into()));
    assert_eq!(
        err("transparent"),
        Some("Unknown color name transparent!".into())
    );
    assert_eq!(
        err("#12"),
        Some(r##"Don't know how to create a color from "#12"!"##.into())
    );
    assert_eq!(
        err(""),
        Some(r#"Don't know how to create a color from ""!"#.into())
    );
    assert!(matches!(colour_of((256, 0, 0)), Err(Error::Png(_))));
    // fill is read before color.
    let both = qr("hi").as_png(kw! {fill: "nope1", color: "nope2"});
    assert_eq!(
        both.err().map(|e| e.to_string()),
        Some(r#"Don't know how to create a color from "nope1"!"#.into())
    );
}

/// Every module is a square of `module_px` pixels in `color`, everything else is `fill`.
fn assert_draws_modules(
    q: &QRCode,
    png: &Png,
    module_px: usize,
    border_px: usize,
    color: u32,
    fill: u32,
) {
    let modules = q.qrcode().modules();
    for y in 0..png.height() {
        for x in 0..png.width() {
            let module = if module_px == 0 || y < border_px || x < border_px {
                None
            } else {
                let (r, c) = ((y - border_px) / module_px, (x - border_px) / module_px);
                modules.get(r).and_then(|row| row.get(c)).copied()
            };
            let expected = if module == Some(true) { color } else { fill };
            assert_eq!(png.get_pixel(x, y), Some(expected), "pixel {x},{y}");
        }
    }
}

#[test]
fn google_sizing_by_default_and_with_size() {
    let q = qr("https://kyan.com"); // 29 modules
    let png = q.as_png(kw! {}).unwrap();
    assert_eq!((png.width(), png.height()), (120, 120));
    // 120 / (29 + 8) = 3 px per module, (120 - 87) / 2 = 16 px border.
    assert_draws_modules(&q, &png, 3, 16, 0x000000ff, 0xffffffff);

    let png = q
        .as_png(kw! {size: 300, border_modules: 1, color: "navy", fill: "ivory"})
        .unwrap();
    assert_eq!(png.width(), 300);
    assert_draws_modules(&q, &png, 9, (300 - 9 * 29) / 2, 0x000080ff, 0xfffff0ff);

    // Too small for one pixel per module: only the background is left.
    let png = q.as_png(kw! {size: 10}).unwrap();
    assert!(png.pixels().iter().all(|&p| p == 0xffffffff));
    assert_eq!(q.as_png(kw! {size: 0}).unwrap().pixels().len(), 0);
}

#[test]
fn original_sizing_with_any_other_option() {
    let q = qr("hi"); // 21 modules
    // 6 px modules and a 4-module border: (21 + 8) * 6 = 174 px.
    for png in [
        q.as_png(kw! {color: "black"}).unwrap(),
        q.as_png(kw! {border_modules: 4}).unwrap(),
        q.as_png(kw! {border: 10}).unwrap(), // `border` only switches the algorithm, as in rqrcode
    ] {
        assert_eq!(png.width(), 174);
        assert_draws_modules(&q, &png, 6, 24, 0x000000ff, 0xffffffff);
    }
    let png = q
        .as_png(kw! {module_px_size: 2, border_modules: 1})
        .unwrap();
    assert_eq!(png.width(), 46);
    assert_draws_modules(&q, &png, 2, 2, 0x000000ff, 0xffffffff);
    // resize_gte_to picks the module size: ceil(200 / 29) = 7 -> 203 px.
    assert_eq!(q.as_png(kw! {resize_gte_to: 200}).unwrap().width(), 203);
}

#[test]
fn resize_exactly_to_is_nearest_neighbour() {
    let q = qr("hi");
    let natural = q
        .as_png(kw! {module_px_size: 1, border_modules: 0})
        .unwrap(); // 21 px, 1 px per module
    // Scaling a 1 px-per-module image up by a whole factor repeats every pixel.
    let big = q
        .as_png(kw! {module_px_size: 1, border_modules: 0, resize_exactly_to: 63})
        .unwrap();
    for y in 0..63 {
        for x in 0..63 {
            assert_eq!(
                big.get_pixel(x, y),
                natural.get_pixel(x / 3, y / 3),
                "{x},{y}"
            );
        }
    }
    // And back down by the same factor.
    let small = q
        .as_png(kw! {module_px_size: 3, border_modules: 0, resize_exactly_to: 21})
        .unwrap();
    assert_eq!(small.pixels(), natural.pixels());
    for n in [1, 2, 7, 50, 173, 175, 500] {
        assert_eq!(q.as_png(kw! {resize_exactly_to: n}).unwrap().width(), n);
    }
    assert_eq!(
        q.as_png(kw! {resize_exactly_to: 0}),
        Err(Error::Png("divided by 0".into()))
    );
    // Google sizing ignores the resize options.
    assert_eq!(
        q.as_png(kw! {size: 120, resize_exactly_to: 50})
            .unwrap()
            .width(),
        120
    );
}

fn decode(bytes: &[u8]) -> (usize, usize, Vec<u32>, png::ColorType, png::BitDepth) {
    let mut decoder = png::Decoder::new(std::io::Cursor::new(bytes));
    decoder.set_transformations(png::Transformations::EXPAND);
    let mut reader = decoder.read_info().unwrap();
    let (color_type, bit_depth) = (reader.info().color_type, reader.info().bit_depth);
    let mut buf = vec![0; reader.output_buffer_size().unwrap()];
    let info = reader.next_frame(&mut buf).unwrap();
    let pixels = match info.color_type {
        png::ColorType::Grayscale => buf
            .iter()
            .map(|&g| u32::from_be_bytes([g, g, g, 255]))
            .collect(),
        png::ColorType::Rgba => buf
            .chunks(4)
            .map(|c| u32::from_be_bytes([c[0], c[1], c[2], c[3]]))
            .collect(),
        other => panic!("unexpected colour type {other:?}"),
    };
    (
        info.width as usize,
        info.height as usize,
        pixels,
        color_type,
        bit_depth,
    )
}

#[test]
fn to_s_is_lossless() {
    let q = qr("https://kyan.com");
    for (png, gray) in [
        (q.as_png(kw! {}).unwrap(), true),
        (
            q.as_png(kw! {color: "red", fill: ("#0f0", 128)}).unwrap(),
            false,
        ),
        (q.as_png(kw! {color: "000"}).unwrap(), false),
    ] {
        let (w, h, pixels, color_type, depth) = decode(&png.to_s());
        assert_eq!((w, h), (png.width(), png.height()));
        assert_eq!(pixels, png.pixels());
        assert_eq!(png.to_blob(), png.to_s());
        if gray {
            assert_eq!(
                (color_type, depth),
                (png::ColorType::Grayscale, png::BitDepth::One)
            );
        }
    }
}

#[test]
fn file_and_save_write_pngs() {
    let dir = std::env::temp_dir().join(format!("loco_rqrcode-png-{}", std::process::id()));
    std::fs::create_dir_all(&dir).unwrap();
    let q = qr("https://kyan.com");

    // `file` writes 1-bit grayscale: a pixel is white when the top bit of its
    // blue channel is set. Red becomes black, #888 becomes white.
    let file = dir.join("file.png");
    let png = q
        .as_png(kw! {color: "red", fill: "white", file: &file})
        .unwrap();
    let (_, _, saved, color_type, depth) = decode(&std::fs::read(&file).unwrap());
    assert_eq!(
        (color_type, depth),
        (png::ColorType::Grayscale, png::BitDepth::One)
    );
    let expected: Vec<u32> = png
        .pixels()
        .iter()
        .map(|p| {
            if (p & 0xffff) >> 15 == 1 {
                0xffffffff
            } else {
                0x000000ff
            }
        })
        .collect();
    assert_eq!(saved, expected);
    q.as_png(kw! {color: "#888", file: &file}).unwrap();
    assert!(
        decode(&std::fs::read(&file).unwrap())
            .2
            .iter()
            .all(|&p| p == 0xffffffff)
    );

    // `save` keeps the colours.
    let saved_path = dir.join("save.png");
    png.save(&saved_path).unwrap();
    assert_eq!(decode(&std::fs::read(&saved_path).unwrap()).2, png.pixels());

    let missing = dir.join("no/such/dir/x.png");
    assert!(matches!(q.as_png(kw! {file: &missing}), Err(Error::Png(_))));
    std::fs::remove_dir_all(&dir).ok();
}

#[test]
fn the_png_scans_back_to_the_input() {
    let long = "x".repeat(150);
    for (data, size) in [
        ("https://kyan.com", 120),
        ("loco_rqrcode", 200),
        (long.as_str(), 400),
    ] {
        let png = qr(data).as_png(kw! {size: size}).unwrap();
        let mut image =
            rqrr::PreparedImage::prepare_from_greyscale(png.width(), png.height(), |x, y| {
                (png.get_pixel(x, y).unwrap() >> 24) as u8
            });
        let grids = image.detect_grids();
        assert_eq!(grids.len(), 1, "{data}");
        assert_eq!(grids[0].decode().unwrap().1, data);
    }
}

/// SHA-256 of the image pixels for a fixed set of inputs and options.
/// The values were recorded from 0.2.0; update them only for an intended change.
#[test]
fn png_output_snapshot() {
    use sha2::{Digest, Sha256};
    let mut h = Sha256::new();
    for data in ["hi", "https://kyan.com", "HELLO WORLD"] {
        let q = qr(data);
        for png in [
            q.as_png(kw! {}),
            q.as_png(kw! {size: 300, border_modules: 2, color: "Light Blue @ 0.5"}),
            q.as_png(kw! {module_px_size: 3, fill: (1, 2, 3, 4)}),
            q.as_png(kw! {resize_exactly_to: 77}),
            q.as_png(kw! {resize_exactly_to: 500}),
            q.as_png(kw! {resize_gte_to: 250, color: "123456"}),
        ] {
            let png = png.unwrap();
            h.update((png.width() as u64).to_le_bytes());
            for p in png.pixels() {
                h.update(p.to_be_bytes());
            }
        }
    }
    let digest: String = h.finalize().iter().map(|b| format!("{b:02x}")).collect();
    assert_eq!(
        digest,
        "f54878db0fe4c1b1e41f823cc0428f6431711a9c2b53c1b192def6e05b683134"
    );
}
