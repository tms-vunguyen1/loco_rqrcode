// Ported from rqrcode_core 2.1.0, lib/rqrcode_core/qrcode/qr_code.rb
// Copyright (c) 2008 Duncan Robertson. MIT License, see LICENSE.

use std::fmt;

use super::qr_bit_buffer::QRBitBuffer;
use super::qr_multi::QRMulti;
use super::qr_polynomial::QRPolynomial;
use super::qr_rs_block::QRRSBlock;
use super::qr_segment::{QRSegment, Writer};
use super::qr_util;

/// Errors raised by the gem. Messages are identical to the Ruby ones.
#[derive(Debug, Clone, PartialEq, Eq)]
#[non_exhaustive]
pub enum Error {
    /// `RQRCodeCore::QRCodeArgumentError`
    Argument(String),
    /// `RQRCodeCore::QRCodeRunTimeError`
    RunTime(String),
    /// What `as_png` raises in Ruby through ChunkyPNG (`ArgumentError` for an
    /// unknown colour, `ZeroDivisionError` for `resize_exactly_to: 0`), and
    /// I/O errors when writing `file`.
    Png(String),
}

impl fmt::Display for Error {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Error::Argument(m) | Error::RunTime(m) | Error::Png(m) => f.write_str(m),
        }
    }
}

impl std::error::Error for Error {}

pub type Result<T> = std::result::Result<T, Error>;

// ruby: QRMODE (the discriminant is the 4-bit mode indicator)
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub(crate) enum QRMode {
    Number = 1,
    AlphaNumk = 2,
    EightBitByte = 4,
}

/// Error correction level, Ruby's `:l`, `:m`, `:q`, `:h`.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Level {
    L,
    M,
    Q,
    H,
}

impl Level {
    // ruby: QRERRORCORRECTLEVEL
    fn value(self) -> u8 {
        match self {
            Level::L => 1,
            Level::M => 0,
            Level::Q => 3,
            Level::H => 2,
        }
    }

    fn index(self) -> usize {
        match self {
            Level::L => 0,
            Level::M => 1,
            Level::Q => 2,
            Level::H => 3,
        }
    }
}

/// Encoding mode, Ruby's `:number`, `:alphanumeric`, `:byte_8bit`.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Mode {
    Number,
    Alphanumeric,
    Byte8bit,
}

impl From<Mode> for QRMode {
    fn from(m: Mode) -> Self {
        match m {
            Mode::Number => QRMode::Number,
            Mode::Alphanumeric => QRMode::AlphaNumk,
            Mode::Byte8bit => QRMode::EightBitByte,
        }
    }
}

impl From<QRMode> for Mode {
    fn from(m: QRMode) -> Self {
        match m {
            QRMode::Number => Mode::Number,
            QRMode::AlphaNumk => Mode::Alphanumeric,
            QRMode::EightBitByte => Mode::Byte8bit,
        }
    }
}

/// One entry of a multi-segment input, Ruby's `{ data: "foo", mode: :byte_8bit }`.
#[derive(Clone, Copy, Debug)]
pub struct Segment<'a> {
    pub data: &'a str,
    pub mode: Mode,
}

/// What `QRCode::new` accepts: a string or bytes, or segments
/// (`&[Segment]`, `[Segment; N]`, `Vec<Segment>`). Built via `From`.
pub struct Data(DataInner);

enum DataInner {
    Bytes(Vec<u8>),
    Segments(Vec<(Vec<u8>, Mode)>),
}

