//! Read text and fill colours painted in XLSX workbooks and turn text colours into `<font color>` tags.

use std::collections::HashMap;
use std::io::{Cursor, Read};
use std::sync::OnceLock;

use quick_xml::events::Event;
use quick_xml::Reader;
use regex::Regex;
use thiserror::Error;
use zip::ZipArchive;

pub const COMBAT: &str = "combat";
pub const SIGNS: &str = "signs";
pub const ALCHEMY: &str = "alchemy";
pub const GENERAL: &str = "general";
pub const MUTATION: &str = "mutation";

pub const CATEGORY_COLORS: &[(&str, &str)] = &[
    (COMBAT, "#c8463a"),
    (SIGNS, "#4a90d9"),
    (ALCHEMY, "#6fb043"),
    (GENERAL, "#d9a82e"),
    (MUTATION, "#a8a196"),
];

const CATEGORY_HUES: &[(&str, f64)] = &[
    (COMBAT, 0.0),
    (GENERAL, 45.0),
    (ALCHEMY, 120.0),
    (SIGNS, 220.0),
    (COMBAT, 360.0),
];

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum FillKind {
    None,
    Green,
    Other,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Cell {
    pub text: String,
    pub tagged: String,
    pub fill: FillKind,
}

#[derive(Debug, Error)]
pub enum RichColorError {
    #[error("{0}")]
    Invalid(String),
    #[error("ZIP error: {0}")]
    Zip(#[from] zip::result::ZipError),
    #[error("XML error: {0}")]
    Xml(#[from] quick_xml::Error),
    #[error("I/O error: {0}")]
    Io(#[from] std::io::Error),
}

pub(crate) fn rgb_to_hsv(r: f64, g: f64, b: f64) -> (f64, f64, f64) {
    let maxc = r.max(g).max(b);
    let minc = r.min(g).min(b);
    let v = maxc;
    if (maxc - minc).abs() < f64::EPSILON {
        return (0.0, 0.0, v);
    }
    let s = (maxc - minc) / maxc;
    let rc = (maxc - r) / (maxc - minc);
    let gc = (maxc - g) / (maxc - minc);
    let bc = (maxc - b) / (maxc - minc);
    let mut h = if (r - maxc).abs() < f64::EPSILON {
        bc - gc
    } else if (g - maxc).abs() < f64::EPSILON {
        2.0 + rc - bc
    } else {
        4.0 + gc - rc
    };
    h = (h / 6.0).rem_euclid(1.0);
    (h, s, v)
}

fn rgb_to_hls(r: f64, g: f64, b: f64) -> (f64, f64, f64) {
    let maxc = r.max(g).max(b);
    let minc = r.min(g).min(b);
    let sumc = maxc + minc;
    let rangec = maxc - minc;
    let l = sumc / 2.0;
    if rangec.abs() < f64::EPSILON {
        return (0.0, l, 0.0);
    }
    let s = if l <= 0.5 {
        rangec / sumc
    } else {
        rangec / (2.0 - sumc)
    };
    let rc = (maxc - r) / rangec;
    let gc = (maxc - g) / rangec;
    let bc = (maxc - b) / rangec;
    let mut h = if (r - maxc).abs() < f64::EPSILON {
        bc - gc
    } else if (g - maxc).abs() < f64::EPSILON {
        2.0 + rc - bc
    } else {
        4.0 + gc - rc
    };
    h = (h / 6.0).rem_euclid(1.0);
    (h, l, s)
}

fn hls_to_rgb(h: f64, l: f64, s: f64) -> (f64, f64, f64) {
    if s == 0.0 {
        return (l, l, l);
    }
    let m2 = if l <= 0.5 {
        l * (1.0 + s)
    } else {
        l + s - (l * s)
    };
    let m1 = 2.0 * l - m2;
    let v = |mut hue: f64| -> f64 {
        hue = hue.rem_euclid(1.0);
        if hue < 1.0 / 6.0 {
            m1 + (m2 - m1) * hue * 6.0
        } else if hue < 0.5 {
            m2
        } else if hue < 2.0 / 3.0 {
            m1 + (m2 - m1) * (2.0 / 3.0 - hue) * 6.0
        } else {
            m1
        }
    };
    (v(h + 1.0 / 3.0), v(h), v(h - 1.0 / 3.0))
}

pub(crate) fn parse_hex_rgb(rgb: &str) -> Option<(f64, f64, f64)> {
    let tail = rgb.get(rgb.len().checked_sub(6)?..)?;
    let r = u8::from_str_radix(&tail[0..2], 16).ok()?;
    let g = u8::from_str_radix(&tail[2..4], 16).ok()?;
    let b = u8::from_str_radix(&tail[4..6], 16).ok()?;
    Some((f64::from(r) / 255.0, f64::from(g) / 255.0, f64::from(b) / 255.0))
}

pub fn category(rgb: Option<&str>) -> Option<&'static str> {
    let rgb = rgb.filter(|s| !s.is_empty())?;
    let (r, g, b) = parse_hex_rgb(rgb)?;
    let (h, s, v) = rgb_to_hsv(r, g, b);
    if v < 0.3 {
        return None;
    }
    if s < 0.15 {
        return if v < 0.9 { Some(MUTATION) } else { None };
    }
    let hue = h * 360.0;
    CATEGORY_HUES
        .iter()
        .min_by(|a, b| {
            (a.1 - hue)
                .abs()
                .partial_cmp(&(b.1 - hue).abs())
                .unwrap_or(std::cmp::Ordering::Equal)
        })
        .map(|(cat, _)| *cat)
}

pub fn snap(rgb: Option<&str>) -> Option<&'static str> {
    let cat = category(rgb)?;
    CATEGORY_COLORS
        .iter()
        .find(|(k, _)| *k == cat)
        .map(|(_, v)| *v)
}

fn font_tag_re() -> &'static Regex {
    static RE: OnceLock<Regex> = OnceLock::new();
    RE.get_or_init(|| Regex::new(r"(?i)<\s*font").unwrap())
}

pub fn tag_runs(runs: &[(String, Option<String>)]) -> String {
    let mut segs: Vec<(String, Option<&'static str>)> = Vec::new();
    for (text, rgb) in runs {
        if text.is_empty() {
            continue;
        }
        let mut color = snap(rgb.as_deref());
        if text.trim().is_empty() && !segs.is_empty() {
            color = segs.last().unwrap().1;
        }
        if let Some(last) = segs.last_mut() {
            if last.1 == color {
                last.0.push_str(text);
                continue;
            }
        }
        segs.push((text.clone(), color));
    }

    let mut out = String::new();
    let ft = font_tag_re();
    for (text, color) in segs {
        let Some(c) = color else {
            out.push_str(&text);
            continue;
        };
        let core = text.trim();
        if core.is_empty() || ft.is_match(&text) {
            out.push_str(&text);
            continue;
        }
        let start = text.find(core).unwrap();
        let end = start + core.len();
        out.push_str(&text[..start]);
        out.push_str(&format!("<font color=\"{c}\">{core}</font>"));
        out.push_str(&text[end..]);
    }
    out
}

pub fn col_index(letters: &str) -> usize {
    let mut n = 0usize;
    for b in letters.bytes() {
        n = n * 26 + usize::from(b.saturating_sub(64));
    }
    n.saturating_sub(1)
}

fn number_text(value: &str) -> String {
    match value.parse::<f64>() {
        Ok(f) if f.is_finite() && f.fract() == 0.0 => format!("{f:.0}"),
        Ok(f) => f.to_string(),
        Err(_) => value.to_string(),
    }
}

fn apply_tint(rgb: &str, tint: f64) -> String {
    let Some((r, g, b)) = parse_hex_rgb(rgb) else {
        return rgb.to_string();
    };
    let (h, mut l, s) = rgb_to_hls(r, g, b);
    l = if tint < 0.0 {
        l * (1.0 + tint)
    } else {
        l * (1.0 - tint) + tint
    };
    let (r2, g2, b2) = hls_to_rgb(h, l, s);
    format!(
        "{:02X}{:02X}{:02X}",
        (r2 * 255.0).round().clamp(0.0, 255.0) as u8,
        (g2 * 255.0).round().clamp(0.0, 255.0) as u8,
        (b2 * 255.0).round().clamp(0.0, 255.0) as u8
    )
}

fn local_name(name: &[u8]) -> &[u8] {
    match name.iter().rposition(|&b| b == b':') {
        Some(i) => &name[i + 1..],
        None => name,
    }
}

fn attr_val(e: &quick_xml::events::BytesStart<'_>, wanted: &[u8]) -> Option<String> {
    for attr in e.attributes().flatten() {
        if local_name(attr.key.as_ref()) == wanted {
            return attr.unescape_value().ok().map(|s| s.into_owned());
        }
    }
    None
}

fn normalize_zip_path(rel_target: &str) -> String {
    if let Some(abs) = rel_target.strip_prefix('/') {
        return abs.to_string();
    }
    let mut parts: Vec<&str> = vec!["xl"];
    for seg in rel_target.split('/') {
        match seg {
            "" | "." => {}
            ".." => {
                parts.pop();
            }
            s => parts.push(s),
        }
    }
    parts.join("/")
}

pub enum SheetRef<'a> {
    Index(usize),
    Name(&'a str),
}

pub struct ColorWorkbook {
    zip: ZipArchive<Cursor<Vec<u8>>>,
    theme: Vec<String>,
    xf_colors: Vec<Option<String>>,
    xf_fills: Vec<FillKind>,
    shared: Vec<Vec<(String, Option<String>)>>,
    sheets: Vec<(String, String)>,
}

impl ColorWorkbook {
    pub fn from_bytes(data: Vec<u8>) -> Result<Self, RichColorError> {
        let mut zip = ZipArchive::new(Cursor::new(data))?;
        let theme = read_theme(&mut zip)?;
        let (xf_colors, xf_fills) = read_styles(&mut zip, &theme)?;
        let shared = read_shared(&mut zip, &theme)?;
        let sheets = read_sheets(&mut zip)?;
        Ok(Self {
            zip,
            theme,
            xf_colors,
            xf_fills,
            shared,
            sheets,
        })
    }

    pub fn sheetnames(&self) -> Vec<&str> {
        self.sheets.iter().map(|(n, _)| n.as_str()).collect()
    }

    pub fn rows(
        &mut self,
        sheet: SheetRef<'_>,
        min_row: usize,
        max_col: Option<usize>,
        cell_colors: bool,
    ) -> Result<Vec<(usize, HashMap<usize, Cell>)>, RichColorError> {
        let path = match sheet {
            SheetRef::Index(i) => self
                .sheets
                .get(i)
                .map(|(_, p)| p.clone())
                .ok_or_else(|| RichColorError::Invalid(format!("sheet index {i} out of range")))?,
            SheetRef::Name(name) => self
                .sheets
                .iter()
                .find(|(n, _)| n == name)
                .map(|(_, p)| p.clone())
                .ok_or_else(|| RichColorError::Invalid(format!("sheet {name} not found")))?,
        };

        let xml = read_entry_string(&mut self.zip, &path)?
            .ok_or_else(|| RichColorError::Invalid(format!("missing worksheet {path}")))?;

        let mut reader = Reader::from_str(&xml);
        let mut out = Vec::new();
        let mut cur_row_num = 0usize;
        let mut cells: HashMap<usize, Cell> = HashMap::new();

        // Cell parsing state
        let mut in_cell = false;
        let mut cell_col = 0usize;
        let mut cell_kind = String::new();
        let mut cell_xf = 0usize;
        let mut in_v = false;
        let mut v_text = String::new();
        let mut has_v = false;
        let mut in_is = false;
        let mut is_runs: Vec<(String, Option<String>)> = Vec::new();
        let mut in_r = false;
        let mut r_text = String::new();
        let mut r_color: Option<String> = None;
        let mut in_rpr = false;
        let mut in_t = false;

        let mut buf = Vec::new();
        loop {
            match reader.read_event_into(&mut buf)? {
                Event::Start(e) => {
                    let lname = local_name(e.name().as_ref()).to_vec();
                    match lname.as_slice() {
                        b"row" => {
                            if let Some(r) = attr_val(&e, b"r").and_then(|s| s.parse().ok()) {
                                cur_row_num = r;
                            }
                            cells.clear();
                        }
                        b"c" => {
                            let r_attr = attr_val(&e, b"r").unwrap_or_default();
                            if let Some((col, row)) = parse_cell_ref(&r_attr) {
                                cur_row_num = row;
                                cell_col = col;
                            } else {
                                cell_col = cells.keys().copied().max().map_or(0, |m| m + 1);
                            }
                            if cur_row_num >= min_row && max_col.is_none_or(|m| cell_col < m) {
                                in_cell = true;
                                cell_kind = attr_val(&e, b"t").unwrap_or_else(|| "n".into());
                                cell_xf = attr_val(&e, b"s")
                                    .and_then(|s| s.parse().ok())
                                    .unwrap_or(0);
                                in_v = false;
                                v_text.clear();
                                has_v = false;
                                in_is = false;
                                is_runs.clear();
                                in_r = false;
                                r_text.clear();
                                r_color = None;
                                in_rpr = false;
                                in_t = false;
                            }
                        }
                        b"v" if in_cell => {
                            in_v = true;
                            has_v = true;
                            v_text.clear();
                        }
                        b"is" if in_cell => {
                            in_is = true;
                            is_runs.clear();
                        }
                        b"r" if in_cell && in_is => {
                            in_r = true;
                            r_text.clear();
                            r_color = None;
                        }
                        b"rPr" if in_cell && in_r => {
                            in_rpr = true;
                        }
                        b"color" if in_cell && in_rpr => {
                            r_color = color_from_attrs(&e, &self.theme);
                        }
                        b"t" if in_cell && in_is => {
                            in_t = true;
                        }
                        _ => {}
                    }
                }
                Event::Empty(e) => {
                    let lname = local_name(e.name().as_ref()).to_vec();
                    match lname.as_slice() {
                        b"color" if in_cell && in_rpr => {
                            r_color = color_from_attrs(&e, &self.theme);
                        }
                        b"c" => {
                            let r_attr = attr_val(&e, b"r").unwrap_or_default();
                            if let Some((col, row)) = parse_cell_ref(&r_attr) {
                                cur_row_num = row;
                                cell_col = col;
                            } else {
                                cell_col = cells.keys().copied().max().map_or(0, |m| m + 1);
                            }
                            if cur_row_num >= min_row && max_col.is_none_or(|m| cell_col < m) {
                                let xf = attr_val(&e, b"s")
                                    .and_then(|s| s.parse().ok())
                                    .unwrap_or(0);
                                let fill = self.xf_fills.get(xf).copied().unwrap_or(FillKind::None);
                                if fill != FillKind::None {
                                    cells.insert(
                                        cell_col,
                                        Cell {
                                            text: String::new(),
                                            tagged: String::new(),
                                            fill,
                                        },
                                    );
                                }
                            }
                        }
                        _ => {}
                    }
                }
                Event::Text(t) => {
                    if in_cell {
                        let s = t.unescape()?.into_owned();
                        if in_v {
                            v_text.push_str(&s);
                        } else if in_is && in_t {
                            r_text.push_str(&s);
                        }
                    }
                }
                Event::CData(c) => {
                    if in_cell {
                        let s = String::from_utf8_lossy(c.as_ref()).into_owned();
                        if in_v {
                            v_text.push_str(&s);
                        } else if in_is && in_t {
                            r_text.push_str(&s);
                        }
                    }
                }
                Event::End(e) => {
                    let lname = local_name(e.name().as_ref()).to_vec();
                    match lname.as_slice() {
                        b"t" if in_cell && in_is => {
                            in_t = false;
                            if !in_r {
                                is_runs.push((std::mem::take(&mut r_text), None));
                            }
                        }
                        b"rPr" if in_cell => in_rpr = false,
                        b"r" if in_cell && in_is => {
                            in_r = false;
                            is_runs.push((std::mem::take(&mut r_text), r_color.take()));
                        }
                        b"is" if in_cell => in_is = false,
                        b"v" if in_cell => in_v = false,
                        b"c" if in_cell => {
                            in_cell = false;
                            let fill = self
                                .xf_fills
                                .get(cell_xf)
                                .copied()
                                .unwrap_or(FillKind::None);
                            let cell_color = if cell_colors {
                                self.xf_colors.get(cell_xf).and_then(|c| c.clone())
                            } else {
                                None
                            };
                            let runs: Option<Vec<(String, Option<String>)>> =
                                match cell_kind.as_str() {
                                    "s" => {
                                        if !has_v || v_text.is_empty() {
                                            None
                                        } else if let Ok(idx) = v_text.trim().parse::<usize>() {
                                            self.shared.get(idx).cloned()
                                        } else {
                                            None
                                        }
                                    }
                                    "inlineStr" => Some(std::mem::take(&mut is_runs)),
                                    _ if !has_v => None,
                                    "n" => Some(vec![(number_text(&v_text), None)]),
                                    "b" => Some(vec![(
                                        if v_text.trim() == "1" {
                                            "True".into()
                                        } else {
                                            "False".into()
                                        },
                                        None,
                                    )]),
                                    _ => Some(vec![(std::mem::take(&mut v_text), None)]),
                                };

                            if let Some(raw_runs) = runs {
                                let merged_runs: Vec<(String, Option<String>)> = raw_runs
                                    .into_iter()
                                    .map(|(t, c)| (t, c.or_else(|| cell_color.clone())))
                                    .collect();
                                let text: String =
                                    merged_runs.iter().map(|(t, _)| t.as_str()).collect();
                                if !text.is_empty() {
                                    let tagged = tag_runs(&merged_runs);
                                    cells.insert(cell_col, Cell { text, tagged, fill });
                                } else if fill != FillKind::None {
                                    cells.insert(
                                        cell_col,
                                        Cell {
                                            text: String::new(),
                                            tagged: String::new(),
                                            fill,
                                        },
                                    );
                                }
                            } else if fill != FillKind::None {
                                cells.insert(
                                    cell_col,
                                    Cell {
                                        text: String::new(),
                                        tagged: String::new(),
                                        fill,
                                    },
                                );
                            }
                        }
                        b"row" => {
                            if !cells.is_empty() && cur_row_num >= min_row {
                                out.push((cur_row_num, std::mem::take(&mut cells)));
                            } else {
                                cells.clear();
                            }
                        }
                        _ => {}
                    }
                }
                Event::Eof => break,
                _ => {}
            }
            buf.clear();
        }
        Ok(out)
    }
}

fn parse_cell_ref(r: &str) -> Option<(usize, usize)> {
    let split = r.bytes().position(|b| b.is_ascii_digit())?;
    if split == 0 {
        return None;
    }
    let letters = &r[..split];
    if !letters.bytes().all(|b| b.is_ascii_uppercase()) {
        return None;
    }
    let row: usize = r[split..].parse().ok()?;
    Some((col_index(letters), row))
}

fn read_entry_string(
    zip: &mut ZipArchive<Cursor<Vec<u8>>>,
    name: &str,
) -> Result<Option<String>, RichColorError> {
    let Ok(mut entry) = zip.by_name(name) else {
        return Ok(None);
    };
    let mut text = String::new();
    entry.read_to_string(&mut text)?;
    Ok(Some(text))
}

fn color_from_attrs(e: &quick_xml::events::BytesStart<'_>, theme: &[String]) -> Option<String> {
    let mut rgb = attr_val(e, b"rgb");
    if rgb.is_none() {
        if let Some(idx) = attr_val(e, b"theme").and_then(|s| s.parse::<usize>().ok()) {
            rgb = theme.get(idx).cloned();
        }
    }
    let rgb = rgb.filter(|s| !s.is_empty())?;
    let tail = rgb.get(rgb.len().checked_sub(6)?..)?.to_uppercase();
    let tint = attr_val(e, b"tint")
        .and_then(|s| s.parse::<f64>().ok())
        .unwrap_or(0.0);
    if tint != 0.0 {
        Some(apply_tint(&tail, tint))
    } else {
        Some(tail)
    }
}

fn classify_fill(pattern_type: &str, fg_rgb: Option<&str>, fg_is_non_rgb_attr: bool) -> FillKind {
    if pattern_type.is_empty() || pattern_type == "none" {
        return FillKind::None;
    }
    if fg_is_non_rgb_attr {
        return FillKind::Other;
    }
    let Some(rgb) = fg_rgb else {
        return FillKind::None;
    };
    let Some((r, g, b)) = parse_hex_rgb(rgb) else {
        return FillKind::Other;
    };
    let (h, s, v) = rgb_to_hsv(r, g, b);
    if s < 0.1 {
        return if v >= 0.95 {
            FillKind::None
        } else {
            FillKind::Other
        };
    }
    let hue = h * 360.0;
    if (40.0..70.0).contains(&hue) {
        FillKind::None
    } else if (70.0..170.0).contains(&hue) {
        FillKind::Green
    } else {
        FillKind::Other
    }
}

fn read_theme(zip: &mut ZipArchive<Cursor<Vec<u8>>>) -> Result<Vec<String>, RichColorError> {
    let Some(xml) = read_entry_string(zip, "xl/theme/theme1.xml")? else {
        return Ok(Vec::new());
    };
    let mut reader = Reader::from_str(&xml);
    let mut out = Vec::new();
    let mut in_scheme = false;
    let mut depth = 0usize;
    let mut cur_val = String::new();
    let mut buf = Vec::new();

    loop {
        match reader.read_event_into(&mut buf)? {
            Event::Start(e) => {
                let qn = e.name();
                let lname = local_name(qn.as_ref());
                if lname == b"clrScheme" {
                    in_scheme = true;
                    depth = 0;
                } else if in_scheme {
                    depth += 1;
                    if depth == 1 {
                        cur_val.clear();
                    } else if depth == 2 && cur_val.is_empty() {
                        if lname == b"srgbClr" {
                            cur_val = attr_val(&e, b"val").unwrap_or_default();
                        } else if lname == b"sysClr" {
                            cur_val = attr_val(&e, b"lastClr").unwrap_or_default();
                        }
                    }
                }
            }
            Event::Empty(e) if in_scheme => {
                let qn = e.name();
                let lname = local_name(qn.as_ref());
                if depth == 0 {
                    out.push(String::new());
                } else if depth == 1 && cur_val.is_empty() {
                    if lname == b"srgbClr" {
                        cur_val = attr_val(&e, b"val").unwrap_or_default();
                    } else if lname == b"sysClr" {
                        cur_val = attr_val(&e, b"lastClr").unwrap_or_default();
                    }
                }
            }
            Event::End(e) if in_scheme => {
                let qn = e.name();
                let lname = local_name(qn.as_ref());
                if lname == b"clrScheme" {
                    break;
                }
                if depth == 1 {
                    out.push(std::mem::take(&mut cur_val));
                }
                depth = depth.saturating_sub(1);
            }
            Event::Eof => break,
            _ => {}
        }
        buf.clear();
    }

    if out.len() >= 4 {
        out.swap(0, 1);
        out.swap(2, 3);
    }
    Ok(out)
}

fn read_styles(
    zip: &mut ZipArchive<Cursor<Vec<u8>>>,
    theme: &[String],
) -> Result<(Vec<Option<String>>, Vec<FillKind>), RichColorError> {
    let Some(xml) = read_entry_string(zip, "xl/styles.xml")? else {
        return Ok((Vec::new(), Vec::new()));
    };
    let mut reader = Reader::from_str(&xml);
    let mut fonts: Vec<Option<String>> = Vec::new();
    let mut fills: Vec<FillKind> = Vec::new();
    let mut xf_colors: Vec<Option<String>> = Vec::new();
    let mut xf_fills: Vec<FillKind> = Vec::new();

    let mut in_fonts = false;
    let mut in_font = false;
    let mut font_color: Option<String> = None;

    let mut in_fills = false;
    let mut in_fill = false;
    let mut pattern_type = String::new();
    let mut fg_rgb: Option<String> = None;
    let mut fg_non_rgb = false;

    let mut in_cell_xfs = false;
    let mut buf = Vec::new();

    loop {
        match reader.read_event_into(&mut buf)? {
            Event::Start(e) => {
                let lname = local_name(e.name().as_ref()).to_vec();
                match lname.as_slice() {
                    b"fonts" => in_fonts = true,
                    b"font" if in_fonts => {
                        in_font = true;
                        font_color = None;
                    }
                    b"color" if in_font => font_color = color_from_attrs(&e, theme),
                    b"fills" => in_fills = true,
                    b"fill" if in_fills => {
                        in_fill = true;
                        pattern_type.clear();
                        fg_rgb = None;
                        fg_non_rgb = false;
                    }
                    b"patternFill" if in_fill => {
                        pattern_type = attr_val(&e, b"patternType").unwrap_or_default();
                    }
                    b"fgColor" if in_fill => {
                        if let Some(r) = attr_val(&e, b"rgb") {
                            fg_rgb = Some(r);
                        } else if attr_val(&e, b"theme").is_some()
                            || attr_val(&e, b"indexed").is_some()
                            || attr_val(&e, b"auto").is_some()
                        {
                            fg_non_rgb = true;
                        }
                    }
                    b"cellXfs" => in_cell_xfs = true,
                    b"xf" if in_cell_xfs => {
                        let fid = attr_val(&e, b"fontId")
                            .and_then(|s| s.parse::<usize>().ok())
                            .unwrap_or(0);
                        let fill_id = attr_val(&e, b"fillId")
                            .and_then(|s| s.parse::<usize>().ok())
                            .unwrap_or(0);
                        xf_colors.push(fonts.get(fid).and_then(|c| c.clone()));
                        xf_fills.push(fills.get(fill_id).copied().unwrap_or(FillKind::None));
                    }
                    _ => {}
                }
            }
            Event::Empty(e) => {
                let lname = local_name(e.name().as_ref()).to_vec();
                match lname.as_slice() {
                    b"font" if in_fonts => fonts.push(None),
                    b"color" if in_font => font_color = color_from_attrs(&e, theme),
                    b"fill" if in_fills => fills.push(FillKind::None),
                    b"patternFill" if in_fill => {
                        pattern_type = attr_val(&e, b"patternType").unwrap_or_default();
                    }
                    b"fgColor" if in_fill => {
                        if let Some(r) = attr_val(&e, b"rgb") {
                            fg_rgb = Some(r);
                        } else if attr_val(&e, b"theme").is_some()
                            || attr_val(&e, b"indexed").is_some()
                            || attr_val(&e, b"auto").is_some()
                        {
                            fg_non_rgb = true;
                        }
                    }
                    b"xf" if in_cell_xfs => {
                        let fid = attr_val(&e, b"fontId")
                            .and_then(|s| s.parse::<usize>().ok())
                            .unwrap_or(0);
                        let fill_id = attr_val(&e, b"fillId")
                            .and_then(|s| s.parse::<usize>().ok())
                            .unwrap_or(0);
                        xf_colors.push(fonts.get(fid).and_then(|c| c.clone()));
                        xf_fills.push(fills.get(fill_id).copied().unwrap_or(FillKind::None));
                    }
                    _ => {}
                }
            }
            Event::End(e) => {
                let lname = local_name(e.name().as_ref()).to_vec();
                match lname.as_slice() {
                    b"fonts" => in_fonts = false,
                    b"font" if in_fonts => {
                        in_font = false;
                        fonts.push(font_color.take());
                    }
                    b"fills" => in_fills = false,
                    b"fill" if in_fills => {
                        in_fill = false;
                        fills.push(classify_fill(&pattern_type, fg_rgb.as_deref(), fg_non_rgb));
                    }
                    b"cellXfs" => in_cell_xfs = false,
                    _ => {}
                }
            }
            Event::Eof => break,
            _ => {}
        }
        buf.clear();
    }

    Ok((xf_colors, xf_fills))
}

fn read_shared(
    zip: &mut ZipArchive<Cursor<Vec<u8>>>,
    theme: &[String],
) -> Result<Vec<Vec<(String, Option<String>)>>, RichColorError> {
    let Some(xml) = read_entry_string(zip, "xl/sharedStrings.xml")? else {
        return Ok(Vec::new());
    };
    let mut reader = Reader::from_str(&xml);
    let mut out = Vec::new();
    let mut in_si = false;
    let mut runs: Vec<(String, Option<String>)> = Vec::new();
    let mut in_r = false;
    let mut in_rpr = false;
    let mut in_t = false;
    let mut r_text = String::new();
    let mut r_color: Option<String> = None;
    let mut plain_text = String::new();
    let mut saw_r = false;
    let mut buf = Vec::new();

    loop {
        match reader.read_event_into(&mut buf)? {
            Event::Start(e) => {
                let lname = local_name(e.name().as_ref()).to_vec();
                match lname.as_slice() {
                    b"si" => {
                        in_si = true;
                        runs.clear();
                        plain_text.clear();
                        saw_r = false;
                    }
                    b"r" if in_si => {
                        in_r = true;
                        saw_r = true;
                        r_text.clear();
                        r_color = None;
                    }
                    b"rPr" if in_r => in_rpr = true,
                    b"color" if in_rpr => r_color = color_from_attrs(&e, theme),
                    b"t" if in_si => in_t = true,
                    _ => {}
                }
            }
            Event::Empty(e) => {
                if in_rpr && local_name(e.name().as_ref()) == b"color" {
                    r_color = color_from_attrs(&e, theme);
                }
            }
            Event::Text(t) if in_si && in_t => {
                let s = t.unescape()?.into_owned();
                if in_r {
                    r_text.push_str(&s);
                } else {
                    plain_text.push_str(&s);
                }
            }
            Event::CData(c) if in_si && in_t => {
                let s = String::from_utf8_lossy(c.as_ref()).into_owned();
                if in_r {
                    r_text.push_str(&s);
                } else {
                    plain_text.push_str(&s);
                }
            }
            Event::End(e) => {
                let lname = local_name(e.name().as_ref()).to_vec();
                match lname.as_slice() {
                    b"t" if in_si => in_t = false,
                    b"rPr" if in_r => in_rpr = false,
                    b"r" if in_si => {
                        in_r = false;
                        runs.push((std::mem::take(&mut r_text), r_color.take()));
                    }
                    b"si" if in_si => {
                        in_si = false;
                        if saw_r {
                            out.push(std::mem::take(&mut runs));
                        } else {
                            out.push(vec![(std::mem::take(&mut plain_text), None)]);
                        }
                    }
                    _ => {}
                }
            }
            Event::Eof => break,
            _ => {}
        }
        buf.clear();
    }
    Ok(out)
}

fn read_sheets(zip: &mut ZipArchive<Cursor<Vec<u8>>>) -> Result<Vec<(String, String)>, RichColorError> {
    let mut targets: HashMap<String, String> = HashMap::new();
    if let Some(rels_xml) = read_entry_string(zip, "xl/_rels/workbook.xml.rels")? {
        let mut reader = Reader::from_str(&rels_xml);
        let mut buf = Vec::new();
        loop {
            match reader.read_event_into(&mut buf)? {
                Event::Start(e) | Event::Empty(e)
                    if local_name(e.name().as_ref()) == b"Relationship" =>
                {
                    if let (Some(id), Some(target)) = (attr_val(&e, b"Id"), attr_val(&e, b"Target"))
                    {
                        targets.insert(id, normalize_zip_path(&target));
                    }
                }
                Event::Eof => break,
                _ => {}
            }
            buf.clear();
        }
    }

    let Some(wb_xml) = read_entry_string(zip, "xl/workbook.xml")? else {
        return Ok(Vec::new());
    };
    let mut sheets = Vec::new();
    let mut reader = Reader::from_str(&wb_xml);
    let mut buf = Vec::new();
    loop {
        match reader.read_event_into(&mut buf)? {
            Event::Start(e) | Event::Empty(e) if local_name(e.name().as_ref()) == b"sheet" => {
                let name = attr_val(&e, b"name").unwrap_or_default();
                let rid = attr_val(&e, b"id").unwrap_or_default();
                let path = targets.get(&rid).cloned().unwrap_or_default();
                sheets.push((name, path));
            }
            Event::Eof => break,
            _ => {}
        }
        buf.clear();
    }
    Ok(sheets)
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::io::Write;
    use zip::write::SimpleFileOptions;

    #[test]
    fn category_snap_and_tag_runs_match_python() {
        assert_eq!(category(Some("FFFF0000")), Some(COMBAT));
        assert_eq!(category(Some("0000FF")), Some(SIGNS));
        assert_eq!(category(Some("00AA00")), Some(ALCHEMY));
        assert_eq!(category(Some("FFCC00")), Some(GENERAL));
        assert_eq!(category(Some("888888")), Some(MUTATION));
        assert_eq!(category(Some("000000")), None);
        assert_eq!(category(Some("FFFFFF")), None);

        let tagged = tag_runs(&[
            ("ใช้ ".into(), None),
            ("Igni".into(), Some("4A90D9".into())),
            (" ".into(), None),
            ("โจมตี".into(), Some("FF0000".into())),
        ]);
        assert_eq!(
            tagged,
            "ใช้ <font color=\"#4a90d9\">Igni</font> <font color=\"#c8463a\">โจมตี</font>"
        );

        let keep_spaces = tag_runs(&[
            ("A".into(), Some("FF0000".into())),
            (" ".into(), None),
            ("B".into(), Some("CC1111".into())),
        ]);
        assert_eq!(keep_spaces, "<font color=\"#c8463a\">A B</font>");

        // Never double-wrap existing <font tags
        let already = tag_runs(&[("<font color=\"#fff\">X</font>".into(), Some("FF0000".into()))]);
        assert_eq!(already, "<font color=\"#fff\">X</font>");
    }

    #[test]
    fn minimal_xlsx_reads_rich_runs_and_fill_colors() {
        let mut buf = Cursor::new(Vec::new());
        {
            let mut w = zip::ZipWriter::new(&mut buf);
            let opt = SimpleFileOptions::default();
            w.start_file("xl/workbook.xml", opt).unwrap();
            w.write_all(br#"<workbook xmlns:r="http://schemas.openxmlformats.org/officeDocument/2006/relationships"><sheets><sheet name="Sheet1" sheetId="1" r:id="rId1"/></sheets></workbook>"#).unwrap();
            w.start_file("xl/_rels/workbook.xml.rels", opt).unwrap();
            w.write_all(br#"<Relationships><Relationship Id="rId1" Target="worksheets/sheet1.xml"/></Relationships>"#).unwrap();
            w.start_file("xl/styles.xml", opt).unwrap();
            w.write_all(br#"<styleSheet><fonts><font><color rgb="FF000000"/></font></fonts><fills><fill><patternFill patternType="none"/></fill><fill><patternFill patternType="solid"><fgColor rgb="FF00CC44"/></patternFill></fill></fills><cellXfs><xf fontId="0" fillId="0"/><xf fontId="0" fillId="1"/></cellXfs></styleSheet>"#).unwrap();
            w.start_file("xl/worksheets/sheet1.xml", opt).unwrap();
            w.write_all(br#"<worksheet><sheetData><row r="1"><c r="A1" t="inlineStr" s="1"><is><r><rPr><color rgb="FFFF2222"/></rPr><t>Combat</t></r><r><t> skill</t></r></is></c></row></sheetData></worksheet>"#).unwrap();
            w.finish().unwrap();
        }
        let mut wb = ColorWorkbook::from_bytes(buf.into_inner()).unwrap();
        assert_eq!(wb.sheetnames(), vec!["Sheet1"]);
        let rows = wb.rows(SheetRef::Name("Sheet1"), 1, None, true).unwrap();
        assert_eq!(rows.len(), 1);
        let c = &rows[0].1[&0];
        assert_eq!(c.text, "Combat skill");
        assert_eq!(c.tagged, "<font color=\"#c8463a\">Combat</font> skill");
        assert_eq!(c.fill, FillKind::Green);
    }
}
