//! Keeps README.md honest: every Rust cell of the "Ruby → Rust" table must
//! compile and run, and the Fidelity table must match the fixture counts.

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
fn fidelity_table_matches_fixture_counts() {
    let readme = include_str!("../README.md");
    let count = |files: &[&str], method: Option<&str>| -> usize {
        files
            .iter()
            .flat_map(|f| common::load(f))
            .filter(|c| method.is_none_or(|m| c["method"] == m))
            .count()
    };
    let core = count(
        &[
            "core_grid",
            "core_fit",
            "core_random",
            "core_edge",
            "core_upstream",
        ],
        None,
    );
    let rows = [
        (format!("| {} (incl.", fmt(core)), core),
        ("| `checked` | ".to_string(), count(&["core_checked"], None)),
        (
            "| `to_s` | ".into(),
            count(&["render", "render_upstream"], Some("to_s")),
        ),
        (
            "| `as_ansi` | ".into(),
            count(&["render", "render_upstream"], Some("as_ansi")),
        ),
        (
            "| `as_html` | ".into(),
            count(&["render", "render_upstream"], Some("as_html")),
        ),
        (
            "| `as_svg` (rect and path) | ".into(),
            count(&["render", "render_upstream"], Some("as_svg")),
        ),
    ];
    for (prefix, n) in rows {
        let line = readme.lines().find(|l| {
            l.contains(prefix.trim_start_matches("| ").trim_end_matches(" | "))
                && l.ends_with("| 100% |")
        });
        let line = line.unwrap_or_else(|| panic!("README row for {prefix:?} missing"));
        assert!(
            line.contains(&format!("| {} ", fmt(n))) || line.contains(&format!("| {} (", fmt(n))),
            "README says {line:?}, fixtures have {n}"
        );
    }
}

/// 2335 -> "2,335", as written in the README.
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
