//! Write an HTML page showing every renderer side by side with the Ruby call
//! it ports. Used for the demo video.
//!
//!   cargo run --example demo_page -- target/demo/index.html

use loco_rqrcode::{QRCode, kw};

const TEXT: &str = "https://github.com/tms-vunguyen1/loco_rqrcode";

fn escape(s: &str) -> String {
    s.replace('&', "&amp;")
        .replace('<', "&lt;")
        .replace('>', "&gt;")
}

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let out = std::env::args()
        .nth(1)
        .unwrap_or_else(|| "target/demo/index.html".into());
    let qr = QRCode::new(TEXT, kw! {})?;

    // (tab id, Ruby call, Rust call, rendered output)
    let tabs = [
        (
            "svg",
            "qr.as_svg(module_size: 6)",
            "qr.as_svg(kw!{module_size: 6})",
            qr.as_svg(kw! {module_size: 6}),
        ),
        (
            "path",
            "qr.as_svg(use_path: true, color: :teal, module_size: 6)",
            "qr.as_svg(kw!{use_path: true, color: sym(\"teal\"), module_size: 6})",
            qr.as_svg(kw! {use_path: true, color: loco_rqrcode::sym("teal"), module_size: 6}),
        ),
        ("html", "qr.as_html", "qr.as_html()", qr.as_html()),
        (
            "text",
            "qr.to_s(dark: \"#\", light: \" \")",
            "qr.to_s(kw!{dark: \"#\", light: \" \"})",
            format!(
                "<pre class=\"text\">{}</pre>",
                escape(&qr.to_s(kw! {dark: "#", light: " "}))
            ),
        ),
    ];

    let buttons: String = tabs
        .iter()
        .map(|(id, ruby, _, _)| {
            format!(
                r#"<button data-tab="{id}">{}</button>"#,
                escape(ruby.trim_start_matches("qr."))
            )
        })
        .collect();
    let panels: String = tabs
        .iter()
        .map(|(id, ruby, rust, html)| {
            format!(
                r#"<section id="{id}" hidden><div class="code"><div><h3>Ruby (rqrcode)</h3><code>{}</code></div><div><h3>Rust (loco_rqrcode)</h3><code>{}</code></div></div><div class="qr">{html}</div><p class="size">{} bytes of output</p></section>"#,
                escape(ruby),
                escape(rust),
                html.len()
            )
        })
        .collect();

    let page = format!(
        r#"<!doctype html><html lang="en"><head><meta charset="utf-8"><title>loco_rqrcode demo</title><link rel="icon" href="data:,">
<style>
body{{font:16px system-ui,sans-serif;margin:0;background:#f6f7f9;color:#1d2433}}
header{{background:#1d2433;color:#fff;padding:20px 32px}}header h1{{margin:0;font-size:24px}}header p{{margin:6px 0 0;opacity:.8}}
main{{padding:24px 32px}}.tabs{{display:flex;gap:8px;flex-wrap:wrap;margin-bottom:16px}}
button{{font:14px ui-monospace,monospace;padding:8px 12px;border:1px solid #c5cad3;border-radius:6px;background:#fff;cursor:pointer}}
button[aria-pressed=true]{{background:#1d2433;color:#fff;border-color:#1d2433}}
.code{{display:grid;grid-template-columns:1fr 1fr;gap:12px}}.code div{{background:#fff;border:1px solid #dde1e7;border-radius:8px;padding:10px 14px}}
h3{{margin:0 0 6px;font-size:13px;color:#5b6475;text-transform:uppercase;letter-spacing:.04em}}code{{font:14px ui-monospace,monospace}}
.qr{{margin-top:16px;display:flex;justify-content:center;background:#fff;border:1px solid #dde1e7;border-radius:8px;padding:16px}}
.qr td{{width:6px;height:6px;padding:0}}.qr table{{border-collapse:collapse}}.black{{background:#000}}.white{{background:#fff}}
.text{{font:7px/7px ui-monospace,monospace;margin:0}}.size{{color:#5b6475;font-size:13px;text-align:center}}
</style></head><body>
<header><h1>loco_rqrcode</h1><p>The rqrcode Ruby gem, ported to Rust. Encoding: {text}</p></header>
<main><div class="tabs" role="tablist">{buttons}</div>{panels}</main>
<script>
const show = id => document.querySelectorAll('section').forEach(s => s.hidden = s.id !== id) ||
  document.querySelectorAll('button').forEach(b => b.setAttribute('aria-pressed', b.dataset.tab === id));
document.querySelectorAll('button').forEach(b => b.onclick = () => show(b.dataset.tab));
show('svg');
</script></body></html>"#,
        text = escape(TEXT),
    );
    if let Some(dir) = std::path::Path::new(&out).parent() {
        std::fs::create_dir_all(dir)?;
    }
    std::fs::write(&out, page)?;
    println!("wrote {out}");
    Ok(())
}
