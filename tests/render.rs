//! Renderers: each output is read back and compared with the module matrix,
//! then a snapshot pins the exact bytes.

use loco_rqrcode::{QRCode, kw, sym};

fn qr(data: &str) -> QRCode {
    QRCode::new(data, kw! {}).unwrap()
}

fn dark_count(q: &QRCode) -> usize {
    q.qrcode()
        .modules()
        .iter()
        .flatten()
        .filter(|&&d| d)
        .count()
}

const INPUTS: [&str; 4] = [
    "a",
    "https://kyan.com",
    "HELLO WORLD",
    "a longer input that needs version seven or so ........",
];

#[test]
fn to_s_maps_every_module() {
    for input in INPUTS {
        let q = qr(input);
        let n = q.qrcode().module_count();
        let text = q.to_s(kw! {});
        let lines: Vec<&str> = text.split('\n').collect();
        assert_eq!(lines.len(), n);
        for (row, line) in q.qrcode().modules().iter().zip(&lines) {
            let expected: String = row.iter().map(|&d| if d { 'x' } else { ' ' }).collect();
            assert_eq!(*line, expected);
        }
        // Custom strings; the quiet zone adds rows above and below, and a
        // margin at the start of each row (not at the end).
        let text = q.to_s(kw! {dark: "██", light: "  ", quiet_zone_size: 2});
        let lines: Vec<&str> = text.split('\n').collect();
        assert_eq!(lines.len(), n + 4);
        assert!(lines.iter().all(|l| l.chars().count() == (n + 2) * 2));
        assert!(lines[0].chars().all(|c| c == ' '));
        assert!(lines[2].starts_with("    ██"));
    }
}

