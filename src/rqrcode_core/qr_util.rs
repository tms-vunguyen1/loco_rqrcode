// Ported from rqrcode_core 2.1.0, lib/rqrcode_core/qrcode/qr_util.rb
// Copyright (c) 2008 Duncan Robertson. MIT License, see LICENSE.

use super::qr_code::{Error, QRMode, Result};
use super::qr_math::gexp;
use super::qr_polynomial::QRPolynomial;

pub(crate) const PATTERN_POSITION_TABLE: [&[usize]; 40] = [
    &[],
    &[6, 18],
    &[6, 22],
    &[6, 26],
    &[6, 30],
    &[6, 34],
    &[6, 22, 38],
    &[6, 24, 42],
    &[6, 26, 46],
    &[6, 28, 50],
    &[6, 30, 54],
    &[6, 32, 58],
    &[6, 34, 62],
    &[6, 26, 46, 66],
    &[6, 26, 48, 70],
    &[6, 26, 50, 74],
    &[6, 30, 54, 78],
    &[6, 30, 56, 82],
    &[6, 30, 58, 86],
    &[6, 34, 62, 90],
    &[6, 28, 50, 72, 94],
    &[6, 26, 50, 74, 98],
    &[6, 30, 54, 78, 102],
    &[6, 28, 54, 80, 106],
    &[6, 32, 58, 84, 110],
    &[6, 30, 58, 86, 114],
    &[6, 34, 62, 90, 118],
    &[6, 26, 50, 74, 98, 122],
    &[6, 30, 54, 78, 102, 126],
    &[6, 26, 52, 78, 104, 130],
    &[6, 30, 56, 82, 108, 134],
    &[6, 34, 60, 86, 112, 138],
    &[6, 30, 58, 86, 114, 142],
    &[6, 34, 62, 90, 118, 146],
    &[6, 30, 54, 78, 102, 126, 150],
    &[6, 24, 50, 76, 102, 128, 154],
    &[6, 28, 54, 80, 106, 132, 158],
    &[6, 32, 58, 84, 110, 136, 162],
    &[6, 26, 54, 82, 110, 138, 166],
    &[6, 30, 58, 86, 114, 142, 170],
];

const G15: u32 = 1 << 10 | 1 << 8 | 1 << 5 | 1 << 4 | 1 << 2 | 1 << 1 | 1;
const G18: u32 = 1 << 12 | 1 << 11 | 1 << 10 | 1 << 9 | 1 << 8 | 1 << 5 | 1 << 2 | 1;
const G15_MASK: u32 = 1 << 14 | 1 << 12 | 1 << 10 | 1 << 4 | 1 << 1;

const DEMERIT_POINTS_1: u64 = 3;
const DEMERIT_POINTS_2: u64 = 3;
const DEMERIT_POINTS_3: u64 = 40;
const DEMERIT_POINTS_4: f64 = 10.0;

type Modules = [Vec<Option<bool>>];

// ruby: QRUtil.max_size
pub(crate) fn max_size() -> usize {
    PATTERN_POSITION_TABLE.len()
}

// ruby: QRUtil.get_bch_format_info
pub(crate) fn get_bch_format_info(data: u32) -> u32 {
    let mut d = data << 10;
    while get_bch_digit(d) >= get_bch_digit(G15) {
        d ^= G15 << (get_bch_digit(d) - get_bch_digit(G15));
    }
    ((data << 10) | d) ^ G15_MASK
}

// ruby: QRUtil.get_bch_version
pub(crate) fn get_bch_version(data: u32) -> u32 {
    let mut d = data << 12;
    while get_bch_digit(d) >= get_bch_digit(G18) {
        d ^= G18 << (get_bch_digit(d) - get_bch_digit(G18));
    }
    (data << 12) | d
}

// ruby: QRUtil.get_bch_digit (rszf on a non-negative value is a plain shift)
fn get_bch_digit(mut data: u32) -> u32 {
    let mut digit = 0;
    while data != 0 {
        digit += 1;
        data >>= 1;
    }
    digit
}

// ruby: QRUtil.get_pattern_positions
pub(crate) fn get_pattern_positions(version: usize) -> &'static [usize] {
    PATTERN_POSITION_TABLE[version - 1]
}

// ruby: QRMASKCOMPUTATIONS via QRUtil.get_mask
pub(crate) fn get_mask(mask_pattern: u32, i: usize, j: usize) -> bool {
    match mask_pattern {
        0 => (i + j) % 2 == 0,
        1 => i % 2 == 0,
        2 => j % 3 == 0,
        3 => (i + j) % 3 == 0,
        4 => (i / 2 + j / 3) % 2 == 0,
        5 => (i * j) % 2 + (i * j) % 3 == 0,
        6 => ((i * j) % 2 + (i * j) % 3) % 2 == 0,
        _ => ((i * j) % 3 + (i + j) % 2) % 2 == 0,
    }
}

