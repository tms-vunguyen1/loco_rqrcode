//! The encoder, checked by decoding: every code is read back with `rqrr`, an
//! independent QR decoder, and must give back the input, the version, the
//! error correction level, and (over the whole run) all 8 mask patterns.

use loco_rqrcode::{Level, Mode, QRCode, Segment, kw};
use std::collections::BTreeSet;

struct Grid<'a>(&'a [Vec<bool>]);

impl rqrr::BitGrid for Grid<'_> {
    fn size(&self) -> usize {
        self.0.len()
    }
    fn bit(&self, y: usize, x: usize) -> bool {
        self.0[y][x]
    }
}

/// Decodes the code; returns (bytes, version, ecc_level as in the format bits, mask).
fn decode(qr: &QRCode) -> (Vec<u8>, usize, u16, u16) {
    let mut bytes = Vec::new();
    let meta = rqrr::Grid::new(Grid(qr.qrcode().modules()))
        .decode_to(&mut bytes)
        .expect("rqrr could not decode the code");
    (bytes, meta.version.0, meta.ecc_level, meta.mask)
}

// Error correction level as written in the format information.
fn format_level(level: Level) -> u16 {
    match level {
        Level::L => 1,
        Level::M => 0,
        Level::Q => 3,
        Level::H => 2,
    }
}

const LEVELS: [Level; 4] = [Level::L, Level::M, Level::Q, Level::H];
const MODES: [Mode; 3] = [Mode::Number, Mode::Alphanumeric, Mode::Byte8bit];
const ALNUM: &[u8] = b"0123456789ABCDEFGHIJKLMNOPQRSTUVWXYZ $%*+-./:";

/// Small deterministic PRNG (xorshift), so failures are reproducible.
struct Rng(u64);

impl Rng {
    fn next(&mut self) -> u64 {
        self.0 ^= self.0 << 13;
        self.0 ^= self.0 >> 7;
        self.0 ^= self.0 << 17;
        self.0
    }
    fn below(&mut self, n: usize) -> usize {
        (self.next() % n as u64) as usize
    }
}

fn sample(mode: Mode, len: usize, rng: &mut Rng) -> Vec<u8> {
    (0..len)
        .map(|_| match mode {
            Mode::Number => b'0' + rng.below(10) as u8,
            Mode::Alphanumeric => ALNUM[rng.below(ALNUM.len())],
            Mode::Byte8bit => rng.below(256) as u8,
        })
        .collect()
}

#[test]
fn every_version_and_level_at_full_capacity_decodes() {
    let mut rng = Rng(0x5eed);
    let mut masks = BTreeSet::new();
    for version in 1..=40 {
        for (l, &level) in LEVELS.iter().enumerate() {
            let mode = MODES[(version + l) % 3];
            let data = sample(mode, 7100, &mut rng);
            let fits = |n: usize| {
                QRCode::new(&data[..n], kw! {size: version, level: level, mode: mode}).is_ok()
            };
            // Largest length that still fits this version (binary search).
            let (mut lo, mut hi) = (0, data.len());
            while lo < hi {
                let mid = (lo + hi).div_ceil(2);
                if fits(mid) { lo = mid } else { hi = mid - 1 }
            }
            assert!(
                lo > 0 && !fits(lo + 1),
                "v{version} {level:?}: capacity {lo}"
            );

            let qr =
                QRCode::new(&data[..lo], kw! {size: version, level: level, mode: mode}).unwrap();
            let (bytes, v, ecc, mask) = decode(&qr);
            assert_eq!(bytes, &data[..lo], "v{version} {level:?} {mode:?}");
            assert_eq!(v, version);
            assert_eq!(ecc, format_level(level));
            masks.insert(mask);
        }
    }
    assert_eq!(masks.len(), 8, "mask patterns seen: {masks:?}");
}

#[test]
fn random_inputs_decode_with_automatic_version_and_mode() {
    let mut rng = Rng(42);
    for i in 0..300 {
        let len = if rng.below(10) < 8 {
            rng.below(120)
        } else {
            120 + rng.below(800)
        };
        let data = match i % 4 {
            0 => sample(Mode::Number, len, &mut rng),
            1 => sample(Mode::Alphanumeric, len, &mut rng),
            2 => sample(Mode::Byte8bit, len, &mut rng),
            _ => "Tiếng Việt 😀 ".repeat(len / 16 + 1).into_bytes(),
        };
        let level = LEVELS[rng.below(4)];
        let qr = QRCode::new(data.as_slice(), kw! {level: level}).unwrap();
        let (bytes, v, ecc, _) = decode(&qr);
        assert_eq!(bytes, data, "case {i}");
        assert_eq!(v, qr.qrcode().version());
        assert_eq!(ecc, format_level(level));
        // Automatic mode picks the most compact one the data allows.
        let expected = match i % 4 {
            0 => Mode::Number,
            1 if !data.is_empty() => Mode::Alphanumeric,
            1 => Mode::Number,
            _ if data.is_empty() => Mode::Number,
            _ => Mode::Byte8bit,
        };
        assert_eq!(qr.qrcode().mode(), expected, "case {i}");
    }
}

