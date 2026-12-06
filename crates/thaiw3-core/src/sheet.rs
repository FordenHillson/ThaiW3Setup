//! Download, parse, and cache the community Thai translation sheets.

use std::collections::HashMap;
use std::fs::{self, File};
use std::io::{Read, Write};
use std::path::Path;
use std::sync::OnceLock;
use std::time::{SystemTime, UNIX_EPOCH};

use chrono::{Local, TimeZone};
use flate2::read::GzDecoder;
use flate2::write::GzEncoder;
use flate2::Compression;
use regex::Regex;
use serde::{Deserialize, Serialize};
use thiserror::Error;

use crate::net;
use crate::paths::{assets_dir, cache_dir};
use crate::progress::{scaled, ProgressCallback};
use crate::rich_color::{ColorWorkbook, SheetRef};

pub const EXPORT_URL_TEMPLATE: &str =
    "https://docs.google.com/spreadsheets/d/{id}/export?format=xlsx";
pub const USER_AGENT: &str = "ThaiW3Setup (+https://github.com/)";

pub const SOURCES: &[(&str, &[&str])] = &[
    ("1lwoUZkMQcFwl_nlzV7UG9qxij6CMc5YuJOSsMuK3ZH8", &["v3", "v4"]),
    ("1YZvH6sd3XjPcLmz5nlRVkHd2Wm1psU1KthHtwSeG3t4", &["NextGen"]),
];

pub const TEXT_SOURCES: &[&str] = &["1Ar5MVSc4Mdr7YAFssOmTJcJ9IyHrtxUZxt649-DhnA4"];

pub const CACHE_NAME: &str = "translations.json.gz";
pub const CACHE_FORMAT: u32 = 3;
pub const CACHE_MAX_AGE: f64 = 24.0 * 3600.0;

