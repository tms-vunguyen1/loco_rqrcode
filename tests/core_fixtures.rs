//! Replays the fixtures generated from the real gem (fixtures/ruby/generate.rb)
//! and requires byte-identical results.

use loco_rqrcode::{Error, Level, Mode, QRCode, QRCodeOptions, Segment};
use serde_json::Value;
use std::collections::BTreeSet;

fn load(name: &str) -> Vec<Value> {
    let path = format!("{}/fixtures/cases/{name}.json", env!("CARGO_MANIFEST_DIR"));
    let json: Value = serde_json::from_str(&std::fs::read_to_string(&path).unwrap()).unwrap();
    json["cases"].as_array().unwrap().clone()
}

fn hex(v: &Value) -> Vec<u8> {
    let s = v["hex"].as_str().unwrap();
    (0..s.len())
        .step_by(2)
        .map(|i| u8::from_str_radix(&s[i..i + 2], 16).unwrap())
        .collect()
}

fn level(s: &str) -> Level {
    match s {
        "l" => Level::L,
        "m" => Level::M,
        "q" => Level::Q,
        "h" => Level::H,
        _ => panic!("level {s}"),
    }
}

fn mode(s: &str) -> Mode {
    match s {
        "number" => Mode::Number,
        "alphanumeric" => Mode::Alphanumeric,
        "byte_8bit" => Mode::Byte8bit,
        _ => panic!("mode {s}"),
    }
}

fn build(input: &Value) -> loco_rqrcode::Result<QRCode> {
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

fn expected_error(c: &Value) -> Error {
    let msg = c["error"]["message"].as_str().unwrap().to_string();
    match c["error"]["kind"].as_str().unwrap() {
        "Argument" => Error::Argument(msg),
        _ => Error::RunTime(msg),
    }
}

/// Mask pattern read back from the format information (rows 0..=8, column 8).
fn mask_of(modules: &[Vec<bool>]) -> u32 {
    let n = modules.len();
    let mut bits = 0u32;
    for i in 0..15 {
        let row = if i < 6 {
            i
        } else if i < 8 {
            i + 1
        } else {
            n - 15 + i
        };
        if modules[row][8] {
            bits |= 1 << i;
        }
    }
    const G15_MASK: u32 = 1 << 14 | 1 << 12 | 1 << 10 | 1 << 4 | 1 << 1;
    ((bits ^ G15_MASK) >> 10) & 7
}

/// Checks one case; returns (version, level, mask) for the coverage report.
fn check_case(c: &Value) -> Option<(usize, Level, u32)> {
    let id = c["id"].as_str().unwrap();
    let result = build(&c["input"]);
    if c.get("error").is_some() {
        match result {
            Err(e) => assert_eq!(e, expected_error(c), "{id}"),
            Ok(_) => panic!("{id}: expected error {:?}", c["error"]),
        }
        return None;
    }
    let qr = result.unwrap_or_else(|e| panic!("{id}: unexpected error {e:?}"));
    let core = qr.qrcode();
    let exp = &c["expected"];
    assert_eq!(
        core.version() as u64,
        exp["version"].as_u64().unwrap(),
        "{id}: version"
    );
    assert_eq!(
        core.module_count() as u64,
        exp["module_count"].as_u64().unwrap(),
        "{id}"
    );
    let ruby_mode = match core.mode() {
        Mode::Number => "mode_number",
        Mode::Alphanumeric => "mode_alpha_numk",
        Mode::Byte8bit => "mode_8bit_byte",
    };
    assert_eq!(ruby_mode, exp["mode"].as_str().unwrap(), "{id}: mode");
    assert_eq!(
        core.multi_segment(),
        exp["multi_segment"].as_bool().unwrap(),
        "{id}"
    );
    let ruby_level = format!("{:?}", core.error_correction_level()).to_lowercase();
    assert_eq!(
        ruby_level,
        exp["error_correction_level"].as_str().unwrap(),
        "{id}: level"
    );
    let rows: Vec<String> = core
        .modules()
        .iter()
        .map(|r| r.iter().map(|m| if *m { '1' } else { '0' }).collect())
        .collect();
    let want: Vec<&str> = exp["modules"]
        .as_array()
        .unwrap()
        .iter()
        .map(|r| r.as_str().unwrap())
        .collect();
    assert!(rows == want, "{id}: modules differ");
    Some((
        core.version(),
        core.error_correction_level(),
        mask_of(core.modules()),
    ))
}

#[test]
fn core_matches_ruby_with_full_coverage() {
    let mut versions_levels = BTreeSet::new();
    let mut masks = BTreeSet::new();
    let (mut ok, mut errors) = (0, 0);
    for file in [
        "core_grid",
        "core_fit",
        "core_random",
        "core_edge",
        "core_upstream",
    ] {
        for c in load(file) {
            match check_case(&c) {
                Some((v, l, m)) => {
                    versions_levels.insert((v, format!("{l:?}")));
                    masks.insert(m);
                    ok += 1;
                }
                None => errors += 1,
            }
        }
    }
    assert_eq!(versions_levels.len(), 40 * 4, "version x level coverage");
    assert_eq!(masks.len(), 8, "mask coverage: {masks:?}");
    assert!(errors > 0 && ok > 0);
}

#[test]
fn checked_matches_ruby() {
    for c in load("core_checked") {
        let (row, col) = (c["row"].as_i64().unwrap(), c["col"].as_i64().unwrap());
        // Negative indices cannot be expressed with usize (documented difference).
        if row < 0 || col < 0 {
            continue;
        }
        let qr = build(&c["input"]).unwrap();
        let got = qr.qrcode().checked(row as usize, col as usize);
        match c.get("error") {
            Some(_) => assert_eq!(got, Err(expected_error(&c))),
            None => assert_eq!(got, Ok(c["expected"].as_bool().unwrap())),
        }
    }
}