#[test]
fn smallest_version_is_chosen_and_bumped_when_full() {
    // 17 bytes is version 1 at level L; one more needs version 2.
    let at = |n: usize| {
        QRCode::new("a".repeat(n), kw! {level: Level::L})
            .unwrap()
            .qrcode()
            .version()
    };
    assert_eq!(at(1), 1);
    let last_v1 = (1..100).take_while(|&n| at(n) == 1).last().unwrap();
    assert_eq!(at(last_v1 + 1), 2);
    assert_eq!(
        QRCode::new("hello", kw! {})
            .unwrap()
            .qrcode()
            .error_correction_level(),
        Level::H
    );
}

#[test]
fn multi_segment_decodes_to_the_concatenation() {
    let segments = [
        Segment {
            data: "12345",
            mode: Mode::Number,
        },
        Segment {
            data: "ABC DEF",
            mode: Mode::Alphanumeric,
        },
        Segment {
            data: "xyz Việt",
            mode: Mode::Byte8bit,
        },
    ];
    for level in LEVELS {
        let qr = QRCode::new(segments, kw! {level: level}).unwrap();
        assert!(qr.qrcode().multi_segment());
        assert_eq!(decode(&qr).0, "12345ABC DEFxyz Việt".as_bytes());
    }
}

#[test]
fn checked_matches_modules() {
    let qr = QRCode::new("checked", kw! {}).unwrap();
    let core = qr.qrcode();
    for (r, row) in core.modules().iter().enumerate() {
        for (c, &dark) in row.iter().enumerate() {
            assert_eq!(core.checked(r, c), Ok(dark));
        }
    }
    // Finder pattern corners are dark.
    let n = core.module_count();
    assert_eq!(n, core.version() * 4 + 17);
    for (r, c) in [(0, 0), (0, n - 1), (n - 1, 0)] {
        assert_eq!(core.checked(r, c), Ok(true));
    }
}

#[test]
fn errors_have_clear_messages() {
    let err = |r: loco_rqrcode::Result<QRCode>| r.err().map(|e| e.to_string());
    assert_eq!(
        err(QRCode::new("abc", kw! {mode: Mode::Number})),
        Some("Not a numeric string `abc`".into())
    );
    assert_eq!(
        err(QRCode::new("abc", kw! {mode: Mode::Alphanumeric})),
        Some("Not a alpha numeric uppercase string `abc`".into())
    );
    assert_eq!(
        err(QRCode::new("x".repeat(40), kw! {size: 1})),
        Some("code length overflow. (332>72). (Try a larger size!)".into())
    );
    assert_eq!(
        err(QRCode::new("x".repeat(100), kw! {max_size: 2})),
        Some("Data length exceed maximum capacity of version 2".into())
    );
    assert_eq!(
        err(QRCode::new("hi", kw! {size: 41})),
        Some("Given size greater than maximum possible size of 40".into())
    );
    let qr = QRCode::new("hi", kw! {}).unwrap();
    assert_eq!(
        qr.qrcode().checked(21, 0).map_err(|e| e.to_string()),
        Err("Invalid row/column pair: 21, 0".into())
    );
}

/// SHA-256 over a deterministic set of codes: version, mode and every module.
/// Decoding proves the codes are valid; this pins them down exactly, so a
/// change in version choice, mask choice or bit layout cannot slip through.
/// The values were recorded from 0.2.0; update them only for an intended change.
#[test]
fn encoder_output_snapshot() {
    use sha2::{Digest, Sha256};
    let mut h = Sha256::new();
    let mut feed = |qr: &QRCode| {
        let core = qr.qrcode();
        h.update([core.version() as u8, core.mode() as u8]);
        for row in core.modules() {
            h.update(row.iter().map(|&b| b as u8).collect::<Vec<_>>());
        }
    };
    // Automatic version choice at every length up to 300, for each level and mode.
    let mut rng = Rng(7);
    for level in LEVELS {
        for mode in MODES {
            let data = sample(mode, 300, &mut rng);
            for n in 1..=300 {
                feed(&QRCode::new(&data[..n], kw! {level: level, mode: mode}).unwrap());
            }
        }
    }
    // Every version, explicitly.
    for version in 1..=40 {
        feed(&QRCode::new("snapshot", kw! {size: version, level: Level::M}).unwrap());
    }
    let digest: String = h.finalize().iter().map(|b| format!("{b:02x}")).collect();
    assert_eq!(
        digest,
        "c46972e7e00a4f7b689eb14bdc54a5f82bfd3fda7972d99fb906632eb5f563fa"
    );
}
