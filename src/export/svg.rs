// Ported from rqrcode 3.2.0, lib/rqrcode/export/svg.rb
// Copyright (c) 2008 Duncan Robertson. MIT License, see LICENSE.

use std::fmt::Write;

use crate::QRCode;

/// A colour for `as_svg`. A string is a hex colour and gets a `#` prefix;
/// a symbol (`sym("blue")`, Ruby's `:blue`) is a named colour used as is.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Color {
    Hex(String),
    Named(String),
}

/// Ruby symbol for a named colour: `sym("blue")` is `:blue`.
pub fn sym(name: impl Into<String>) -> Color {
    Color::Named(name.into())
}

impl From<&str> for Color {
    fn from(s: &str) -> Self {
        Color::Hex(s.into())
    }
}

impl From<String> for Color {
    fn from(s: String) -> Self {
        Color::Hex(s)
    }
}

impl Color {
    // ruby: color = "##{color}" unless color.is_a?(Symbol)
    fn prefixed(&self) -> String {
        match self {
            Color::Hex(s) => format!("#{s}"),
            Color::Named(s) => s.clone(),
        }
    }
}

/// Options for `as_svg`. Unset options fall back to the Ruby defaults.
#[derive(Default, Clone, Debug)]
pub struct SvgOptions {
    offset: Option<i64>,
    offset_x: Option<i64>,
    offset_y: Option<i64>,
    fill: Option<Color>,
    color: Option<Color>,
    module_size: Option<i64>,
    shape_rendering: Option<String>,
    standalone: Option<bool>,
    use_path: Option<bool>,
    viewbox: Option<bool>,
    svg_attributes: Vec<(String, String)>,
}

impl SvgOptions {
    pub fn offset(mut self, v: i64) -> Self {
        self.offset = Some(v);
        self
    }
    pub fn offset_x(mut self, v: i64) -> Self {
        self.offset_x = Some(v);
        self
    }
    pub fn offset_y(mut self, v: i64) -> Self {
        self.offset_y = Some(v);
        self
    }
    pub fn fill(mut self, v: impl Into<Color>) -> Self {
        self.fill = Some(v.into());
        self
    }
    pub fn color(mut self, v: impl Into<Color>) -> Self {
        self.color = Some(v.into());
        self
    }
    pub fn module_size(mut self, v: i64) -> Self {
        self.module_size = Some(v);
        self
    }
    pub fn shape_rendering(mut self, v: impl Into<String>) -> Self {
        self.shape_rendering = Some(v.into());
        self
    }
    pub fn standalone(mut self, v: bool) -> Self {
        self.standalone = Some(v);
        self
    }
    pub fn use_path(mut self, v: bool) -> Self {
        self.use_path = Some(v);
        self
    }
    pub fn viewbox(mut self, v: bool) -> Self {
        self.viewbox = Some(v);
        self
    }
    /// Ruby: `svg_attributes: { id: "qr" }`, here `[("id", "qr")]`, in order.
    pub fn svg_attributes<K: ToString, V: ToString>(
        mut self,
        v: impl IntoIterator<Item = (K, V)>,
    ) -> Self {
        self.svg_attributes = v
            .into_iter()
            .map(|(k, v)| (k.to_string(), v.to_string()))
            .collect();
        self
    }
}

const DEFAULT_SVG_ATTRIBUTES: [&str; 4] = [
    r#"version="1.1""#,
    r#"xmlns="http://www.w3.org/2000/svg""#,
    r#"xmlns:xlink="http://www.w3.org/1999/xlink""#,
    r#"xmlns:ev="http://www.w3.org/2001/xml-events""#,
];

