//! as_png against the gem: the returned image must match exactly (size and
//! every pixel); the encoded PNGs (`to_s`, and the file written by `file`)
//! must decode to the same pixels as the gem's. Decoding uses the `png`
//! crate, independent of the encoder under test.
#![cfg(feature = "png")]

mod common;

use common::{build, expected_error, load};
use loco_rqrcode::{Png, PngColor, PngOptions};
use serde_json::{Map, Value};
use sha2::{Digest, Sha256};
use std::collections::BTreeSet;

fn color(v: &Value) -> PngColor {
    if let Some(s) = v.get("str") {
        return PngColor::from(s.as_str().unwrap());
    }
    if let Some(i) = v.get("int") {
        return PngColor::from(i.as_u64().unwrap() as u32);
    }
    let a = v["array"].as_array().unwrap();
    let int = |i: usize| a[i]["int"].as_i64().unwrap();
    match a.len() {
        2 => PngColor::from((a[0]["str"].as_str().unwrap(), int(1) as u8)),
        3 => PngColor::from((int(0), int(1), int(2))),
        _ => PngColor::from((int(0), int(1), int(2), int(3))),
    }
}

fn options<'a>(
    opts: &'a Map<String, Value>,
    file: Option<&'a std::path::Path>,
) -> impl FnOnce(PngOptions) -> PngOptions + 'a {
    move |mut o| {
        for (k, v) in opts {
            let n = || v.as_u64().unwrap() as usize;
            o = match k.as_str() {
                "fill" => o.fill(color(v)),
                "color" => o.color(color(v)),
                "size" => o.size(n()),
                "border_modules" => o.border_modules(n()),
                "module_px_size" => o.module_px_size(n()),
                "resize_exactly_to" => o.resize_exactly_to(n()),
                "resize_gte_to" => o.resize_gte_to(n()),
                "border" => o.border(n()),
                "compression" => o.compression(n() as u8),
                _ => panic!("as_png option {k}"),
            };
        }
        match file {
            Some(path) => o.file(path),
            None => o,
        }
    }
}

/// width, height, SHA-256 of the pixels as big-endian u32, sorted distinct colours.
fn digest(width: usize, height: usize, pixels: &[u32]) -> Value {
    let mut h = Sha256::new();
    for p in pixels {
        h.update(p.to_be_bytes());
    }
    let colors: BTreeSet<u32> = pixels.iter().copied().collect();
    serde_json::json!({
        "width": width,
        "height": height,
        "sha256": h.finalize().iter().map(|b| format!("{b:02x}")).collect::<String>(),
        "colors": colors.iter().map(|c| format!("{c:08x}")).collect::<Vec<_>>(),
    })
}

fn decode(bytes: &[u8]) -> Value {
    let mut decoder = png::Decoder::new(std::io::Cursor::new(bytes));
    decoder.set_transformations(png::Transformations::EXPAND);
    let mut reader = decoder.read_info().unwrap();
    let mut buf = vec![0; reader.output_buffer_size().unwrap()];
    let info = reader.next_frame(&mut buf).unwrap();
    let px: Vec<u32> = match info.color_type {
        png::ColorType::Grayscale => buf
            .iter()
            .map(|&g| u32::from_be_bytes([g, g, g, 255]))
            .collect(),
        png::ColorType::GrayscaleAlpha => buf
            .chunks(2)
            .map(|c| u32::from_be_bytes([c[0], c[0], c[0], c[1]]))
            .collect(),
        png::ColorType::Rgb => buf
            .chunks(3)
            .map(|c| u32::from_be_bytes([c[0], c[1], c[2], 255]))
            .collect(),
        png::ColorType::Rgba => buf
            .chunks(4)
            .map(|c| u32::from_be_bytes([c[0], c[1], c[2], c[3]]))
            .collect(),
        other => panic!("unexpected colour type {other:?}"),
    };
    digest(
        info.width as usize,
        info.height as usize,
        &px[..(info.width * info.height) as usize],
    )
}

fn check(file_name: &str) -> usize {
    let dir = std::env::temp_dir().join(format!("loco_rqrcode-{file_name}-{}", std::process::id()));
    std::fs::create_dir_all(&dir).unwrap();
    let cases = load(file_name);
    for c in &cases {
        let id = c["id"].as_str().unwrap();
        let qr = build(&c["input"]).unwrap_or_else(|e| panic!("{id}: {e}"));
        let path = dir.join(format!("{id}.png"));
        let file = c["file"].as_bool().unwrap().then_some(path.as_path());
        let result = qr.as_png(options(c["options"].as_object().unwrap(), file));
        if c.get("error").is_some() {
            assert_eq!(result, Err(expected_error(c)), "{id}");
            continue;
        }
        let png: Png = result.unwrap_or_else(|e| panic!("{id}: {e}"));
        assert_eq!(
            digest(png.width(), png.height(), png.pixels()),
            c["image"],
            "{id}: image"
        );
        if !c["to_s"].is_null() {
            assert_eq!(decode(&png.to_s()), c["to_s"], "{id}: to_s");
        }
        if let Some(saved) = c.get("saved").filter(|v| !v.is_null()) {
            assert_eq!(decode(&std::fs::read(&path).unwrap()), *saved, "{id}: file");
        }
    }
    std::fs::remove_dir_all(&dir).ok();
    cases.len()
}

#[test]
fn as_png_matches_ruby() {
    assert!(check("png") > 0);
}

#[test]
fn upstream_spec_as_png_matches_ruby() {
    assert!(check("png_upstream") > 0);
}