impl From<&str> for Data {
    fn from(s: &str) -> Self {
        Data(DataInner::Bytes(s.as_bytes().to_vec()))
    }
}
impl From<&String> for Data {
    fn from(s: &String) -> Self {
        Data(DataInner::Bytes(s.as_bytes().to_vec()))
    }
}
impl From<String> for Data {
    fn from(s: String) -> Self {
        Data(DataInner::Bytes(s.into_bytes()))
    }
}
impl From<&[u8]> for Data {
    fn from(b: &[u8]) -> Self {
        Data(DataInner::Bytes(b.to_vec()))
    }
}
impl<const N: usize> From<&[u8; N]> for Data {
    fn from(b: &[u8; N]) -> Self {
        Data(DataInner::Bytes(b.to_vec()))
    }
}
impl From<Vec<u8>> for Data {
    fn from(b: Vec<u8>) -> Self {
        Data(DataInner::Bytes(b))
    }
}
impl From<&[Segment<'_>]> for Data {
    fn from(s: &[Segment<'_>]) -> Self {
        Data(DataInner::Segments(
            s.iter()
                .map(|s| (s.data.as_bytes().to_vec(), s.mode))
                .collect(),
        ))
    }
}
impl<const N: usize> From<[Segment<'_>; N]> for Data {
    fn from(s: [Segment<'_>; N]) -> Self {
        Data::from(&s[..])
    }
}
impl From<Vec<Segment<'_>>> for Data {
    fn from(s: Vec<Segment<'_>>) -> Self {
        Data::from(&s[..])
    }
}
/// Options for `QRCode::new`: `size`, `max_size`, `level`, `mode`.
/// Unset options fall back to the Ruby defaults.
#[derive(Default, Clone, Debug)]
pub struct QRCodeOptions {
    size: Option<usize>,
    max_size: Option<usize>,
    level: Option<Level>,
    mode: Option<Mode>,
}

impl QRCodeOptions {
    pub fn size(mut self, v: usize) -> Self {
        self.size = Some(v);
        self
    }
    pub fn max_size(mut self, v: usize) -> Self {
        self.max_size = Some(v);
        self
    }
    pub fn level(mut self, v: Level) -> Self {
        self.level = Some(v);
        self
    }
    pub fn mode(mut self, v: Mode) -> Self {
        self.mode = Some(v);
        self
    }
}

// ruby: QRPOSITIONPATTERNLENGTH, QRFORMATINFOLENGTH
const QRPOSITIONPATTERNLENGTH: usize = (7 + 1) * 2 + 1;
const QRFORMATINFOLENGTH: usize = 15;

// ruby: QRMAXBITS, rows in the order L, M, Q, H
const QRMAXBITS: [[usize; 40]; 4] = [
    // l
    [
        152, 272, 440, 640, 864, 1088, 1248, 1552, 1856, 2192, 2592, 2960, 3424, 3688, 4184, 4712,
        5176, 5768, 6360, 6888, 7456, 8048, 8752, 9392, 10208, 10960, 11744, 12248, 13048, 13880,
        14744, 15640, 16568, 17528, 18448, 19472, 20528, 21616, 22496, 23648,
    ],
    // m
    [
        128, 224, 352, 512, 688, 864, 992, 1232, 1456, 1728, 2032, 2320, 2672, 2920, 3320, 3624,
        4056, 4504, 5016, 5352, 5712, 6256, 6880, 7312, 8000, 8496, 9024, 9544, 10136, 10984,
        11640, 12328, 13048, 13800, 14496, 15312, 15936, 16816, 17728, 18672,
    ],
    // q
    [
        104, 176, 272, 384, 496, 608, 704, 880, 1056, 1232, 1440, 1648, 1952, 2088, 2360, 2600,
        2936, 3176, 3560, 3880, 4096, 4544, 4912, 5312, 5744, 6032, 6464, 6968, 7288, 7880, 8264,
        8920, 9368, 9848, 10288, 10832, 11408, 12016, 12656, 13328,
    ],
    // h
    [
        72, 128, 208, 288, 368, 480, 528, 688, 800, 976, 1120, 1264, 1440, 1576, 1784, 2024, 2264,
        2504, 2728, 3080, 3248, 3536, 3712, 4112, 4304, 4768, 5024, 5288, 5608, 5960, 6344, 6760,
        7208, 7688, 7888, 8432, 8768, 9136, 9776, 10208,
    ],
];

enum SegData {
    Single(QRSegment),
    Multi(Vec<QRSegment>),
}

enum DataList {
    Single(Writer),
    Multi(QRMulti),
}

impl DataList {
    fn write(&self, buffer: &mut QRBitBuffer) -> Result<()> {
        match self {
            DataList::Single(w) => w.write(buffer),
            DataList::Multi(m) => m.write(buffer),
        }
    }
}

type Grid = Vec<Vec<Option<bool>>>;

/// Port of `RQRCodeCore::QRCode`.
pub struct QRCode {
    modules: Vec<Vec<bool>>,
    module_count: usize,
    version: usize,
    level: Level,
    multi_segment: bool,
    mode: Mode,
}

// Mutable state used while building, mirrors the Ruby instance variables.
struct Builder {
    modules: Grid,
    module_count: usize,
    version: usize,
    error_correct_level: u8,
    data_list: DataList,
    data_cache: Option<Vec<Option<u32>>>,
    common_patterns: Grid,
}

impl QRCode {
    /// Ruby: `RQRCodeCore::QRCode.new(data, size:, max_size:, level:, mode:)`.
    pub fn new(
        data: impl Into<Data>,
        options: impl FnOnce(QRCodeOptions) -> QRCodeOptions,
    ) -> Result<Self> {
        let options = options(QRCodeOptions::default());
        let level = options.level.unwrap_or(Level::H);
        let max_size = options.max_size.unwrap_or_else(qr_util::max_size);

        let data = match data.into() {
            Data(DataInner::Bytes(b)) => {
                SegData::Single(QRSegment::new(&b, options.mode.map(Into::into)))
            }
            Data(DataInner::Segments(segs)) => SegData::Multi(
                segs.iter()
                    .map(|(d, m)| QRSegment::new(d, Some((*m).into())))
                    .collect(),
            ),
        };

        let size = match options.size {
            Some(s) => s,
            None => minimum_version(&data, level, max_size, 1)?,
        };

        if size > max_size {
            return Err(Error::Argument(format!(
                "Given size greater than maximum possible size of {}",
                qr_util::max_size()
            )));
        }
        let multi_segment = matches!(data, SegData::Multi(_));
        let data_list = match &data {
            SegData::Multi(segs) => DataList::Multi(QRMulti::new(segs.clone())),
            SegData::Single(seg) => DataList::Single(seg.writer()?),
        };
        // Not in Ruby: a size outside 1..=40 that got this far makes Ruby crash
        // with NoMethodError inside `make`. Checked here, after the writer, so
        // errors Ruby does raise first (e.g. "Not a numeric string") still win.
        if size == 0 || size > qr_util::max_size() {
            return Err(Error::Argument(format!(
                "Given size must be between 1 and {}",
                qr_util::max_size()
            )));
        }
        let module_count = size * 4 + QRPOSITIONPATTERNLENGTH;
        // ruby: QRCode#mode
        let mode = match &data_list {
            DataList::Single(Writer::Number(_)) => Mode::Number,
            DataList::Single(Writer::AlphaNumk(_)) => Mode::Alphanumeric,
            _ => Mode::Byte8bit,
        };

        let mut b = Builder {
            modules: vec![vec![None; module_count]; module_count],
            module_count,
            version: size,
            error_correct_level: level.value(),
            data_list,
            data_cache: None,
            common_patterns: Vec::new(),
        };
        b.make()?;

        Ok(Self {
            modules: b
                .modules
                .into_iter()
                .map(|row| row.into_iter().map(|m| m == Some(true)).collect())
                .collect(),
            module_count,
            version: size,
            level,
            multi_segment,
            mode,
        })
    }

    /// Ruby: `checked?(row, col)`.
    pub fn checked(&self, row: usize, col: usize) -> Result<bool> {
        if row >= self.module_count || col >= self.module_count {
            return Err(Error::RunTime(format!(
                "Invalid row/column pair: {row}, {col}"
            )));
        }
        Ok(self.modules[row][col])
    }

    pub fn modules(&self) -> &[Vec<bool>] {
        &self.modules
    }

    pub fn module_count(&self) -> usize {
        self.module_count
    }

    pub fn version(&self) -> usize {
        self.version
    }

    pub fn error_correction_level(&self) -> Level {
        self.level
    }

    /// Ruby: `multi_segment?`.
    pub fn multi_segment(&self) -> bool {
        self.multi_segment
    }

    pub fn mode(&self) -> Mode {
        self.mode
    }

    /// Ruby: `to_s(dark: "x", light: " ", quiet_zone_size: 0)`.
    pub fn to_s(&self, options: impl FnOnce(ToSOptions) -> ToSOptions) -> String {
        let options = options(ToSOptions::default());
        let dark = options.dark.as_deref().unwrap_or("x");
        let light = options.light.as_deref().unwrap_or(" ");
        let quiet_zone_size = options.quiet_zone_size.unwrap_or(0);

        let mut rows: Vec<String> = self
            .modules
            .iter()
            .map(|row| {
                let mut cols = light.repeat(quiet_zone_size);
                for col in row {
                    cols.push_str(if *col { dark } else { light });
                }
                cols
            })
            .collect();

        // ruby: light * (rows.first.length / light.size), lengths in characters.
        // Not in Ruby: an empty `light` raises ZeroDivisionError there; here
        // the quiet rows are empty instead.
        for _ in 0..quiet_zone_size {
            let first_len = rows[0].chars().count();
            let count = first_len.checked_div(light.chars().count()).unwrap_or(0);
            rows.insert(0, light.repeat(count));
            let first_len = rows[0].chars().count();
            let count = first_len.checked_div(light.chars().count()).unwrap_or(0);
            rows.push(light.repeat(count));
        }
        rows.join("\n")
    }
}

/// Options for `to_s`: `dark`, `light`, `quiet_zone_size`.
#[derive(Default, Clone, Debug)]
pub struct ToSOptions {
    dark: Option<String>,
    light: Option<String>,
    quiet_zone_size: Option<usize>,
}

impl ToSOptions {
    pub fn dark(mut self, v: impl Into<String>) -> Self {
        self.dark = Some(v.into());
        self
    }
    pub fn light(mut self, v: impl Into<String>) -> Self {
        self.light = Some(v.into());
        self
    }
    pub fn quiet_zone_size(mut self, v: usize) -> Self {
        self.quiet_zone_size = Some(v);
        self
    }
}

// ruby: QRCode#minimum_version
fn minimum_version(data: &SegData, level: Level, limit: usize, version: usize) -> Result<usize> {
    let mut version = version;
    loop {
        if version > limit {
            return Err(Error::RunTime(format!(
                "Data length exceed maximum capacity of version {limit}"
            )));
        }
        let size_bits = match data {
            SegData::Multi(segs) => {
                let mut sum = 0;
                for seg in segs {
                    sum += seg.size(version)?;
                }
                sum
            }
            SegData::Single(seg) => seg.size(version)?,
        };
        // Ruby compares against nil past version 40, but get_length_in_bits
        // has already raised "Unknown version" by then.
        let max_size_bits = QRMAXBITS[level.index()][version - 1];
        if size_bits < max_size_bits {
            return Ok(version);
        }
        version += 1;
    }
}

impl Builder {
    fn make(&mut self) -> Result<()> {
        self.prepare_common_patterns();
        let mask = self.get_best_mask_pattern()?;
        self.make_impl(false, mask)
    }

    fn prepare_common_patterns(&mut self) {
        self.modules = vec![vec![None; self.module_count]; self.module_count];
        self.place_position_probe_pattern(0, 0);
        self.place_position_probe_pattern(self.module_count - 7, 0);
        self.place_position_probe_pattern(0, self.module_count - 7);
        self.place_position_adjust_pattern();
        self.place_timing_pattern();
        self.common_patterns = self.modules.clone();
    }

    fn make_impl(&mut self, test: bool, mask_pattern: u32) -> Result<()> {
        self.modules = self.common_patterns.clone();
        self.place_format_info(test, mask_pattern);
        if self.version >= 7 {
            self.place_version_info(test);
        }
        if self.data_cache.is_none() {
            self.data_cache = Some(create_data(
                self.version,
                self.error_correct_level,
                &self.data_list,
            )?);
        }
        let data = self.data_cache.take().unwrap_or_default();
        self.map_data(&data, mask_pattern);
        self.data_cache = Some(data);
        Ok(())
    }

    fn place_position_probe_pattern(&mut self, row: usize, col: usize) {
        let n = self.module_count as isize;
        for r in -1isize..=7 {
            let rr = row as isize + r;
            if !(0..n).contains(&rr) {
                continue;
            }
            for c in -1isize..=7 {
                let cc = col as isize + c;
                if !(0..n).contains(&cc) {
                    continue;
                }
                let is_vert_line = (0..=6).contains(&r) && (c == 0 || c == 6);
                let is_horiz_line = (0..=6).contains(&c) && (r == 0 || r == 6);
                let is_square = (2..=4).contains(&r) && (2..=4).contains(&c);
                self.modules[rr as usize][cc as usize] =
                    Some(is_vert_line || is_horiz_line || is_square);
            }
        }
    }

    fn get_best_mask_pattern(&mut self) -> Result<u32> {
        let mut min_lost_point = 0.0;
        let mut pattern = 0;
        for i in 0..8 {
            self.make_impl(true, i)?;
            let lost_point = qr_util::get_lost_points(&self.modules);
            if i == 0 || min_lost_point > lost_point {
                min_lost_point = lost_point;
                pattern = i;
            }
        }
        Ok(pattern)
    }

    fn place_timing_pattern(&mut self) {
        for i in 8..self.module_count - 8 {
            let v = Some(i % 2 == 0);
            self.modules[i][6] = v;
            self.modules[6][i] = v;
        }
    }

    fn place_position_adjust_pattern(&mut self) {
        let positions = qr_util::get_pattern_positions(self.version);
        for &row in positions {
            for &col in positions {
                if self.modules[row][col].is_some() {
                    continue;
                }
                for r in -2isize..=2 {
                    for c in -2isize..=2 {
                        let is_part = r.abs() == 2 || c.abs() == 2 || (r == 0 && c == 0);
                        let rr = (row as isize + r) as usize;
                        let cc = (col as isize + c) as usize;
                        self.modules[rr][cc] = Some(is_part);
                    }
                }
            }
        }
    }

    fn place_version_info(&mut self, test: bool) {
        let bits = qr_util::get_bch_version(self.version as u32);
        for i in 0..18 {
            let m = Some(!test && ((bits >> i) & 1) == 1);
            let a = i / 3;
            let b = i % 3 + self.module_count - 8 - 3;
            self.modules[a][b] = m;
            self.modules[b][a] = m;
        }
    }

    fn place_format_info(&mut self, test: bool, mask_pattern: u32) {
        let data = u32::from(self.error_correct_level) << 3 | mask_pattern;
        let bits = qr_util::get_bch_format_info(data);
        let n = self.module_count;

        for i in 0..QRFORMATINFOLENGTH {
            let m = Some(!test && ((bits >> i) & 1) == 1);

            let row = if i < 6 {
                i
            } else if i < 8 {
                i + 1
            } else {
                n - 15 + i
            };
            self.modules[row][8] = m;

            let col = if i < 8 {
                n - i - 1
            } else if i < 9 {
                15 - i - 1 + 1
            } else {
                15 - i - 1
            };
            self.modules[8][col] = m;
        }

        self.modules[n - 8][8] = Some(!test);
    }

    fn map_data(&mut self, data: &[Option<u32>], mask_pattern: u32) {
        let n = self.module_count as isize;
        let mut inc: isize = -1;
        let mut row: isize = n - 1;
        let mut bit_index: i32 = 7;
        let mut byte_index = 0;

        // ruby: (@module_count - 1).step(1, -2) do |col|
        for start in (1..n).rev().step_by(2) {
            let mut col = start;
            if col <= 6 {
                col -= 1;
            }
            loop {
                for c in 0..2 {
                    let (r, cc) = (row as usize, (col - c) as usize);
                    if self.modules[r][cc].is_none() {
                        let mut dark = false;
                        if let Some(Some(byte)) = data.get(byte_index) {
                            dark = (byte >> bit_index) & 1 == 1;
                        }
                        if qr_util::get_mask(mask_pattern, r, cc) {
                            dark = !dark;
                        }
                        self.modules[r][cc] = Some(dark);
                        bit_index -= 1;
                        if bit_index == -1 {
                            byte_index += 1;
                            bit_index = 7;
                        }
                    }
                }
                row += inc;
                if row < 0 || n <= row {
                    row -= inc;
                    inc = -inc;
                    break;
                }
            }
        }
    }
}

// ruby: QRCode.count_max_data_bits
fn count_max_data_bits(rs_blocks: &[QRRSBlock]) -> usize {
    rs_blocks.iter().map(|b| b.data_count).sum::<usize>() * 8
}

// ruby: QRCode.create_data
fn create_data(
    version: usize,
    error_correct_level: u8,
    data_list: &DataList,
) -> Result<Vec<Option<u32>>> {
    let rs_blocks = QRRSBlock::get_rs_blocks(version, error_correct_level)?;
    let max_data_bits = count_max_data_bits(&rs_blocks);
    let mut buffer = QRBitBuffer::new(version);

    data_list.write(&mut buffer)?;
    buffer.end_of_message(max_data_bits);

    if buffer.get_length_in_bits() > max_data_bits {
        return Err(Error::RunTime(format!(
            "code length overflow. ({}>{}). (Try a larger size!)",
            buffer.get_length_in_bits(),
            max_data_bits
        )));
    }

    buffer.pad_until(max_data_bits);
    create_bytes(&buffer, &rs_blocks)
}

// ruby: QRCode.create_bytes
fn create_bytes(buffer: &QRBitBuffer, rs_blocks: &[QRRSBlock]) -> Result<Vec<Option<u32>>> {
    let mut offset = 0;
    let mut max_dc_count = 0;
    let mut max_ec_count = 0;
    let mut dcdata: Vec<Vec<Option<u32>>> = Vec::with_capacity(rs_blocks.len());
    let mut ecdata: Vec<Vec<Option<u32>>> = Vec::with_capacity(rs_blocks.len());

    for rs_block in rs_blocks {
        let dc_count = rs_block.data_count;
        let ec_count = rs_block.total_count - dc_count;
        max_dc_count = max_dc_count.max(dc_count);
        max_ec_count = max_ec_count.max(ec_count);

        let dcdata_block: Vec<Option<u32>> = (0..dc_count)
            .map(|i| Some(0xff & buffer.buffer[i + offset]))
            .collect();
        offset += dc_count;

        let rs_poly = qr_util::get_error_correct_polynomial(ec_count)?;
        let raw_poly = QRPolynomial::new(&dcdata_block, rs_poly.get_length() - 1)?;
        let mod_poly = raw_poly.r#mod(&rs_poly)?;

        let ec_len = rs_poly.get_length() - 1;
        let ecdata_block: Vec<Option<u32>> = (0..ec_len)
            .map(|i| {
                let mod_index = i as isize + mod_poly.get_length() as isize - ec_len as isize;
                if mod_index >= 0 {
                    mod_poly.get(mod_index as usize)
                } else {
                    Some(0)
                }
            })
            .collect();

        dcdata.push(dcdata_block);
        ecdata.push(ecdata_block);
    }

    let total_code_count: usize = rs_blocks.iter().map(|b| b.total_count).sum();
    let mut data = Vec::with_capacity(total_code_count);

    for i in 0..max_dc_count {
        for block in &dcdata {
            if i < block.len() {
                data.push(block[i]);
            }
        }
    }
    for i in 0..max_ec_count {
        for block in &ecdata {
            if i < block.len() {
                data.push(block[i]);
            }
        }
    }
    Ok(data)
}
