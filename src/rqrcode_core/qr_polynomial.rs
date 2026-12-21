// Derived from rqrcode_core, Copyright (c) 2008 Duncan Robertson.
// MIT License, see LICENSE.

use super::qr_code::{Error, Result};
use super::qr_math::{gexp, glog};

// Coefficients are `Option`: an unset coefficient behaves differently from 0
// (it is never stripped as a leading zero).
#[derive(Clone)]
pub(crate) struct QRPolynomial {
    num: Vec<Option<u32>>,
}

impl QRPolynomial {
    pub(crate) fn new(num: &[Option<u32>], shift: usize) -> Result<Self> {
        if num.is_empty() {
            return Err(Error::RunTime(format!("{}/{}", num.len(), shift)));
        }
        let mut offset = 0;
        while offset < num.len() && num[offset] == Some(0) {
            offset += 1;
        }
        let mut v = num[offset..].to_vec();
        v.resize(v.len() + shift, None);
        Ok(Self { num: v })
    }

    pub(crate) fn get(&self, index: usize) -> Option<u32> {
        self.num.get(index).copied().flatten()
    }

    pub(crate) fn get_length(&self) -> usize {
        self.num.len()
    }

    pub(crate) fn multiply(&self, e: &QRPolynomial) -> Result<Self> {
        let mut num = vec![None; self.get_length() + e.get_length() - 1];
        for i in 0..self.get_length() {
            for j in 0..e.get_length() {
                let tmp = num[i + j].unwrap_or(0);
                num[i + j] = Some(tmp ^ gexp(glog(self.get(i))? + glog(e.get(j))?));
            }
        }
        QRPolynomial::new(&num, 0)
    }

    pub(crate) fn r#mod(&self, e: &QRPolynomial) -> Result<Self> {
        let mut current = self.clone();
        loop {
            if current.get_length() < e.get_length() {
                return Ok(current);
            }
            let ratio = glog(current.get(0))? - glog(e.get(0))?;
            let mut num = current.num.clone();
            for i in 0..e.get_length() {
                let tmp = num[i].unwrap_or(0);
                num[i] = Some(tmp ^ gexp(glog(e.get(i))? + ratio));
            }
            current = QRPolynomial::new(&num, 0)?;
        }
    }
}