#[test]
fn as_html_has_one_cell_per_module() {
    for input in INPUTS {
        let q = qr(input);
        let n = q.qrcode().module_count();
        let html = q.as_html();
        assert!(html.starts_with("<table><tr>") && html.ends_with("</tr></table>"));
        assert_eq!(html.matches("<tr>").count(), n);
        assert_eq!(
            html.matches(r#"<td class="black"></td>"#).count(),
            dark_count(&q)
        );
        assert_eq!(html.matches("<td ").count(), n * n);
    }
}

#[test]
fn as_ansi_rows_rebuild_the_modules() {
    for input in INPUTS {
        let q = qr(input);
        let n = q.qrcode().module_count();
        let out = q.as_ansi(kw! {light: "L", dark: "D", fill_character: "#", quiet_zone_size: 2});
        let rows: Vec<&str> = out.split("\x1b[m\n").filter(|r| !r.is_empty()).collect();
        assert_eq!(rows.len(), n + 4);
        for (r, row) in rows[2..n + 2].iter().enumerate() {
            // Each "#" takes the colour of the last "L" or "D" before it.
            let mut colour = 'L';
            let mut cells = Vec::new();
            for c in row.chars() {
                match c {
                    'L' | 'D' => colour = c,
                    '#' => cells.push(colour == 'D'),
                    other => panic!("unexpected {other:?}"),
                }
            }
            assert_eq!(cells.len(), n + 4);
            assert_eq!(
                &cells[2..n + 2],
                q.qrcode().modules()[r].as_slice(),
                "row {r}"
            );
        }
        // Defaults: ANSI white/black backgrounds, two spaces, quiet zone 4.
        let default = q.as_ansi(kw! {});
        assert!(default.starts_with("\x1b[47m"));
        assert_eq!(default.matches("\x1b[m\n").count(), n + 8);
    }
}

fn attr<'a>(svg: &'a str, name: &str) -> &'a str {
    let start = svg.find(&format!(r#" {name}=""#)).unwrap() + name.len() + 3;
    &svg[start..start + svg[start..].find('"').unwrap()]
}

#[test]
fn as_svg_rects_match_the_modules() {
    for input in INPUTS {
        let q = qr(input);
        let n = q.qrcode().module_count() as i64;
        let svg = q.as_svg(kw! {module_size: 4, offset: 3, color: "f00", fill: "fff"});
        assert!(svg.starts_with(r#"<?xml version="1.0" standalone="yes"?><svg "#));
        assert_eq!(attr(&svg, "width"), (n * 4 + 6).to_string());
        // One background rect, then one rect per dark module, at its position.
        let rects: Vec<&str> = svg.split("<rect ").skip(1).collect();
        assert_eq!(rects.len(), dark_count(&q) + 1);
        assert!(rects[0].contains(r##"fill="#fff""##));
        for rect in &rects[1..] {
            let x: i64 = attr(&format!(" {rect}"), "x").parse().unwrap();
            let y: i64 = attr(&format!(" {rect}"), "y").parse().unwrap();
            let (col, row) = (((x - 3) / 4) as usize, ((y - 3) / 4) as usize);
            assert!(q.qrcode().modules()[row][col], "rect at {row},{col}");
            assert!(rect.contains(r##"fill="#f00""##));
        }
    }
}

/// Fills the path with the even-odd rule at every module centre.
fn rasterize_path(d: &str, n: usize) -> Vec<Vec<bool>> {
    // Vertical edges as (x, y0, y1).
    let mut verticals = Vec::new();
    let (mut x, mut y) = (0i64, 0i64);
    let mut start = (0i64, 0i64);
    let mut rest = d;
    while !rest.is_empty() {
        let cmd_len = if rest.starts_with("h-") || rest.starts_with("v-") {
            2
        } else {
            1
        };
        let (cmd, tail) = rest.split_at(cmd_len);
        let num_len = tail
            .find(|c: char| !c.is_ascii_digit() && c != ' ')
            .unwrap_or(tail.len());
        let nums: Vec<i64> = tail[..num_len]
            .split(' ')
            .filter(|s| !s.is_empty())
            .map(|s| s.parse().unwrap())
            .collect();
        match cmd {
            "M" => {
                (x, y) = (nums[0], nums[1]);
                start = (x, y);
            }
            "h" => x += nums[0],
            "h-" => x -= nums[0],
            "v" => {
                verticals.push((x, y, y + nums[0]));
                y += nums[0];
            }
            "v-" => {
                verticals.push((x, y - nums[0], y));
                y -= nums[0];
            }
            // Closing straight back to the start can itself be a vertical edge.
            "z" => {
                if x == start.0 && y != start.1 {
                    verticals.push((x, y.min(start.1), y.max(start.1)));
                }
                (x, y) = start;
            }
            other => panic!("unexpected path command {other}"),
        }
        rest = &tail[num_len..];
    }
    (0..n)
        .map(|row| {
            (0..n)
                .map(|col| {
                    let crossings = verticals
                        .iter()
                        .filter(|&&(vx, y0, y1)| {
                            vx <= col as i64 && y0 <= row as i64 && (row as i64) < y1
                        })
                        .count();
                    crossings % 2 == 1
                })
                .collect()
        })
        .collect()
}

#[test]
fn as_svg_path_draws_exactly_the_dark_modules() {
    for input in INPUTS {
        let q = qr(input);
        let svg =
            q.as_svg(kw! {use_path: true, color: sym("teal"), viewbox: true, standalone: false});
        assert!(
            svg.starts_with("<path "),
            "standalone: false leaves only the path"
        );
        assert!(svg.contains(r#"fill="teal""#));
        let d = attr(&svg, "d");
        assert_eq!(
            rasterize_path(d, q.qrcode().module_count()),
            q.qrcode().modules()
        );
    }
}

#[test]
fn as_svg_options() {
    let q = qr("options");
    let n = q.qrcode().module_count();
    let svg = q
        .as_svg(kw! {viewbox: true, offset_x: 5, svg_attributes: [("id", "qr"), ("class", "a b")]});
    assert!(svg.contains(&format!(r#"viewBox="0 0 {} {}""#, n * 11 + 10, n * 11)));
    let open_tag = &svg[..svg.find('>').unwrap()];
    assert!(!open_tag.contains(" width="));
    assert!(svg.contains(r#" id="qr" class="a b">"#));
    assert!(q.as_svg(kw! {}).contains(r#"shape-rendering="crispEdges""#));
    assert!(
        q.as_svg(kw! {shape_rendering: "auto"})
            .contains(r#"shape-rendering="auto""#)
    );
}

/// SHA-256 of every renderer's output for a fixed set of codes and options.
/// The values were recorded from 0.2.0; update them only for an intended change.
#[test]
fn renderer_output_snapshot() {
    use sha2::{Digest, Sha256};
    let mut h = Sha256::new();
    for input in INPUTS {
        let q = qr(input);
        for out in [
            q.to_s(kw! {}),
            q.to_s(kw! {dark: "ab", light: "c", quiet_zone_size: 2}),
            q.as_ansi(kw! {}),
            q.as_ansi(kw! {fill_character: "m", quiet_zone_size: 1}),
            q.as_html(),
            q.as_svg(kw! {}),
            q.as_svg(kw! {use_path: true, module_size: 3, offset_x: 5, offset_y: 6, fill: "eee", color: sym("blue")}),
            q.as_svg(kw! {viewbox: true, standalone: false, offset: -4}),
        ] {
            h.update((out.len() as u64).to_le_bytes());
            h.update(out.as_bytes());
        }
    }
    let digest: String = h.finalize().iter().map(|b| format!("{b:02x}")).collect();
    assert_eq!(
        digest,
        "4ca0baf354c46e8272d24ba332750a620e955f76d6e50d0a35561131d42be041"
    );
}