impl QRCode {
    /// Ruby: `as_svg(offset:, offset_x:, offset_y:, fill:, color:, module_size:,
    /// shape_rendering:, standalone:, use_path:, viewbox:, svg_attributes:)`.
    pub fn as_svg(&self, options: impl FnOnce(SvgOptions) -> SvgOptions) -> String {
        let options = options(SvgOptions::default());
        let offset = options.offset.unwrap_or(0);
        let offset_x = options.offset_x.unwrap_or(offset);
        let offset_y = options.offset_y.unwrap_or(offset);
        let color = options.color.clone().unwrap_or_else(|| "000".into());
        let shape_rendering = options.shape_rendering.as_deref().unwrap_or("crispEdges");
        let module_size = options.module_size.unwrap_or(11);
        let standalone = options.standalone.unwrap_or(true);
        let viewbox = options.viewbox.unwrap_or(false);
        let use_path = options.use_path.unwrap_or(false);

        let module_count = self.qrcode().module_count() as i64;
        let width = module_count * module_size + 2 * offset_x;
        let height = module_count * module_size + 2 * offset_y;
        let dimension = width.max(height);
        let dimensions_attr = if viewbox {
            format!(r#"viewBox="0 0 {width} {height}""#)
        } else {
            format!(r#"width="{width}" height="{height}""#)
        };

        let mut attrs: Vec<String> = DEFAULT_SVG_ATTRIBUTES
            .iter()
            .map(|s| s.to_string())
            .collect();
        attrs.push(dimensions_attr);
        attrs.push(format!(r#"shape-rendering="{shape_rendering}""#));
        attrs.extend(
            options
                .svg_attributes
                .iter()
                .map(|(k, v)| format!(r#"{k}="{v}""#)),
        );

        let xml_tag = r#"<?xml version="1.0" standalone="yes"?>"#.to_string();
        let open_tag = format!("<svg {}>", attrs.join(" "));
        let close_tag = "</svg>".to_string();

        let color = color.prefixed();
        let modules = self.qrcode().modules();
        let mut result = if use_path {
            build_path(modules, module_size, offset_x, offset_y, &color)
        } else {
            build_rect(modules, module_size, offset_x, offset_y, &color)
        };

        if let Some(fill) = &options.fill {
            result.insert(
                0,
                format!(
                    r#"<rect width="{dimension}" height="{dimension}" x="0" y="0" fill="{}"/>"#,
                    fill.prefixed()
                ),
            );
        }

        if standalone {
            result.insert(0, open_tag);
            result.insert(0, xml_tag);
            result.push(close_tag);
        }

        result.concat()
    }
}

// ruby: Export::SVG::Rect#build
fn build_rect(
    modules: &[Vec<bool>],
    module_size: i64,
    offset_x: i64,
    offset_y: i64,
    color: &str,
) -> Vec<String> {
    let mut result = Vec::new();
    for (c, row) in modules.iter().enumerate() {
        for (r, &dark) in row.iter().enumerate() {
            if !dark {
                continue;
            }
            let x = r as i64 * module_size + offset_x;
            let y = c as i64 * module_size + offset_y;
            result.push(format!(
                r#"<rect width="{module_size}" height="{module_size}" x="{x}" y="{y}" fill="{color}"/>"#
            ));
        }
    }
    result
}

// ruby: Export::SVG::Path direction constants
const DIR_UP: usize = 0;
const DIR_DOWN: usize = 1;
const DIR_LEFT: usize = 2;
const DIR_RIGHT: usize = 3;
const DIR_DELTAS: [(isize, isize); 4] = [(0, -1), (0, 1), (-1, 0), (1, 0)];
const DIR_PATH_COMMANDS: [&str; 4] = ["v-", "v", "h-", "h"];

type Edge = (usize, usize, usize);

// ruby: Export::SVG::Path#build
fn build_path(
    modules: &[Vec<bool>],
    module_size: i64,
    offset_x: i64,
    offset_y: i64,
    color: &str,
) -> Vec<String> {
    let module_count = modules.len();
    let matrix_size = module_count + 1;
    let mut edge_matrix: Vec<Vec<Vec<Edge>>> = vec![vec![Vec::new(); matrix_size]; matrix_size];
    let mut edge_count = 0usize;

    for row_index in 0..=module_count {
        for col_index in 0..module_count {
            let above = row_index > 0 && modules[row_index - 1][col_index];
            let below = row_index < module_count && modules[row_index][col_index];
            if above && !below {
                let (x, y) = (col_index + 1, row_index);
                edge_matrix[y][x].push((x, y, DIR_LEFT));
                edge_count += 1;
            } else if !above && below {
                let (x, y) = (col_index, row_index);
                edge_matrix[y][x].push((x, y, DIR_RIGHT));
                edge_count += 1;
            }
        }
    }

    for row_index in 0..module_count {
        for col_index in 0..=module_count {
            let left = col_index > 0 && modules[row_index][col_index - 1];
            let right = col_index < module_count && modules[row_index][col_index];
            if left && !right {
                let (x, y) = (col_index, row_index);
                edge_matrix[y][x].push((x, y, DIR_DOWN));
                edge_count += 1;
            } else if !left && right {
                let (x, y) = (col_index, row_index + 1);
                edge_matrix[y][x].push((x, y, DIR_UP));
                edge_count += 1;
            }
        }
    }

    let mut path = String::new();
    let (mut search_y, mut search_x) = (0, 0);

    while edge_count > 0 {
        let mut start_edge = None;
        let (mut found_y, mut found_x) = (search_y, search_x);
        'scan: for y in search_y..matrix_size {
            let start_col = if y == search_y { search_x } else { 0 };
            for x in start_col..matrix_size {
                if let Some(&edge) = edge_matrix[y][x].first() {
                    start_edge = Some(edge);
                    (found_y, found_x) = (y, x);
                    break 'scan;
                }
            }
        }
        (search_y, search_x) = (found_y, found_x);

        // Unreachable while edge_count > 0; Ruby would raise on nil here.
        let Some(start_edge) = start_edge else { break };
        let _ = write!(path, "M{} {}", start_edge.0, start_edge.1);

        let mut current_edge = Some(start_edge);
        let mut current_dir: Option<usize> = None;
        let mut current_count = 0;

        while let Some(edge @ (ex, ey, edir)) = current_edge {
            // ruby: cell.delete(current_edge) removes every equal element
            let cell = &mut edge_matrix[ey][ex];
            let before = cell.len();
            cell.retain(|e| *e != edge);
            edge_count -= before - cell.len();

            if Some(edir) == current_dir {
                current_count += 1;
            } else {
                if let Some(dir) = current_dir {
                    let _ = write!(path, "{}{}", DIR_PATH_COMMANDS[dir], current_count);
                }
                current_dir = Some(edir);
                current_count = 1;
            }

            let (dx, dy) = DIR_DELTAS[edir];
            let next_x = ex.checked_add_signed(dx);
            let next_y = ey.checked_add_signed(dy);
            current_edge = match (next_x, next_y) {
                (Some(nx), Some(ny)) => edge_matrix
                    .get(ny)
                    .and_then(|r| r.get(nx))
                    .and_then(|c| c.first().copied()),
                _ => None,
            };
        }

        path.push('z');
    }

    vec![format!(
        r#"<path d="{path}" fill="{color}" transform="translate({offset_x},{offset_y}) scale({module_size})"/>"#
    )]
}
