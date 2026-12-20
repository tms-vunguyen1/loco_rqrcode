//! Renderer output (to_s, as_ansi, as_html, as_svg) must be byte-identical to
//! the gem, for the generated cases and for every call in rqrcode's own specs.

mod common;

use common::{build, load};
use loco_rqrcode::{AnsiOptions, Color, SvgOptions, ToSOptions, sym};
use serde_json::{Map, Value};

fn s(v: &Value) -> String {
    v.as_str().unwrap().to_string()
}

fn int(v: &Value) -> i64 {
    v.as_i64().unwrap()
}

fn color(v: &Value) -> Color {
    match v.get("named") {
        Some(name) => sym(s(name)),
        None => Color::from(s(&v["hex"])),
    }
}

fn to_s_options(opts: &Map<String, Value>) -> impl FnOnce(ToSOptions) -> ToSOptions + '_ {
    move |mut o| {
        for (k, v) in opts {
            o = match k.as_str() {
                "dark" => o.dark(s(v)),
                "light" => o.light(s(v)),
                "quiet_zone_size" => o.quiet_zone_size(int(v) as usize),
                _ => panic!("to_s option {k}"),
            };
        }
        o
    }
}

fn ansi_options(opts: &Map<String, Value>) -> impl FnOnce(AnsiOptions) -> AnsiOptions + '_ {
    move |mut o| {
        for (k, v) in opts {
            o = match k.as_str() {
                "dark" => o.dark(s(v)),
                "light" => o.light(s(v)),
                "fill_character" => o.fill_character(s(v)),
                "quiet_zone_size" => o.quiet_zone_size(int(v) as usize),
                _ => panic!("as_ansi option {k}"),
            };
        }
        o
    }
}

fn svg_options(opts: &Map<String, Value>) -> impl FnOnce(SvgOptions) -> SvgOptions + '_ {
    move |mut o| {
        for (k, v) in opts {
            o = match k.as_str() {
                "offset" => o.offset(int(v)),
                "offset_x" => o.offset_x(int(v)),
                "offset_y" => o.offset_y(int(v)),
                "module_size" => o.module_size(int(v)),
                "fill" => o.fill(color(v)),
                "color" => o.color(color(v)),
                "shape_rendering" => o.shape_rendering(s(v)),
                "standalone" => o.standalone(v.as_bool().unwrap()),
                "use_path" => o.use_path(v.as_bool().unwrap()),
                "viewbox" => o.viewbox(v.as_bool().unwrap()),
                "svg_attributes" => o.svg_attributes(
                    v.as_array()
                        .unwrap()
                        .iter()
                        .map(|pair| (s(&pair[0]), s(&pair[1]))),
                ),
                _ => panic!("as_svg option {k}"),
            };
        }
        o
    }
}

fn check(file: &str) -> usize {
    let cases = load(file);
    for c in &cases {
        let id = c["id"].as_str().unwrap();
        let qr = build(&c["input"]).unwrap_or_else(|e| panic!("{id}: {e}"));
        let opts = c["options"].as_object().unwrap();
        let got = match c["method"].as_str().unwrap() {
            "to_s" => qr.to_s(to_s_options(opts)),
            "as_ansi" => qr.as_ansi(ansi_options(opts)),
            "as_html" => qr.as_html(),
            "as_svg" => qr.as_svg(svg_options(opts)),
            m => panic!("{id}: method {m}"),
        };
        let want = c["expected"].as_str().unwrap();
        if got != want {
            let at = got
                .bytes()
                .zip(want.bytes())
                .take_while(|(a, b)| a == b)
                .count();
            panic!(
                "{id}: output differs at byte {at}\n got: {:?}\nwant: {:?}",
                &got[at.saturating_sub(40)..(at + 40).min(got.len())],
                &want[at.saturating_sub(40)..(at + 40).min(want.len())],
            );
        }
    }
    cases.len()
}

#[test]
fn renders_match_ruby() {
    assert!(check("render") > 0);
}

#[test]
fn upstream_spec_renders_match_ruby() {
    assert!(check("render_upstream") > 0);
}
