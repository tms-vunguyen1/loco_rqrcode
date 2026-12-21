//! Fixture loading shared by the test files.
#![allow(dead_code)]

use loco_rqrcode::{Error, Level, Mode, QRCode, QRCodeOptions, Segment};
use serde_json::Value;

pub fn load(name: &str) -> Vec<Value> {
    let path = format!("{}/fixtures/cases/{name}.json", env!("CARGO_MANIFEST_DIR"));
    let json: Value = serde_json::from_str(&std::fs::read_to_string(&path).unwrap()).unwrap();
    json["cases"].as_array().unwrap().clone()
}

pub fn hex(v: &Value) -> Vec<u8> {
    let s = v["hex"].as_str().unwrap();
    (0..s.len())
        .step_by(2)
        .map(|i| u8::from_str_radix(&s[i..i + 2], 16).unwrap())
        .collect()
}

pub fn level(s: &str) -> Level {
    match s {
        "l" => Level::L,
        "m" => Level::M,
        "q" => Level::Q,
        "h" => Level::H,
        _ => panic!("level {s}"),
    }
}

pub fn mode(s: &str) -> Mode {
    match s {
        "number" => Mode::Number,
        "alphanumeric" => Mode::Alphanumeric,
        "byte_8bit" => Mode::Byte8bit,
        _ => panic!("mode {s}"),
    }
}

pub fn build(input: &Value) -> loco_rqrcode::Result<QRCode> {
    let opts = input["options"].as_object().unwrap().clone();
    let apply = move |mut o: QRCodeOptions| {
        for (k, v) in &opts {
            o = match k.as_str() {
                "size" => o.size(v.as_u64().unwrap() as usize),
                "max_size" => o.max_size(v.as_u64().unwrap() as usize),
                "level" => o.level(level(v.as_str().unwrap())),
                "mode" => o.mode(mode(v.as_str().unwrap())),
                _ => panic!("option {k}"),
            };
        }
        o
    };
    match input.get("segments") {
        Some(segs) => {
            let owned: Vec<(String, Mode)> = segs
                .as_array()
                .unwrap()
                .iter()
                .map(|s| {
                    (
                        String::from_utf8(hex(s)).unwrap(),
                        mode(s["mode"].as_str().unwrap()),
                    )
                })
                .collect();
            let segments: Vec<Segment> = owned
                .iter()
                .map(|(d, m)| Segment { data: d, mode: *m })
                .collect();
            QRCode::new(segments, apply)
        }
        None => QRCode::new(hex(&input["data"]), apply),
    }
}

pub fn expected_error(c: &Value) -> Error {
    let msg = c["error"]["message"].as_str().unwrap().to_string();
    match c["error"]["kind"].as_str().unwrap() {
        "Argument" => Error::Argument(msg),
        "RunTime" => Error::RunTime(msg),
        #[cfg(feature = "png")]
        "Png" => Error::Png(msg),
        kind => panic!("unknown error kind {kind}"),
    }
}