#[derive(Debug, Error)]
pub enum SheetError {
    #[error("{0}")]
    Invalid(String),
    #[error("Network error: {0}")]
    Net(#[from] net::NetError),
    #[error("XLSX error: {0}")]
    RichColor(#[from] crate::rich_color::RichColorError),
    #[error("JSON error: {0}")]
    Json(#[from] serde_json::Error),
    #[error("I/O error: {0}")]
    Io(#[from] std::io::Error),
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct SheetOriginMeta {
    pub sheet_id: String,
    pub tab: String,
    pub gid: Option<u64>,
    pub col: String,
    pub label: String,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct CellOrigin {
    pub sheet_id: String,
    pub tab: String,
    pub gid: Option<u64>,
    pub col: String,
    pub row: u32,
    pub label: String,
}

impl CellOrigin {
    pub fn cell_ref(&self) -> String {
        format!("{}{}", self.col, self.row)
    }

    pub fn url(&self) -> String {
        let gid = self.gid.unwrap_or(0);
        format!(
            "https://docs.google.com/spreadsheets/d/{}/edit#gid={gid}&range={}{}",
            self.sheet_id, self.col, self.row
        )
    }
}

pub fn col_letter(zero_based_col: usize) -> String {
    let mut n = zero_based_col;
    let mut chars = Vec::new();
    loop {
        chars.push((b'A' + (n % 26) as u8) as char);
        if n < 26 {
            break;
        }
        n = n / 26 - 1;
    }
    chars.into_iter().rev().collect()
}

pub fn known_gid(sheet_id: &str, tab: &str) -> Option<u64> {
    match sheet_id {
        "1lwoUZkMQcFwl_nlzV7UG9qxij6CMc5YuJOSsMuK3ZH8" => match tab {
            "มารยาทในการใช้งาน" => Some(1389893704),
            "v3" => Some(1385213958),
            "v4" => Some(1810691290),
            _ => None,
        },
        "1YZvH6sd3XjPcLmz5nlRVkHd2Wm1psU1KthHtwSeG3t4" => match tab {
            "NextGen" => Some(0),
            "อ่านก่อน" => Some(1641207163),
            _ => None,
        },
        "1Ar5MVSc4Mdr7YAFssOmTJcJ9IyHrtxUZxt649-DhnA4" => match tab {
            "Enhanced Edition" => Some(728961347),
            "Copy of Enhanced Edition" => Some(217953012),
            "DLC/bob/content" => Some(413120797),
            "Cinematics ALL" => Some(932138250),
            "DLC/EP1/content" => Some(1179616191),
            "content0" => Some(0),
            "content1" => Some(620097520),
            "content2" => Some(479699278),
            "DLCall" => Some(2074233118),
            "DLC5" => Some(1255254844),
            "DLC1" => Some(574399365),
            "DLC14" => Some(2135686778),
            "content3" => Some(1117306051),
            "content4" => Some(1912986174),
            "content5" => Some(1116945576),
            "content6" => Some(2044276672),
            "content7" => Some(1800597263),
            "content8" => Some(1081184851),
            "content9" => Some(918866903),
            "content10" => Some(563728786),
            "content11" => Some(1248114108),
            "content12" => Some(392764821),
            "Missing ข้อความตกหล่น" => Some(1955566000),
            "Sheet54" => Some(1905830695),
            "Sheet56" => Some(843600253),
            _ => None,
        },
        _ => None,
    }
}

pub fn fetch_sheet_gids(sheet_id: &str) -> HashMap<String, u64> {
    static TAB_RE: OnceLock<Regex> = OnceLock::new();
    let re = TAB_RE.get_or_init(|| {
        Regex::new(r#"name:\s*"([^"]+)",\s*pageUrl:\s*"[^"]*gid=(\d+)""#).unwrap()
    });
    let url = format!("https://docs.google.com/spreadsheets/d/{sheet_id}/htmlview");
    let Ok(bytes) = net::get_bytes(&url, USER_AGENT, 15) else {
        return HashMap::new();
    };
    let html = String::from_utf8_lossy(&bytes);
    let mut map = HashMap::new();
    for cap in re.captures_iter(&html) {
        let name = cap[1].replace("\\/", "/");
        if let Ok(gid) = cap[2].parse::<u64>() {
            map.insert(name, gid);
        }
    }
    map
}

#[derive(Debug, Clone, Default)]
pub struct Translations {
    pub thai: HashMap<u32, String>,
    pub by_text: HashMap<String, String>,
    pub source: String,
    pub fetched_at: f64,
    pub origin_sheets: Vec<SheetOriginMeta>,
    pub id_origins: HashMap<u32, (u16, u32)>,
    pub text_origins: HashMap<String, (u16, u32)>,
}

impl Translations {
    pub fn age_text(&self) -> String {
        let secs = self.fetched_at as i64;
        Local
            .timestamp_opt(secs, 0)
            .single()
            .map(|dt| dt.format("%d/%m/%Y %H:%M").to_string())
            .unwrap_or_default()
    }

    fn build_origin(&self, idx: u16, row: u32) -> Option<CellOrigin> {
        let meta = self.origin_sheets.get(idx as usize)?;
        Some(CellOrigin {
            sheet_id: meta.sheet_id.clone(),
            tab: meta.tab.clone(),
            gid: meta.gid,
            col: meta.col.clone(),
            row,
            label: meta.label.clone(),
        })
    }

    pub fn origin_for_id(&self, sid: u32) -> Option<CellOrigin> {
        let &(idx, row) = self.id_origins.get(&sid)?;
        self.build_origin(idx, row)
    }

    pub fn origin_for_text(&self, en_text: &str) -> Option<CellOrigin> {
        let norm = normalize(en_text);
        if norm.is_empty() {
            return None;
        }
        let &(idx, row) = self.text_origins.get(&norm)?;
        self.build_origin(idx, row)
    }

    pub fn origin_for(&self, sid: u32, en_text: &str) -> Option<CellOrigin> {
        if self.thai.get(&sid).is_some_and(|s| !s.is_empty()) {
            return self.origin_for_id(sid);
        }
        if !en_text.trim().is_empty() {
            let norm = normalize(en_text);
            if self.by_text.get(&norm).is_some_and(|s| !s.is_empty()) {
                return self.origin_for_text(en_text);
            }
        }
        self.origin_for_id(sid)
    }
}

pub fn normalize(text: &str) -> String {
    text.split_whitespace().collect::<Vec<_>>().join(" ")
}

pub fn parse_xlsx(data: Vec<u8>, sheets: &[&str]) -> Result<HashMap<u32, String>, SheetError> {
    let (map, _, _) = parse_xlsx_with_origins(data, "", sheets, &HashMap::new(), 0)?;
    Ok(map)
}

pub fn parse_xlsx_with_origins(
    data: Vec<u8>,
    sheet_id: &str,
    sheets: &[&str],
    gids: &HashMap<String, u64>,
    base_meta_idx: u16,
) -> Result<(HashMap<u32, String>, Vec<SheetOriginMeta>, HashMap<u32, (u16, u32)>), SheetError> {
    let mut wb = ColorWorkbook::from_bytes(data)?;
    let existing: Vec<String> = wb.sheetnames().into_iter().map(str::to_string).collect();
    let mut out = HashMap::new();
    let mut metas = Vec::new();
    let mut origins: HashMap<u32, (u16, u32)> = HashMap::new();

    for &name in sheets {
        if !existing.iter().any(|s| s == name) {
            tracing::warn!(sheet = name, "sheet not found");
            continue;
        }
        let meta_idx = base_meta_idx + metas.len() as u16;
        let gid = gids.get(name).copied().or_else(|| known_gid(sheet_id, name));
        metas.push(SheetOriginMeta {
            sheet_id: sheet_id.to_string(),
            tab: name.to_string(),
            gid,
            col: "E".to_string(),
            label: name.to_string(),
        });

        for (row_num, row) in wb.rows(SheetRef::Name(name), 3, Some(5), true)? {
            let Some(c0) = row.get(&0) else {
                continue;
            };
            let Ok(sid) = c0.text.trim().parse::<u32>() else {
                continue;
            };
            let c4 = row.get(&4);
            let has_thai = c4.is_some_and(|c| !c.text.trim().is_empty());
            if has_thai {
                out.insert(sid, c4.unwrap().tagged.clone());
                origins.insert(sid, (meta_idx, row_num as u32));
            } else {
                origins.entry(sid).or_insert((meta_idx, row_num as u32));
            }
        }
    }
    Ok((out, metas, origins))
}

pub fn parse_text_xlsx(data: Vec<u8>) -> Result<HashMap<String, String>, SheetError> {
    let (map, _, _) = parse_text_xlsx_with_origins(data, "", &HashMap::new(), 0)?;
    Ok(map)
}

pub fn parse_text_xlsx_with_origins(
    data: Vec<u8>,
    sheet_id: &str,
    gids: &HashMap<String, u64>,
    base_meta_idx: u16,
) -> Result<(HashMap<String, String>, Vec<SheetOriginMeta>, HashMap<String, (u16, u32)>), SheetError> {
    let mut wb = ColorWorkbook::from_bytes(data)?;
    let sheet_names: Vec<String> = wb.sheetnames().into_iter().map(str::to_string).collect();
    let count = sheet_names.len();
    let mut metas = Vec::new();
    // Insertion-ordered counter per English line so tie-breaking matches Python collections.Counter.
    let mut votes: HashMap<String, Vec<(String, usize, u16, u32)>> = HashMap::new();

    for sheet_idx in 1..count {
        let tab_name = sheet_names[sheet_idx].clone();
        let meta_idx = base_meta_idx + metas.len() as u16;
        let gid = gids
            .get(&tab_name)
            .copied()
            .or_else(|| known_gid(sheet_id, &tab_name));
        metas.push(SheetOriginMeta {
            sheet_id: sheet_id.to_string(),
            tab: tab_name.clone(),
            gid,
            col: "C".to_string(),
            label: tab_name,
        });

        for (row_num, row) in wb.rows(SheetRef::Index(sheet_idx), 5, Some(3), false)? {
            let (Some(c0), Some(c2)) = (row.get(&0), row.get(&2)) else {
                continue;
            };
            let english = normalize(&c0.text);
            let thai = c2.tagged.trim().to_string();
            if !english.is_empty() && !thai.is_empty() {
                let list = votes.entry(english).or_default();
                if let Some(entry) = list.iter_mut().find(|(t, _, _, _)| t == &thai) {
                    entry.1 += 1;
                } else {
                    list.push((thai, 1, meta_idx, row_num as u32));
                }
            }
        }
    }

    let mut out = HashMap::with_capacity(votes.len());
    let mut text_origins = HashMap::with_capacity(votes.len());
    for (en, list) in votes {
        if let Some((best, _, meta_idx, row_num)) = list.into_iter().max_by_key(|(_, n, _, _)| *n) {
            out.insert(en.clone(), best);
            text_origins.insert(en, (meta_idx, row_num));
        }
    }
    Ok((out, metas, text_origins))
}

pub(crate) fn download_sheet_xlsx(
    sheet_id: &str,
    progress: ProgressCallback<'_>,
) -> Result<Vec<u8>, SheetError> {
    let url = EXPORT_URL_TEMPLATE.replace("{id}", sheet_id);
    progress(0.3, "กำลังดาวน์โหลดคำแปล...");
    let bytes = net::get_bytes(&url, USER_AGENT, 120)?;
    progress(
        1.0,
        &format!("กำลังดาวน์โหลดคำแปล {} KB", bytes.len() / 1024),
    );
    Ok(bytes)
}

pub struct OnlineFetchResult {
    pub thai: HashMap<u32, String>,
    pub by_text: HashMap<String, String>,
    pub origin_sheets: Vec<SheetOriginMeta>,
    pub id_origins: HashMap<u32, (u16, u32)>,
    pub text_origins: HashMap<String, (u16, u32)>,
}

pub fn fetch_online(
    progress: ProgressCallback<'_>,
) -> Result<(HashMap<u32, String>, HashMap<String, String>), SheetError> {
    let res = fetch_online_with_origins(progress)?;
    Ok((res.thai, res.by_text))
}

pub fn fetch_online_with_origins(
    progress: ProgressCallback<'_>,
) -> Result<OnlineFetchResult, SheetError> {
    enum Job<'a> {
        Ids(&'a str, &'a [&'a str]),
        Text(&'a str),
    }
    let mut jobs = Vec::new();
    for &(id, tabs) in SOURCES {
        jobs.push(Job::Ids(id, tabs));
    }
    for &id in TEXT_SOURCES {
        jobs.push(Job::Text(id));
    }

    let mut merged = HashMap::new();
    let mut by_text = HashMap::new();
    let mut origin_sheets = Vec::new();
    let mut id_origins = HashMap::new();
    let mut text_origins = HashMap::new();
    let step = 1.0 / jobs.len() as f32;

    for (i, job) in jobs.iter().enumerate() {
        let p = scaled(progress, i as f32 * step, (i as f32 + 0.7) * step);
        match *job {
            Job::Ids(id, tabs) => {
                let data = download_sheet_xlsx(id, &p)?;
                progress((i as f32 + 0.75) * step, "กำลังอ่านไฟล์คำแปล...");
                let gids = fetch_sheet_gids(id);
                let base_idx = origin_sheets.len() as u16;
                let (part, metas, part_origins) =
                    parse_xlsx_with_origins(data, id, tabs, &gids, base_idx)?;
                origin_sheets.extend(metas);
                merged.extend(part);
                id_origins.extend(part_origins);
            }
            Job::Text(id) => {
                let data = download_sheet_xlsx(id, &p)?;
                progress((i as f32 + 0.75) * step, "กำลังอ่านไฟล์คำแปล...");
                let gids = fetch_sheet_gids(id);
                let base_idx = origin_sheets.len() as u16;
                let (part, metas, part_origins) =
                    parse_text_xlsx_with_origins(data, id, &gids, base_idx)?;
                origin_sheets.extend(metas);
                by_text.extend(part);
                text_origins.extend(part_origins);
            }
        }
    }
    Ok(OnlineFetchResult {
        thai: merged,
        by_text,
        origin_sheets,
        id_origins,
        text_origins,
    })
}

#[derive(Serialize, Deserialize)]
struct CachePayload {
    format: u32,
    #[serde(default)]
    fetched_at: f64,
    strings: HashMap<String, String>,
    text: HashMap<String, String>,
    #[serde(default)]
    origin_sheets: Vec<SheetOriginMeta>,
    #[serde(default)]
    id_origins: HashMap<String, (u16, u32)>,
    #[serde(default)]
    text_origins: HashMap<String, (u16, u32)>,
}

pub fn save_json(
    path: &Path,
    thai: &HashMap<u32, String>,
    by_text: &HashMap<String, String>,
    fetched_at: f64,
) -> Result<(), SheetError> {
    save_json_with_origins(path, thai, by_text, fetched_at, &[], &HashMap::new(), &HashMap::new())
}

pub fn save_json_with_origins(
    path: &Path,
    thai: &HashMap<u32, String>,
    by_text: &HashMap<String, String>,
    fetched_at: f64,
    origin_sheets: &[SheetOriginMeta],
    id_origins: &HashMap<u32, (u16, u32)>,
    text_origins: &HashMap<String, (u16, u32)>,
) -> Result<(), SheetError> {
    if let Some(parent) = path.parent() {
        fs::create_dir_all(parent)?;
    }
    let strings: HashMap<String, String> = thai
        .iter()
        .map(|(k, v)| (k.to_string(), v.clone()))
        .collect();
    let id_origins_ser: HashMap<String, (u16, u32)> = id_origins
        .iter()
        .map(|(k, v)| (k.to_string(), *v))
        .collect();
    let payload = CachePayload {
        format: CACHE_FORMAT,
        fetched_at,
        strings,
        text: by_text.clone(),
        origin_sheets: origin_sheets.to_vec(),
        id_origins: id_origins_ser,
        text_origins: text_origins.clone(),
    };
    let json = serde_json::to_vec(&payload)?;
    let f = File::create(path)?;
    let mut gz = GzEncoder::new(f, Compression::default());
    gz.write_all(&json)?;
    gz.finish()?;
    Ok(())
}

pub fn load_json(
    path: &Path,
) -> Result<(HashMap<u32, String>, HashMap<String, String>, f64), SheetError> {
    let loaded = load_json_with_origins(path)?;
    Ok((loaded.thai, loaded.by_text, loaded.fetched_at))
}

fn load_json_with_origins(path: &Path) -> Result<Translations, SheetError> {
    let f = File::open(path)?;
    let mut gz = GzDecoder::new(f);
    let mut raw = Vec::new();
    gz.read_to_end(&mut raw)?;
    let payload: CachePayload = serde_json::from_slice(&raw)?;
    if payload.format != CACHE_FORMAT {
        return Err(SheetError::Invalid(format!(
            "old cache format in {}",
            path.display()
        )));
    }
    let mut strings = HashMap::with_capacity(payload.strings.len());
    for (k, v) in payload.strings {
        let sid = k
            .parse::<u32>()
            .map_err(|_| SheetError::Invalid(format!("invalid string id key {k}")))?;
        strings.insert(sid, v);
    }
    let mut id_origins = HashMap::with_capacity(payload.id_origins.len());
    for (k, v) in payload.id_origins {
        if let Ok(sid) = k.parse::<u32>() {
            id_origins.insert(sid, v);
        }
    }
    Ok(Translations {
        thai: strings,
        by_text: payload.text,
        source: String::new(),
        fetched_at: payload.fetched_at,
        origin_sheets: payload.origin_sheets,
        id_origins,
        text_origins: payload.text_origins,
    })
}

pub(crate) fn now_secs() -> f64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_secs_f64())
        .unwrap_or(0.0)
}

pub fn get_translations(
    force_download: bool,
    allow_online: bool,
    progress: ProgressCallback<'_>,
) -> Result<Translations, SheetError> {
    get_translations_with_origins(force_download, allow_online, false, progress)
}

pub fn get_translations_for_search(
    force_download: bool,
    allow_online: bool,
    progress: ProgressCallback<'_>,
) -> Result<Translations, SheetError> {
    get_translations_with_origins(force_download, allow_online, true, progress)
}

fn get_translations_with_origins(
    force_download: bool,
    allow_online: bool,
    require_origins: bool,
    progress: ProgressCallback<'_>,
) -> Result<Translations, SheetError> {
    let cache = cache_dir().join(CACHE_NAME);
    if cache.is_file() && !force_download {
        match load_json_with_origins(&cache) {
            Ok(mut tr) => {
                let origins_ok = !require_origins || !tr.id_origins.is_empty();
                let fresh = now_secs() - tr.fetched_at < CACHE_MAX_AGE;
                if (fresh && origins_ok) || !allow_online {
                    tr.source = "คำแปลที่เก็บไว้ในเครื่อง".into();
                    return Ok(tr);
                }
            }
            Err(err) => tracing::warn!(%err, "cache unreadable"),
        }
    }

    if allow_online {
        match fetch_online_with_origins(progress) {
            Ok(res) => {
                let ts = now_secs();
                if let Err(err) = save_json_with_origins(
                    &cache,
                    &res.thai,
                    &res.by_text,
                    ts,
                    &res.origin_sheets,
                    &res.id_origins,
                    &res.text_origins,
                ) {
                    tracing::warn!(%err, "failed to save translations cache");
                }
                return Ok(Translations {
                    thai: res.thai,
                    by_text: res.by_text,
                    source: "Google Sheet (ล่าสุด)".into(),
                    fetched_at: ts,
                    origin_sheets: res.origin_sheets,
                    id_origins: res.id_origins,
                    text_origins: res.text_origins,
                });
            }
            Err(err) => tracing::warn!(%err, "online download failed"),
        }
    }

    for (path, label) in [
        (cache, "คำแปลในเครื่อง (ออฟไลน์)"),
        (
            assets_dir().join(CACHE_NAME),
            "คำแปลที่มากับโปรแกรม (ออฟไลน์)",
        ),
    ] {
        if path.is_file() {
            match load_json_with_origins(&path) {
                Ok(mut tr) => {
                    tr.source = label.into();
                    return Ok(tr);
                }
                Err(err) => tracing::warn!(?path, %err, "fallback unreadable"),
            }
        }
    }

    Err(SheetError::Invalid(
        "ดาวน์โหลดคำแปลไม่สำเร็จ และไม่พบคำแปลสำรองในโปรแกรม".into(),
    ))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn bundled_translations_snapshot_loads() {
        let snap = assets_dir().join(CACHE_NAME);
        let (thai, by_text, ts) = load_json(&snap).unwrap();
        assert!(thai.len() > 50_000);
        assert!(!by_text.is_empty());
        assert!(ts > 0.0);
        assert_eq!(normalize("  Hello \n\t world  "), "Hello world");
    }

    #[test]
    fn col_letter_and_cell_origin_url_format_correctly() {
        assert_eq!(col_letter(0), "A");
        assert_eq!(col_letter(2), "C");
        assert_eq!(col_letter(4), "E");
        assert_eq!(col_letter(25), "Z");
        assert_eq!(col_letter(26), "AA");

        let origin = CellOrigin {
            sheet_id: "1lwoUZkMQcFwl_nlzV7UG9qxij6CMc5YuJOSsMuK3ZH8".into(),
            tab: "v4".into(),
            gid: Some(1810691290),
            col: "E".into(),
            row: 1042,
            label: "v4".into(),
        };
        assert_eq!(origin.cell_ref(), "E1042");
        assert_eq!(
            origin.url(),
            "https://docs.google.com/spreadsheets/d/1lwoUZkMQcFwl_nlzV7UG9qxij6CMc5YuJOSsMuK3ZH8/edit#gid=1810691290&range=E1042"
        );
    }
}
