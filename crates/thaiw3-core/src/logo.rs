//! Thai game logo patcher for the main menu and press-any-key screens (`CR2W` + `DXT5`/`BC3`).

use std::collections::{BTreeSet, HashMap, HashSet};
use std::path::Path;

use image::imageops::FilterType;
use image::{Rgba, RgbaImage};
use thiserror::Error;

use crate::bundle::{iter_bundle, BundleFile};
use crate::paths::assets_dir;
use crate::progress::ProgressCallback;
use crate::swf_font::{swf_body, tags, Bits};

pub const GUI_BUNDLE: &str = "r4gui.bundle";
pub const MENU_FILES: &[&str] = &[
    "gameplay\\gui_new\\swf\\mainmenu\\panel_ingamemenu.redswf",
    "gameplay\\gui_new\\swf\\startscreen\\panel_startscreen.redswf",
    "gameplay\\gui_new\\swf\\startscreen\\panel_startscreen_ep1.redswf",
    "gameplay\\gui_new\\swf\\startscreen\\panel_startscreen_ep2.redswf",
];
pub const LOGO_FRAMES: &[&str] = &["EN", "REST"];
pub const LOGO_SYMBOL: &str = "GameLogo";
pub const DXT5: &str = "TCM_DXTAlpha";
pub const HEADER_CRC_SEED: u32 = 0xDEAD_BEEF;
pub const HEADER_SIZE: usize = 160;

