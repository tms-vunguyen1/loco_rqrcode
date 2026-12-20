//! Print a QR code in the terminal, or its SVG.
//!
//!   cargo run --example demo -- "https://loco.rs"
//!   cargo run --example demo -- --svg "https://loco.rs"

use loco_rqrcode::{QRCode, kw};

fn main() -> Result<(), loco_rqrcode::Error> {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let svg = args.iter().any(|a| a == "--svg");
    let text = args
        .iter()
        .find(|a| *a != "--svg")
        .map_or("https://loco.rs", String::as_str);

    let qr = QRCode::new(text, kw! {})?;
    if svg {
        print!("{}", qr.as_svg(kw! {use_path: true}));
    } else {
        println!(
            "{}",
            qr.to_s(kw! {dark: "██", light: "  ", quiet_zone_size: 2})
        );
    }
    Ok(())
}
