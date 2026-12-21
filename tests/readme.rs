//! Keeps the READMEs honest. Their Rust examples run as doctests (see lib.rs);
//! this checks the printed output they show.

use loco_rqrcode::{QRCode, kw};

/// The `to_s` output shown under "Basic usage" must be what the crate prints.
#[test]
fn basic_usage_output_matches_the_crate() {
    let qr = QRCode::new("https://kyan.com", kw! {}).unwrap();
    let actual = qr.to_s(kw! {});
    let readmes = [
        ("README.md", include_str!("../README.md")),
        ("README.ja.md", include_str!("../README.ja.md")),
        ("README.vi.md", include_str!("../README.vi.md")),
    ];
    for (name, readme) in readmes {
        let block = readme
            .split("```text\n")
            .find(|b| b.starts_with("xxxxxxx"))
            .unwrap_or_else(|| panic!("{name}: basic usage output block missing"));
        let shown: Vec<&str> = block.lines().take_while(|l| *l != "...").collect();
        assert!(shown.len() >= 6, "{name}: too few lines shown");
        for (i, line) in shown.iter().enumerate() {
            assert_eq!(Some(*line), actual.lines().nth(i), "{name}: line {i}");
        }
    }
}
