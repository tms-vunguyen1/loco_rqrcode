//! Keeps the READMEs honest: every Rust cell of the "Ruby → Rust" table must
//! compile and run, and every Fidelity table must match the fixture counts.
//! (The Rust examples of all three READMEs run as doctests, see lib.rs.)

mod common;

use loco_rqrcode::{Error, Level, Mode, QRCode, Segment, kw, sym};

#[test]
fn ruby_to_rust_table_rows_compile_and_run() -> Result<(), Error> {
    let qr = QRCode::new("hello", kw! {})?;
    QRCode::new("hello", kw! {level: Level::M, size: 4})?;
    QRCode::new("123", kw! {mode: Mode::Number})?;
    QRCode::new(
        [
            Segment {
                data: "foo",
                mode: Mode::Byte8bit,
            },
            Segment {
                data: "BAR1",
                mode: Mode::Alphanumeric,
            },
        ],
        kw! {},
    )?;
    qr.to_s(kw! {dark: "#", light: "."});
    qr.as_ansi(kw! {quiet_zone_size: 2});
    qr.as_html();
    qr.as_svg(kw! {module_size: 4, color: "f00"});
    qr.as_svg(kw! {color: sym("red")});
    qr.as_svg(kw! {svg_attributes: [("id", "qr")]});
    qr.qrcode().checked(0, 0)?;
    let _ = (
        qr.qrcode().modules(),
        qr.qrcode().version(),
        qr.qrcode().mode(),
    );
    assert!(matches!(
        QRCode::new("a", kw! {mode: Mode::Number}),
        Err(Error::Argument(_))
    ));
    assert!(matches!(
        QRCode::new("x".repeat(40), kw! {size: 1}),
        Err(Error::RunTime(_))
    ));
    Ok(())
}

#[test]
fn fidelity_tables_match_fixture_counts() {
    let count = |files: &[&str], method: Option<&str>| -> usize {
        files
            .iter()
            .flat_map(|f| common::load(f))
            .filter(|c| method.is_none_or(|m| c["method"] == m))
            .count()
    };
    let core = &[
        "core_grid",
        "core_fit",
        "core_random",
        "core_edge",
        "core_upstream",
    ];
    let render = &["render", "render_upstream"];
    // First cell of each Fidelity row (same in every language) -> fixture count.
    let rows = [
        (
            "`new`, `modules`, `version`, `mode`, errors",
            count(core, None),
        ),
        ("`checked`", count(&["core_checked"], None)),
        ("`to_s`", count(render, Some("to_s"))),
        ("`as_ansi`", count(render, Some("as_ansi"))),
        ("`as_html`", count(render, Some("as_html"))),
        ("`as_svg` (rect and path)", count(render, Some("as_svg"))),
        (
            "`as_png` (image, `to_s`, `file`)",
            count(&["png", "png_upstream"], None),
        ),
    ];
    let readmes = [
        ("README.md", include_str!("../README.md")),
        ("README.ja.md", include_str!("../README.ja.md")),
        ("README.vi.md", include_str!("../README.vi.md")),
    ];
    for (name, readme) in readmes {
        for (feature, n) in &rows {
            let line = readme
                .lines()
                .find(|l| l.starts_with(&format!("| {feature} |")) && l.ends_with("| 100% |"))
                .unwrap_or_else(|| panic!("{name}: Fidelity row for {feature} missing"));
            let cases = line.split('|').nth(2).unwrap().trim();
            assert!(
                cases.starts_with(&fmt(*n))
                    && !cases[fmt(*n).len()..]
                        .starts_with(|c: char| c.is_ascii_digit() || c == ','),
                "{name}: {feature} says {cases:?}, fixtures have {n}"
            );
        }
    }
}

/// 2335 -> "2,335", as written in the READMEs.
fn fmt(n: usize) -> String {
    let s = n.to_string();
    let mut out = String::new();
    for (i, c) in s.chars().enumerate() {
        if i > 0 && (s.len() - i) % 3 == 0 {
            out.push(',');
        }
        out.push(c);
    }
    out
}

/// The `to_s` output shown under "Basic usage" must be what the crate prints
/// (it is also, character for character, what rqrcode's own README shows).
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
