# loco_rqrcode

Unofficial Rust port of the [rqrcode](https://github.com/whomwah/rqrcode) Ruby gem
(rqrcode 3.2.0 / rqrcode_core 2.1.0). Not affiliated with its author.

Built for [Loco](https://loco.rs) users, works with any Rust project. The API mirrors
the gem, and the output is byte-identical to it, verified against fixtures generated
by the real gem.

> Work in progress: the encoder (`new`, `modules`, `checked`) is done. Renderers
> (`to_s`, `as_ansi`, `as_svg`, `as_html`) are next.

```rust
use loco_rqrcode::{kw, Level, QRCode};

let qr = QRCode::new("https://kyan.com", kw!{level: Level::M})?;
assert!(qr.qrcode().checked(0, 0)?);
# Ok::<(), loco_rqrcode::Error>(())
```

## License

MIT. Includes code ported from rqrcode and rqrcode_core, Copyright (c) 2008
Duncan Robertson, MIT License. See [LICENSE](LICENSE).

QR Code is a registered trademark of DENSO WAVE INCORPORATED.
