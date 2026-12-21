//! Timing of encoding and of each renderer: a batch is calibrated to
//! ~100 ms, run 15 times, and the median time per operation is reported.
//! Run: cargo bench

use loco_rqrcode::{Level, QRCode, kw};
use std::hint::black_box;
use std::time::{Duration, Instant};

const URL: &str = "https://github.com/tms-vunguyen1/loco_rqrcode";
const BATCHES: usize = 15;
const BATCH_TIME: Duration = Duration::from_millis(100);

fn measure(name: &str, mut f: impl FnMut()) {
    // Calibrate: double the iteration count until one batch takes BATCH_TIME.
    let mut n: u64 = 1;
    loop {
        let t = Instant::now();
        for _ in 0..n {
            f();
        }
        if t.elapsed() >= BATCH_TIME {
            break;
        }
        n *= 2;
    }
    let mut per_op: Vec<f64> = (0..BATCHES)
        .map(|_| {
            let t = Instant::now();
            for _ in 0..n {
                f();
            }
            t.elapsed().as_nanos() as f64 / n as f64
        })
        .collect();
    per_op.sort_by(f64::total_cmp);
    println!("{name}\t{:.0}", per_op[BATCHES / 2]);
}

fn main() {
    let large = "loco_rqrcode ".repeat(80)[..1000].to_string();
    println!("case\tns/op");
    measure("new: \"hello\"", || {
        black_box(QRCode::new(black_box("hello"), kw! {}).unwrap());
    });
    measure("new: URL (45 B)", || {
        black_box(QRCode::new(black_box(URL), kw! {}).unwrap());
    });
    measure("new: 1000 B, level L", || {
        black_box(QRCode::new(black_box(large.as_str()), kw! {level: Level::L}).unwrap());
    });
    let qr = QRCode::new(URL, kw! {}).unwrap();
    measure("to_s", || {
        black_box(qr.to_s(kw! {}));
    });
    measure("as_ansi", || {
        black_box(qr.as_ansi(kw! {}));
    });
    measure("as_html", || {
        black_box(qr.as_html());
    });
    measure("as_svg (rect)", || {
        black_box(qr.as_svg(kw! {}));
    });
    measure("as_svg (path)", || {
        black_box(qr.as_svg(kw! {use_path: true}));
    });
    #[cfg(feature = "png")]
    measure("as_png", || {
        black_box(qr.as_png(kw! {}).unwrap());
    });
    #[cfg(feature = "png")]
    let png = qr.as_png(kw! {}).unwrap();
    #[cfg(feature = "png")]
    measure("png.to_s()", || {
        black_box(png.to_s());
    });
}
