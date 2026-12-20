// Ported from rqrcode_core 2.1.0, lib/rqrcode_core/qrcode/qr_math.rb
// Copyright (c) 2008 Duncan Robertson. MIT License, see LICENSE.

use super::qr_code::{Error, Result};

const fn exp_table() -> [u32; 256] {
    let mut t = [0u32; 256];
    let mut i = 0;
    while i < 8 {
        t[i] = 1 << i;
        i += 1;
    }
    while i < 256 {
        t[i] = t[i - 4] ^ t[i - 5] ^ t[i - 6] ^ t[i - 8];
        i += 1;
    }
    t
}

const fn log_table() -> [i32; 256] {
    let exp = exp_table();
    let mut t = [0i32; 256];
    let mut i = 0;
    while i < 255 {
        t[exp[i] as usize] = i as i32;
        i += 1;
    }
    t
}

const EXP_TABLE: [u32; 256] = exp_table();
const LOG_TABLE: [i32; 256] = log_table();

// ruby: QRMath.glog. `None` stands for Ruby's nil, which would fail on `n < 1`.
pub(crate) fn glog(n: Option<u32>) -> Result<i32> {
    match n {
        Some(n) if n >= 1 => Ok(LOG_TABLE[n as usize]),
        Some(n) => Err(Error::RunTime(format!("glog({n})"))),
        None => Err(Error::RunTime("glog()".into())),
    }
}

// ruby: QRMath.gexp
pub(crate) fn gexp(mut n: i32) -> u32 {
    while n < 0 {
        n += 255;
    }
    while n >= 256 {
        n -= 255;
    }
    EXP_TABLE[n as usize]
}