#[derive(Debug, Error)]
pub enum LogoError {
    #[error("{0}")]
    Invalid(String),
    #[error("Bundle error: {0}")]
    Bundle(#[from] crate::bundle::BundleError),
    #[error("SWF error: {0}")]
    Swf(#[from] crate::swf_font::SwfFontError),
    #[error("Image error: {0}")]
    Image(#[from] image::ImageError),
}

pub fn logo_image() -> std::path::PathBuf {
    assets_dir().join("logo").join("thai_logo.png")
}

pub fn logo_available() -> bool {
    logo_image().is_file()
}

#[derive(Debug, Clone)]
pub(crate) struct Export {
    pub index: usize,
    pub cls: String,
    pub offset: usize,
    pub size: usize,
    pub props: HashMap<String, Vec<u8>>,
    pub props_end: usize,
}

#[derive(Debug, Clone)]
pub(crate) struct Cr2w {
    pub names: Vec<String>,
    pub tables: Vec<(usize, usize, u32)>,
    pub exports: Vec<Export>,
}

fn u16_le(d: &[u8], off: usize) -> u16 {
    u16::from_le_bytes([d[off], d[off + 1]])
}

fn u32_le(d: &[u8], off: usize) -> u32 {
    u32::from_le_bytes([d[off], d[off + 1], d[off + 2], d[off + 3]])
}

pub(crate) fn read_cr2w(data: &[u8]) -> Result<Cr2w, LogoError> {
    if data.len() < HEADER_SIZE || &data[..4] != b"CR2W" {
        return Err(LogoError::Invalid("not a CR2W file".into()));
    }
    let mut tables = Vec::with_capacity(10);
    for i in 0..10 {
        let base = 40 + i * 12;
        tables.push((
            u32_le(data, base) as usize,
            u32_le(data, base + 4) as usize,
            u32_le(data, base + 8),
        ));
    }
    let (str_off, str_len, _) = tables[0];
    let strings = &data[str_off..str_off + str_len];
    let mut names: Vec<String> = Vec::with_capacity(tables[1].1);
    for i in 0..tables[1].1 {
        let o = u32_le(data, tables[1].0 + i * 8) as usize;
        let nul = strings[o..]
            .iter()
            .position(|&b| b == 0)
            .ok_or_else(|| LogoError::Invalid("unterminated CR2W name".into()))?;
        names.push(strings[o..o + nul].iter().map(|&b| b as char).collect());
    }
    let mut exports = Vec::with_capacity(tables[4].1);
    for i in 0..tables[4].1 {
        let base = tables[4].0 + i * 24;
        let cls = u16_le(data, base) as usize;
        let size = u32_le(data, base + 8) as usize;
        let offset = u32_le(data, base + 12) as usize;
        let mut props = HashMap::new();
        let mut p = offset + 1;
        loop {
            let name = u16_le(data, p) as usize;
            if name == 0 {
                p += 2;
                break;
            }
            let ln = u32_le(data, p + 4) as usize;
            props.insert(names[name].clone(), data[p + 8..p + 4 + ln].to_vec());
            p += 4 + ln;
        }
        exports.push(Export {
            index: i,
            cls: names[cls].clone(),
            offset,
            size,
            props,
            props_end: p,
        });
    }
    Ok(Cr2w {
        names,
        tables,
        exports,
    })
}

pub(crate) fn fix_crcs(data: &mut [u8], cr2w: &Cr2w, changed: &HashSet<usize>) {
    let (table_off, count, _) = cr2w.tables[4];
    for exp in &cr2w.exports {
        if changed.contains(&exp.index) {
            let crc = crc32fast::hash(&data[exp.offset..exp.offset + exp.size]);
            let pos = table_off + exp.index * 24 + 20;
            data[pos..pos + 4].copy_from_slice(&crc.to_le_bytes());
        }
    }
    let table_crc = crc32fast::hash(&data[table_off..table_off + count * 24]);
    let slot = 40 + 4 * 12 + 8;
    data[slot..slot + 4].copy_from_slice(&table_crc.to_le_bytes());

    data[32..36].copy_from_slice(&HEADER_CRC_SEED.to_le_bytes());
    let hdr_crc = crc32fast::hash(&data[..HEADER_SIZE]);
    data[32..36].copy_from_slice(&hdr_crc.to_le_bytes());
}

fn rect_len(d: &[u8], p: usize) -> usize {
    (5 + 4 * (d[p] >> 3) as usize).div_ceil(8)
}

fn matrix_len(d: &[u8], p: usize) -> Result<usize, LogoError> {
    let mut b = Bits::new(d, p);
    for _ in 0..2 {
        if b.u(1)? != 0 {
            let n = b.u(5)? as u8;
            let _ = b.u(2 * n)?;
        }
    }
    let n = b.u(5)? as u8;
    let _ = b.u(2 * n)?;
    Ok(b.pos - p + usize::from(b.bit != 0))
}

fn shape_bitmaps(code: u16, d: &[u8]) -> Result<Vec<u16>, LogoError> {
    let mut p = 2 + rect_len(d, 2);
    if code == 83 {
        p += rect_len(d, p) + 1;
    }
    let mut n = d[p] as usize;
    p += 1;
    if n == 0xFF {
        n = u16_le(d, p) as usize;
        p += 2;
    }
    let rgba = code != 2 && code != 22;
    let mut out = Vec::new();
    for _ in 0..n {
        let kind = d[p];
        p += 1;
        if kind == 0x00 {
            p += if rgba { 4 } else { 3 };
        } else if matches!(kind, 0x10 | 0x12 | 0x13) {
            p += matrix_len(d, p)?;
            p += 1 + (d[p] & 15) as usize * if rgba { 5 } else { 4 };
            if kind == 0x13 {
                p += 2;
            }
        } else if (0x40..=0x43).contains(&kind) {
            out.push(u16_le(d, p));
            p += 2;
            p += matrix_len(d, p)?;
        } else {
            return Err(LogoError::Invalid(format!("unknown fill style {kind:#x}")));
        }
    }
    Ok(out)
}

fn sprite_tags(raw: &[u8]) -> Vec<(u16, &[u8])> {
    let mut p = 0usize;
    let mut out = Vec::new();
    while p + 2 <= raw.len() {
        let code_len = u16_le(raw, p);
        p += 2;
        let code = code_len >> 6;
        let mut ln = (code_len & 0x3F) as usize;
        if ln == 0x3F {
            if p + 4 > raw.len() {
                break;
            }
            ln = u32_le(raw, p) as usize;
            p += 4;
        }
        if p + ln > raw.len() {
            break;
        }
        out.push((code, &raw[p..p + ln]));
        p += ln;
        if code == 0 {
            break;
        }
    }
    out
}

fn placed_char(code: u16, d: &[u8]) -> Option<u16> {
    let flags = d[0];
    if (flags & 2) == 0 {
        return None;
    }
    let mut p = 3usize;
    if code == 70 {
        p = 4;
        if (d[1] & 8) != 0 {
            p += d[p..].iter().position(|&b| b == 0)? + 1;
        }
    }
    Some(u16_le(d, p))
}

pub(crate) fn logo_regions(swf: &[u8]) -> Result<Vec<(String, [u16; 4])>, LogoError> {
    let mut images: HashMap<u16, String> = HashMap::new();
    let mut subs: HashMap<u16, (u16, [u16; 4])> = HashMap::new();
    let mut shapes: HashMap<u16, Vec<u16>> = HashMap::new();
    let mut sprites: HashMap<u16, &[u8]> = HashMap::new();
    let mut symbols: HashMap<u16, String> = HashMap::new();

    for (code, d) in tags(swf) {
        match code {
            1009 => {
                let mut p = 10;
                p += 1 + d[p] as usize;
                let len = d[p] as usize;
                let id = (u32_le(d, 0) & 0xFFFF) as u16;
                let name = d[p + 1..p + 1 + len].iter().map(|&b| b as char).collect();
                images.insert(id, name);
            }
            1008 => {
                let cid = u16_le(d, 0);
                let image = u16_le(d, 2);
                let rect = [u16_le(d, 4), u16_le(d, 6), u16_le(d, 8), u16_le(d, 10)];
                subs.insert(cid, (image, rect));
            }
            2 | 22 | 32 | 83 => {
                shapes.insert(u16_le(d, 0), shape_bitmaps(code, d)?);
            }
            39 => {
                sprites.insert(u16_le(d, 0), &d[4..]);
            }
            76 => {
                let count = u16_le(d, 0) as usize;
                let mut p = 2;
                for _ in 0..count {
                    let sym_id = u16_le(d, p);
                    let end = p + 2 + d[p + 2..].iter().position(|&b| b == 0).unwrap_or(0);
                    let sym = d[p + 2..end].iter().map(|&b| b as char).collect();
                    symbols.insert(sym_id, sym);
                    p = end + 1;
                }
            }
            _ => {}
        }
    }

    let mut found = BTreeSet::new();
    for (sid, raw) in sprites {
        let Some(sym) = symbols.get(&sid) else {
            continue;
        };
        if !sym.contains(LOGO_SYMBOL) {
            continue;
        }
        let mut label: Option<String> = None;
        for (code, d) in sprite_tags(raw) {
            if code == 43 {
                let end = d.iter().position(|&b| b == 0).unwrap_or(d.len());
                label = Some(d[..end].iter().map(|&b| b as char).collect());
            } else if code == 1 {
                label = None;
            } else if matches!(code, 26 | 70)
                && label
                    .as_deref()
                    .is_some_and(|l| LOGO_FRAMES.contains(&l))
            {
                if let Some(ch) = placed_char(code, d) {
                    if let Some(bitmaps) = shapes.get(&ch) {
                        for bmp in bitmaps {
                            if let Some(&(img_id, rect)) = subs.get(bmp) {
                                if let Some(img_name) = images.get(&img_id) {
                                    found.insert((img_name.clone(), rect));
                                }
                            }
                        }
                    }
                }
            }
        }
    }

    Ok(found.into_iter().collect())
}

// --- Pure-Rust BC3 (DXT5) codec ---

fn rgb565_to_rgba(c: u16) -> [u8; 3] {
    let r5 = ((c >> 11) & 0x1F) as u8;
    let g6 = ((c >> 5) & 0x3F) as u8;
    let b5 = (c & 0x1F) as u8;
    [
        (r5 << 3) | (r5 >> 2),
        (g6 << 2) | (g6 >> 4),
        (b5 << 3) | (b5 >> 2),
    ]
}

fn rgba_to_rgb565(r: u8, g: u8, b: u8) -> u16 {
    ((u16::from(r >> 3)) << 11) | ((u16::from(g >> 2)) << 5) | u16::from(b >> 3)
}

fn alpha_palette(a0: u8, a1: u8) -> [u8; 8] {
    let mut pal = [0u8; 8];
    pal[0] = a0;
    pal[1] = a1;
    let (x0, x1) = (u16::from(a0), u16::from(a1));
    if a0 > a1 {
        for i in 1..=6u16 {
            pal[i as usize + 1] = (((7 - i) * x0 + i * x1 + 3) / 7) as u8;
        }
    } else {
        for i in 1..=4u16 {
            pal[i as usize + 1] = (((5 - i) * x0 + i * x1 + 2) / 5) as u8;
        }
        pal[6] = 0;
        pal[7] = 255;
    }
    pal
}

fn color_palette(c0: u16, c1: u16) -> [[u8; 3]; 4] {
    let p0 = rgb565_to_rgba(c0);
    let p1 = rgb565_to_rgba(c1);
    let mut pal = [[0u8; 3]; 4];
    pal[0] = p0;
    pal[1] = p1;
    if c0 > c1 {
        for ch in 0..3 {
            let (a, b) = (u16::from(p0[ch]), u16::from(p1[ch]));
            pal[2][ch] = ((2 * a + b + 1) / 3) as u8;
            pal[3][ch] = ((a + 2 * b + 1) / 3) as u8;
        }
    } else {
        for ch in 0..3 {
            let (a, b) = (u16::from(p0[ch]), u16::from(p1[ch]));
            pal[2][ch] = ((a + b) / 2) as u8;
            pal[3][ch] = 0;
        }
    }
    pal
}

pub fn decode_dxt5(blocks: &[u8], width: u32, height: u32) -> Result<RgbaImage, LogoError> {
    let bw = width.div_ceil(4) as usize;
    let bh = height.div_ceil(4) as usize;
    let expected = bw * bh * 16;
    if blocks.len() < expected {
        return Err(LogoError::Invalid(format!(
            "DXT5 buffer too short: {} < {expected}",
            blocks.len()
        )));
    }
    let mut img = RgbaImage::new(width, height);

    for by in 0..bh {
        for bx in 0..bw {
            let b = &blocks[(by * bw + bx) * 16..][..16];
            let apal = alpha_palette(b[0], b[1]);
            let mut abits = 0u64;
            for (k, &byte) in b[2..8].iter().enumerate() {
                abits |= u64::from(byte) << (8 * k);
            }

            let c0 = u16::from_le_bytes([b[8], b[9]]);
            let c1 = u16::from_le_bytes([b[10], b[11]]);
            let cpal = color_palette(c0, c1);
            let cbits = u32::from_le_bytes([b[12], b[13], b[14], b[15]]);

            for py in 0..4usize {
                for px in 0..4usize {
                    let x = (bx * 4 + px) as u32;
                    let y = (by * 4 + py) as u32;
                    if x >= width || y >= height {
                        continue;
                    }
                    let k = py * 4 + px;
                    let a_idx = ((abits >> (3 * k)) & 0x7) as usize;
                    let c_idx = ((cbits >> (2 * k)) & 0x3) as usize;
                    let rgb = cpal[c_idx];
                    img.put_pixel(x, y, Rgba([rgb[0], rgb[1], rgb[2], apal[a_idx]]));
                }
            }
        }
    }
    Ok(img)
}

pub fn encode_dxt5(img: &RgbaImage) -> Vec<u8> {
    let (width, height) = img.dimensions();
    let bw = width.div_ceil(4) as usize;
    let bh = height.div_ceil(4) as usize;
    let mut out = Vec::with_capacity(bw * bh * 16);

    for by in 0..bh {
        for bx in 0..bw {
            let mut block_px = [[0u8; 4]; 16];
            let mut min_a = 255u8;
            let mut max_a = 0u8;
            for py in 0..4usize {
                for px in 0..4usize {
                    let x = ((bx * 4 + px) as u32).min(width.saturating_sub(1));
                    let y = ((by * 4 + py) as u32).min(height.saturating_sub(1));
                    let p = img.get_pixel(x, y).0;
                    min_a = min_a.min(p[3]);
                    max_a = max_a.max(p[3]);
                    block_px[py * 4 + px] = p;
                }
            }

            // Encode alpha block using 8-value linear ramp (a0 > a1 when min != max).
            let (a0, a1) = (max_a, min_a);
            out.push(a0);
            out.push(a1);
            if a0 == a1 {
                out.extend_from_slice(&[0u8; 6]);
            } else {
                let apal = alpha_palette(a0, a1);
                let mut abits = 0u64;
                for (k, px) in block_px.iter().enumerate() {
                    let a = i32::from(px[3]);
                    let mut best_i = 0usize;
                    let mut best_err = i32::MAX;
                    for (idx, &cand) in apal.iter().enumerate() {
                        let err = (a - i32::from(cand)).abs();
                        if err < best_err {
                            best_err = err;
                            best_i = idx;
                        }
                    }
                    abits |= (best_i as u64) << (3 * k);
                }
                out.extend_from_slice(&abits.to_le_bytes()[..6]);
            }

            // Encode color block using visible pixels (a > 0) so transparent pixels don't bleed black.
            let visible: Vec<[u8; 3]> = block_px
                .iter()
                .filter(|p| p[3] > 0)
                .map(|p| [p[0], p[1], p[2]])
                .collect();

            let (c0, c1) = if visible.is_empty() {
                (0u16, 0u16)
            } else {
                // Pick extreme pixels along the dominant RGB channel / luma span to avoid false hues.
                let mut min_p = visible[0];
                let mut max_p = visible[0];
                let mut min_l = i32::MAX;
                let mut max_l = i32::MIN;
                for &p in &visible {
                    let luma = i32::from(p[0]) * 30 + i32::from(p[1]) * 59 + i32::from(p[2]) * 11;
                    if luma < min_l {
                        min_l = luma;
                        min_p = p;
                    }
                    if luma > max_l {
                        max_l = luma;
                        max_p = p;
                    }
                }
                let mut a = rgba_to_rgb565(max_p[0], max_p[1], max_p[2]);
                let mut b = rgba_to_rgb565(min_p[0], min_p[1], min_p[2]);
                if a < b {
                    std::mem::swap(&mut a, &mut b);
                }
                (a, b)
            };

            out.extend_from_slice(&c0.to_le_bytes());
            out.extend_from_slice(&c1.to_le_bytes());
            if c0 == c1 {
                out.extend_from_slice(&0u32.to_le_bytes());
            } else {
                let cpal = color_palette(c0, c1);
                let mut cbits = 0u32;
                for (k, px) in block_px.iter().enumerate() {
                    if px[3] == 0 {
                        continue;
                    }
                    let mut best_i = 0u32;
                    let mut best_err = i32::MAX;
                    for (idx, cand) in cpal.iter().enumerate() {
                        let dr = i32::from(px[0]) - i32::from(cand[0]);
                        let dg = i32::from(px[1]) - i32::from(cand[1]);
                        let db = i32::from(px[2]) - i32::from(cand[2]);
                        let err = dr * dr + dg * dg + db * db;
                        if err < best_err {
                            best_err = err;
                            best_i = idx as u32;
                        }
                    }
                    cbits |= best_i << (2 * k);
                }
                out.extend_from_slice(&cbits.to_le_bytes());
            }
        }
    }
    out
}

fn alpha_bbox(img: &RgbaImage, threshold: u8) -> Option<[u32; 4]> {
    let (w, h) = img.dimensions();
    let mut x1 = w;
    let mut y1 = h;
    let mut x2 = 0u32;
    let mut y2 = 0u32;
    for (x, y, p) in img.enumerate_pixels() {
        if p[3] > threshold {
            x1 = x1.min(x);
            y1 = y1.min(y);
            x2 = x2.max(x + 1);
            y2 = y2.max(y + 1);
        }
    }
    if x1 < x2 && y1 < y2 {
        Some([x1, y1, x2, y2])
    } else {
        None
    }
}

fn alpha_composite(dst: &mut RgbaImage, src: &RgbaImage, ox: u32, oy: u32) {
    let (sw, sh) = src.dimensions();
    let (dw, dh) = dst.dimensions();
    for sy in 0..sh {
        let dy = oy + sy;
        if dy >= dh {
            break;
        }
        for sx in 0..sw {
            let dx = ox + sx;
            if dx >= dw {
                break;
            }
            let s = src.get_pixel(sx, sy).0;
            let sa = f32::from(s[3]) / 255.0;
            if sa == 0.0 {
                continue;
            }
            let d = dst.get_pixel(dx, dy).0;
            let da = f32::from(d[3]) / 255.0;
            let out_a = sa + da * (1.0 - sa);
            if out_a <= 0.0 {
                dst.put_pixel(dx, dy, Rgba([0, 0, 0, 0]));
                continue;
            }
            let blend = |sc: u8, dc: u8| -> u8 {
                let v = (f32::from(sc) * sa + f32::from(dc) * da * (1.0 - sa)) / out_a;
                v.round().clamp(0.0, 255.0) as u8
            };
            dst.put_pixel(
                dx,
                dy,
                Rgba([
                    blend(s[0], d[0]),
                    blend(s[1], d[1]),
                    blend(s[2], d[2]),
                    (out_a * 255.0).round().clamp(0.0, 255.0) as u8,
                ]),
            );
        }
    }
}

fn draw_logo(region: &mut RgbaImage, rect: [u32; 4], logo: &RgbaImage) {
    let [x1, y1, x2, y2] = rect;
    let rw = x2 - x1;
    let rh = y2 - y1;
    let cropped = image::imageops::crop_imm(region, x1, y1, rw, rh).to_image();
    let [bx1, by1, bx2, by2] = alpha_bbox(&cropped, 8).unwrap_or([0, 0, rw, rh]);

    let (lw, lh) = logo.dimensions();
    let scale = ((by2 - by1) as f64 / f64::from(lh))
        .min(f64::from(rw) / f64::from(lw))
        .min(f64::from(rh) / f64::from(lh));
    let sw = (f64::from(lw) * scale).round().max(1.0) as u32;
    let sh = (f64::from(lh) * scale).round().max(1.0) as u32;
    let fitted = image::imageops::resize(logo, sw, sh, FilterType::Lanczos3);

    let left = (x1 as i64 + (bx1 as i64 + bx2 as i64 - sw as i64) / 2)
        .max(x1 as i64)
        .min((x2 - sw) as i64) as u32;
    let top = (y1 as i64 + (by1 as i64 + by2 as i64 - sh as i64) / 2)
        .max(y1 as i64)
        .min((y2 - sh) as i64) as u32;

    for py in y1..y2 {
        for px in x1..x2 {
            region.put_pixel(px, py, Rgba([0, 0, 0, 0]));
        }
    }
    alpha_composite(region, &fitted, left, top);
}

fn patch_texture(
    data: &mut [u8],
    exp: &Export,
    cr2w: &Cr2w,
    rect: [u16; 4],
    logo: &RgbaImage,
) -> Result<(), LogoError> {
    let compression = exp
        .props
        .get("compression")
        .map(|b| cr2w.names[u16_le(b, 0) as usize].as_str())
        .unwrap_or("");
    let width = u32_le(
        exp.props
            .get("width")
            .ok_or_else(|| LogoError::Invalid("missing width".into()))?,
        0,
    );
    let height = u32_le(
        exp.props
            .get("height")
            .ok_or_else(|| LogoError::Invalid("missing height".into()))?,
        0,
    );

    let h = exp.props_end;
    let mips = u32_le(data, h + 4);
    let w = u32_le(data, h + 8);
    let th = u32_le(data, h + 12);
    let size = u32_le(data, h + 20) as usize;

    let bw = width.div_ceil(4) as usize;
    let bh = height.div_ceil(4) as usize;
    if compression != DXT5 || mips != 1 || (w, th) != (width, height) || size != bw * bh * 16 {
        return Err(LogoError::Invalid(format!(
            "unsupported logo texture {compression} {width}x{height} mips={mips}"
        )));
    }

    let pixels = exp.props_end + 28;
    let [x1, y1, x2, y2] = rect.map(u32::from);
    if !(x1 < x2 && x2 <= width && y1 < y2 && y2 <= height) {
        return Err(LogoError::Invalid(format!(
            "logo region {rect:?} outside the {width}x{height} texture"
        )));
    }

    let cx1 = (x1 / 4) as usize;
    let cy1 = (y1 / 4) as usize;
    let cx2 = x2.div_ceil(4) as usize;
    let cy2 = y2.div_ceil(4) as usize;
    let row_len = (cx2 - cx1) * 16;
    let rows: Vec<usize> = (cy1..cy2)
        .map(|by| pixels + (by * bw + cx1) * 16)
        .collect();
    let mut blocks = Vec::with_capacity(rows.len() * row_len);
    for &o in &rows {
        blocks.extend_from_slice(&data[o..o + row_len]);
    }

    let mut region = decode_dxt5(&blocks, ((cx2 - cx1) * 4) as u32, ((cy2 - cy1) * 4) as u32)?;
    draw_logo(
        &mut region,
        [
            x1 - (cx1 as u32) * 4,
            y1 - (cy1 as u32) * 4,
            x2 - (cx1 as u32) * 4,
            y2 - (cy1 as u32) * 4,
        ],
        logo,
    );
    let encoded = encode_dxt5(&region);
    if encoded.len() != blocks.len() {
        return Err(LogoError::Invalid(
            "re-encoded logo has a different size".into(),
        ));
    }
    for (i, &o) in rows.iter().enumerate() {
        data[o..o + row_len].copy_from_slice(&encoded[i * row_len..(i + 1) * row_len]);
    }
    Ok(())
}

pub fn load_logo(path: Option<&Path>) -> Result<RgbaImage, LogoError> {
    let default_path = logo_image();
    let p = path.unwrap_or(&default_path);
    let img = image::open(p)?.into_rgba8();
    let [x1, y1, x2, y2] =
        alpha_bbox(&img, 0).ok_or_else(|| LogoError::Invalid("logo image is empty".into()))?;
    Ok(image::imageops::crop_imm(&img, x1, y1, x2 - x1, y2 - y1).to_image())
}

pub fn patch_menu(data: &[u8], logo: &RgbaImage) -> Result<Vec<u8>, LogoError> {
    let cr2w = read_cr2w(data)?;
    let resource = cr2w
        .exports
        .iter()
        .find(|e| e.cls == "CSwfResource")
        .ok_or_else(|| LogoError::Invalid("no CSwfResource".into()))?;
    let swf = swf_body(&data[resource.props_end..resource.offset + resource.size])?;
    let regions = logo_regions(&swf)?;
    if regions.is_empty() {
        return Err(LogoError::Invalid("logo sprite not found".into()));
    }
    let textures: Vec<&Export> = cr2w
        .exports
        .iter()
        .filter(|e| e.cls == "CSwfTexture")
        .collect();

    let mut out = data.to_vec();
    let mut changed = HashSet::new();
    for (name, rect) in regions {
        let suffix = name.as_bytes();
        let exp = textures
            .iter()
            .find(|e| {
                e.props
                    .get("linkageName")
                    .is_some_and(|v| v.ends_with(suffix))
            })
            .ok_or_else(|| LogoError::Invalid(format!("texture {name} not found")))?;
        patch_texture(&mut out, exp, &cr2w, rect, logo)?;
        changed.insert(exp.index);
    }
    fix_crcs(&mut out, &cr2w, &changed);
    Ok(out)
}

pub fn logo_files(
    content0: &Path,
    progress: ProgressCallback<'_>,
) -> Result<Vec<BundleFile>, LogoError> {
    let logo = load_logo(None)?;
    let bundle_path = content0.join("bundles").join(GUI_BUNDLE);
    let found = iter_bundle(&bundle_path, |n, _| MENU_FILES.contains(&n))?;
    let mut files = Vec::with_capacity(found.len());
    for f in found {
        let short = f.path.rsplit('\\').next().unwrap_or(&f.path);
        progress(
            files.len() as f32 / MENU_FILES.len() as f32,
            &format!("ใส่โลโก้ภาษาไทย {short}..."),
        );
        let patched = patch_menu(&f.data, &logo)?;
        files.push(BundleFile {
            path: f.path,
            data: patched,
        });
    }
    let present: HashSet<&str> = files.iter().map(|f| f.path.as_str()).collect();
    let missing: Vec<&str> = MENU_FILES
        .iter()
        .copied()
        .filter(|m| !present.contains(*m))
        .collect();
    if !missing.is_empty() {
        return Err(LogoError::Invalid(format!(
            "menu files missing from {GUI_BUNDLE}: {}",
            missing.join(", ")
        )));
    }
    Ok(files)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn check_crcs(data: &[u8]) -> bool {
        let cr2w = read_cr2w(data).unwrap();
        let (off, count, crc) = cr2w.tables[4];
        let mut ok = crc32fast::hash(&data[off..off + count * 24]) == crc;
        for e in &cr2w.exports {
            let stored = u32_le(data, off + e.index * 24 + 20);
            ok &= stored == crc32fast::hash(&data[e.offset..e.offset + e.size]);
        }
        let mut head = data[..HEADER_SIZE].to_vec();
        head[32..36].copy_from_slice(&HEADER_CRC_SEED.to_le_bytes());
        ok && crc32fast::hash(&head) == u32_le(data, 32)
    }

    #[test]
    fn dxt5_encode_decode_roundtrips_alpha_and_color() {
        let mut img = RgbaImage::new(8, 8);
        for y in 0..8 {
            for x in 0..8 {
                let a = if (x + y) % 2 == 0 { 255 } else { 40 };
                img.put_pixel(x, y, Rgba([210, 160, 48, a]));
            }
        }
        let blocks = encode_dxt5(&img);
        assert_eq!(blocks.len(), 2 * 2 * 16);
        let back = decode_dxt5(&blocks, 8, 8).unwrap();
        for (a, b) in img.pixels().zip(back.pixels()) {
            assert!((i32::from(a[3]) - i32::from(b[3])).abs() <= 16);
            assert!((i32::from(a[0]) - i32::from(b[0])).abs() <= 16);
        }
    }

    #[test]
    fn bundled_thai_logo_loads_cleanly() {
        if !logo_available() {
            return;
        }
        let logo = load_logo(None).unwrap();
        assert!(logo.width() > 50 && logo.height() > 20);
    }

    #[test]
    fn logo_unavailable_when_asset_removed() {
        assert!(!logo_available());
    }

    #[test]
    fn real_game_logo_files_patch_and_keep_size_and_crcs() {
        if !logo_available() {
            return;
        }
        let content0 = Path::new(r"C:\Program Files (x86)\Steam\steamapps\common\The Witcher 3\content\content0");
        if !content0.join("bundles").join(GUI_BUNDLE).is_file() {
            return;
        }
        let orig = iter_bundle(&content0.join("bundles").join(GUI_BUNDLE), |n, _| {
            MENU_FILES.contains(&n)
        })
        .unwrap();
        let patched = logo_files(content0, &crate::progress::noop).unwrap();
        assert_eq!(patched.len(), MENU_FILES.len());
        for p in &patched {
            let o = orig.iter().find(|x| x.path == p.path).unwrap();
            assert_eq!(p.data.len(), o.data.len());
            assert!(check_crcs(&p.data), "CR2W CRC invalid for {}", p.path);
        }
    }
}