// ruby: QRUtil.get_error_correct_polynomial
pub(crate) fn get_error_correct_polynomial(error_correct_length: usize) -> Result<QRPolynomial> {
    let mut a = QRPolynomial::new(&[Some(1)], 0)?;
    for i in 0..error_correct_length {
        a = a.multiply(&QRPolynomial::new(&[Some(1), Some(gexp(i as i32))], 0)?)?;
    }
    Ok(a)
}

// ruby: QRUtil.get_length_in_bits
pub(crate) fn get_length_in_bits(mode: QRMode, version: usize) -> Result<usize> {
    if version > 40 {
        return Err(Error::RunTime(format!("Unknown version: {version}")));
    }
    let macro_version = if (1..=9).contains(&version) {
        0
    } else if version <= 26 {
        1
    } else {
        2
    };
    let bits = match mode {
        QRMode::Number => [10, 12, 14],
        QRMode::AlphaNumk => [9, 11, 13],
        QRMode::EightBitByte => [8, 16, 16],
    };
    Ok(bits[macro_version])
}

// ruby: QRUtil.get_lost_points (Integer + Float in Ruby gives a Float)
pub(crate) fn get_lost_points(modules: &Modules) -> f64 {
    let ints = demerit_points_1_same_color(modules)
        + demerit_points_2_full_blocks(modules)
        + demerit_points_3_dangerous_patterns(modules);
    ints as f64 + demerit_points_4_dark_ratio(modules)
}

fn demerit_points_1_same_color(modules: &Modules) -> u64 {
    let mut demerit_points = 0;
    let module_count = modules.len();
    let max_index = module_count - 1;

    for row in 0..module_count {
        let modules_row = &modules[row];
        for col in 0..module_count {
            let mut same_count: u64 = 0;
            let dark = modules_row[col];

            if row > 0 {
                let row_above = &modules[row - 1];
                if col > 0 && dark == row_above[col - 1] {
                    same_count += 1;
                }
                if dark == row_above[col] {
                    same_count += 1;
                }
                if col < max_index && dark == row_above[col + 1] {
                    same_count += 1;
                }
            }

            if col > 0 && dark == modules_row[col - 1] {
                same_count += 1;
            }
            if col < max_index && dark == modules_row[col + 1] {
                same_count += 1;
            }

            if row < max_index {
                let row_below = &modules[row + 1];
                if col > 0 && dark == row_below[col - 1] {
                    same_count += 1;
                }
                if dark == row_below[col] {
                    same_count += 1;
                }
                if col < max_index && dark == row_below[col + 1] {
                    same_count += 1;
                }
            }

            if same_count > 5 {
                demerit_points += DEMERIT_POINTS_1 + same_count - 5;
            }
        }
    }
    demerit_points
}

fn demerit_points_2_full_blocks(modules: &Modules) -> u64 {
    let mut demerit_points = 0;
    let max_row = modules.len() - 1;
    for row in 0..max_row {
        let row_curr = &modules[row];
        let row_next = &modules[row + 1];
        for col in 0..max_row {
            let val = row_curr[col];
            if val == row_next[col] && val == row_curr[col + 1] && val == row_next[col + 1] {
                demerit_points += DEMERIT_POINTS_2;
            }
        }
    }
    demerit_points
}

// Ruby truthiness: only `true` is dark; nil and false are not.
fn t(m: Option<bool>) -> bool {
    m == Some(true)
}

fn demerit_points_3_dangerous_patterns(modules: &Modules) -> u64 {
    let mut demerit_points = 0;
    let module_count = modules.len();
    let max_start = (module_count + 1).saturating_sub(7);

    for row in modules {
        for col in 0..max_start {
            if t(row[col])
                && !t(row[col + 1])
                && t(row[col + 2])
                && t(row[col + 3])
                && t(row[col + 4])
                && !t(row[col + 5])
                && t(row[col + 6])
            {
                demerit_points += DEMERIT_POINTS_3;
            }
        }
    }

    for col in 0..module_count {
        for row in 0..max_start {
            if t(modules[row][col])
                && !t(modules[row + 1][col])
                && t(modules[row + 2][col])
                && t(modules[row + 3][col])
                && t(modules[row + 4][col])
                && !t(modules[row + 5][col])
                && t(modules[row + 6][col])
            {
                demerit_points += DEMERIT_POINTS_3;
            }
        }
    }
    demerit_points
}

fn demerit_points_4_dark_ratio(modules: &Modules) -> f64 {
    let dark_count: usize = modules
        .iter()
        .map(|col| col.iter().filter(|m| **m == Some(true)).count())
        .sum();
    let ratio = dark_count as f64 / (modules.len() * modules.len()) as f64;
    let ratio_delta = (100.0 * ratio - 50.0).abs() / 5.0;
    ratio_delta * DEMERIT_POINTS_4
}
