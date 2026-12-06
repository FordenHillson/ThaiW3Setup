//! Merge the Thai translation into the game's strings and produce `.w3strings` files.

use std::collections::{HashMap, HashSet};
use std::path::PathBuf;
use std::sync::OnceLock;

use rayon::prelude::*;
use regex::{Captures, Regex};
use thiserror::Error;

use crate::custom::Overrides;
use crate::game_detect::GameInfo;
use crate::options::{InstallOptions, MODE_DOUBLE, SLOT_TR};
use crate::progress::ProgressCallback;
use crate::sheet::normalize;
use crate::thai_wrap::{load_words, thai_run_re, ThaiWrapper};
use crate::w3strings::{W3Strings, VERSION_UTF16, VERSION_UTF8};

pub const LANGUAGE_NAME_ID: u32 = 1_084_967;
pub const THAI_LABEL: &str = "ไทย (Thai)";
pub const NBSP: char = '\u{00a0}';

#[derive(Debug, Error)]
pub enum TextBuilderError {
    #[error("{0}")]
    Invalid(String),
    #[error("Word list error: {0}")]
    Wrap(#[from] crate::thai_wrap::WrapError),
    #[error("w3strings error: {0}")]
    W3Strings(#[from] crate::w3strings::W3StringsError),
}

pub struct TextResult {
    pub files: HashMap<String, Vec<u8>>,
    pub total: usize,
    pub translated: usize,
    pub skipped: Vec<PathBuf>,
}

impl TextResult {
    pub fn percent(&self) -> f64 {
        if self.total == 0 {
            0.0
        } else {
            100.0 * self.translated as f64 / self.total as f64
        }
    }
}

fn is_thai_mark(c: char) -> bool {
    matches!(
        c,
        '\u{0e31}'
            | '\u{0e34}'
            | '\u{0e35}'
            | '\u{0e36}'
            | '\u{0e37}'
            | '\u{0e38}'
            | '\u{0e39}'
            | '\u{0e3a}'
            | '\u{0e47}'
            | '\u{0e48}'
            | '\u{0e49}'
            | '\u{0e4a}'
            | '\u{0e4b}'
            | '\u{0e4c}'
            | '\u{0e4d}'
            | '\u{0e4e}'
    )
}

pub fn guard_trailing_mark(text: &str) -> String {
    if text.chars().last().is_some_and(is_thai_mark) {
        let mut s = String::with_capacity(text.len() + 2);
        s.push_str(text);
        s.push(NBSP);
        s
    } else {
        text.to_string()
    }
}

fn multiline_re() -> &'static Regex {
    static RE: OnceLock<Regex> = OnceLock::new();
    RE.get_or_init(|| Regex::new(r"(?i)<\s*br\s*/?\s*>").unwrap())
}

fn replace_no_double_brackets<F>(input: &str, re: &Regex, check_before: bool, check_after: bool, mut repl: F) -> String
where
    F: FnMut(&Captures<'_>) -> Option<String>,
{
    let mut out = String::with_capacity(input.len());
    let mut last = 0usize;
    let bytes = input.as_bytes();
    for cap in re.captures_iter(input) {
        let m = cap.get(0).unwrap();
        let start = m.start();
        let end = m.end();
        if start < last {
            continue;
        }
        if check_before && start > 0 && bytes[start - 1] == b'<' {
            continue;
        }
        if check_after && end < bytes.len() && bytes[end] == b'>' {
            continue;
        }
        if let Some(replacement) = repl(&cap) {
            out.push_str(&input[last..start]);
            out.push_str(&replacement);
            last = end;
        }
    }
    out.push_str(&input[last..]);
    out
}

pub fn repair_tags(thai: &str, english: &str) -> String {
    static RE_OPEN: OnceLock<Regex> = OnceLock::new();
    static RE_CLOSE: OnceLock<Regex> = OnceLock::new();
    static RE_MISS_OPEN: OnceLock<Regex> = OnceLock::new();
    static RE_MISS_CLOSE: OnceLock<Regex> = OnceLock::new();
    static RE_HTML_CLOSE: OnceLock<Regex> = OnceLock::new();
    static RE_HTML_ITALIC: OnceLock<Regex> = OnceLock::new();
    static RE_HTML_BOLD: OnceLock<Regex> = OnceLock::new();
    static RE_HTML_BR: OnceLock<Regex> = OnceLock::new();
    static RE_HEX_COLOR: OnceLock<Regex> = OnceLock::new();
    static RE_W3_TAG: OnceLock<Regex> = OnceLock::new();
    static RE_W3_TAG_STRIP: OnceLock<Regex> = OnceLock::new();
    static RE_SINGLE_CAND: OnceLock<Regex> = OnceLock::new();

    if thai.is_empty() {
        return String::new();
    }

    let re_open = RE_OPEN.get_or_init(|| Regex::new(r"<\s*<").unwrap());
    let re_close = RE_CLOSE.get_or_init(|| Regex::new(r">\s*>").unwrap());
    let re_miss_open = RE_MISS_OPEN.get_or_init(|| Regex::new(r"<([a-zA-Z0-9_]+)>>").unwrap());
    let re_miss_close = RE_MISS_CLOSE.get_or_init(|| Regex::new(r"<<([a-zA-Z0-9_]+)>").unwrap());
    let re_html_close = RE_HTML_CLOSE.get_or_init(|| Regex::new(r"<\s*/\s*([a-zA-Z]+)\s*>").unwrap());
    let re_html_italic = RE_HTML_ITALIC.get_or_init(|| Regex::new(r"<\s*i\s*>").unwrap());
    let re_html_bold = RE_HTML_BOLD.get_or_init(|| Regex::new(r"<\s*b\s*>").unwrap());
    let re_html_br = RE_HTML_BR.get_or_init(|| Regex::new(r"(?i)<\s*br\s*/?\s*>").unwrap());
    let re_hex_color = RE_HEX_COLOR
        .get_or_init(|| Regex::new(r#"(?i)<\s*[a-zA-Z_]+[^>]*?#\s*([0-9a-fA-F]{6})\s*["']*\s*>"#).unwrap());
    let re_w3_tag = RE_W3_TAG.get_or_init(|| Regex::new(r"<<[^>]+>>").unwrap());
    let re_w3_strip = RE_W3_TAG_STRIP.get_or_init(|| Regex::new(r"<<\s*([^>]+?)\s*>>").unwrap());
    let re_single_cand = RE_SINGLE_CAND.get_or_init(|| Regex::new(r"<([a-zA-Z0-9_, ]+)>").unwrap());

    // 1. Normalize malformed bracket spaces and missing single brackets.
    let mut text = re_open.replace_all(thai, "<<").into_owned();
    text = re_close.replace_all(&text, ">>").into_owned();
    text = replace_no_double_brackets(&text, re_miss_open, true, false, |c| {
        Some(format!("<<{}>>", &c[1]))
    });
    text = replace_no_double_brackets(&text, re_miss_close, false, true, |c| {
        Some(format!("<<{}>>", &c[1]))
    });

    // 2. Normalize HTML tags.
    text = re_html_close
        .replace_all(&text, |c: &Captures<'_>| format!("</{}>", c[1].to_lowercase()))
        .into_owned();
    text = re_html_italic.replace_all(&text, "<i>").into_owned();
    text = re_html_bold.replace_all(&text, "<b>").into_owned();
    text = re_html_br.replace_all(&text, "<br>").into_owned();
    text = re_hex_color
        .replace_all(&text, |c: &Captures<'_>| format!("<font color=\"#{}\">", &c[1]))
        .into_owned();

    // 3. Witcher 3 icon / action tags <<...>>.
    let en_tags: Vec<&str> = if english.is_empty() {
        Vec::new()
    } else {
        re_w3_tag.find_iter(english).map(|m| m.as_str()).collect()
    };

    if !en_tags.is_empty() {
        let mut en_tag_names: HashMap<String, String> = HashMap::new();
        for &t in &en_tags {
            let inner = t[2..t.len() - 2].trim();
            en_tag_names.insert(inner.to_lowercase(), inner.to_string());
        }
        text = replace_no_double_brackets(&text, re_single_cand, true, true, |c| {
            let name = c[1].trim();
            en_tag_names
                .get(&name.to_lowercase())
                .map(|canon| format!("<<{canon}>>"))
        });
    }

    let th_count = re_w3_tag.find_iter(&text).count();
    if !en_tags.is_empty() && th_count == en_tags.len() {
        let mut idx = 0usize;
        text = re_w3_tag
            .replace_all(&text, |_: &Captures<'_>| {
                let s = en_tags[idx];
                idx += 1;
                s
            })
            .into_owned();
    } else {
        text = re_w3_strip.replace_all(&text, "<<$1>>").into_owned();
    }

    text
}

pub fn load_merged(
    game: &GameInfo,
    language: &str,
    skipped: &mut Vec<PathBuf>,
) -> Option<W3Strings> {
    let mut merged: Option<W3Strings> = None;
    for path in game.strings_files(language) {
        match W3Strings::load(&path, Some(language)) {
            Ok(w) => {
                if let Some(ref mut m) = merged {
                    m.strings.extend(w.strings);
                    m.keys.extend(w.keys);
                    m.version = m.version.max(w.version);
                } else {
                    merged = Some(w);
                }
            }
            Err(err) => {
                tracing::warn!(?path, %err, "skip unreadable w3strings");
                skipped.push(path);
            }
        }
    }
    merged
}

pub fn combine(thai: &str, english: &str, thai_first: bool) -> String {
    let en = english.trim();
    if en.is_empty() || thai.trim() == en || thai.starts_with(&format!("{en} (")) {
        return thai.to_string();
    }
    let (mut first, second) = if thai_first {
        (thai.to_string(), english)
    } else {
        (english.to_string(), thai)
    };
    first = first.replace("  [", " [");
    let ml = multiline_re();
    if ml.is_match(thai) || ml.is_match(english) {
        format!("{first}<br><br>[{second}]")
    } else {
        format!("{first}  [{second}]")
    }
}

pub fn thai_for<'a>(
    sid: u32,
    en_text: &'a str,
    thai: &'a HashMap<u32, String>,
    by_text: Option<&'a HashMap<String, String>>,
    overrides: &'a Overrides,
) -> Option<&'a str> {
    if overrides.keep_english.contains(&sid) {
        return if en_text.is_empty() {
            None
        } else {
            Some(en_text)
        };
    }
    if let Some(v) = overrides.strings.get(&sid).filter(|s| !s.is_empty()) {
        return Some(v.as_str());
    }
    if let Some(v) = thai.get(&sid).filter(|s| !s.is_empty()) {
        return Some(v.as_str());
    }
    if let Some(bt) = by_text {
        if !en_text.trim().is_empty() {
            let norm = normalize(en_text);
            if let Some(v) = bt.get(&norm).filter(|s| !s.is_empty()) {
                return Some(v.as_str());
            }
        }
    }
    None
}

pub fn untranslated(
    game: &GameInfo,
    thai: &HashMap<u32, String>,
    by_text: Option<&HashMap<String, String>>,
    overrides: &Overrides,
) -> Result<HashMap<u32, String>, TextBuilderError> {
    let mut skipped = Vec::new();
    let english = load_merged(game, "en", &mut skipped)
        .ok_or_else(|| TextBuilderError::Invalid("en.w3strings not found".into()))?;
    let out = english
        .strings
        .iter()
        .filter(|(&sid, text)| {
            !text.trim().is_empty() && thai_for(sid, text, thai, by_text, overrides).is_none()
        })
        .map(|(&sid, text)| (sid, text.clone()))
        .collect();
    Ok(out)
}

pub fn coverage(
    game: &GameInfo,
    thai: &HashMap<u32, String>,
    by_text: Option<&HashMap<String, String>>,
    overrides: &Overrides,
) -> Result<(usize, usize), TextBuilderError> {
    let mut skipped = Vec::new();
    let english = load_merged(game, "en", &mut skipped)
        .ok_or_else(|| TextBuilderError::Invalid("en.w3strings not found".into()))?;
    let translated = english
        .strings
        .iter()
        .filter(|(&sid, text)| {
            overrides.counted(sid, thai_for(sid, text, thai, by_text, overrides).is_some())
        })
        .count();
    let total = english
        .strings
        .keys()
        .filter(|sid| !overrides.excluded.contains(sid))
        .count();
    Ok((translated, total))
}

fn build_wrapper(overrides: &Overrides) -> Result<ThaiWrapper, TextBuilderError> {
    let mut wrapper = ThaiWrapper::new(load_words()?);
    let re = thai_run_re();
    let mut extra = Vec::new();
    for &sid in &overrides.plain {
        if let Some(text) = overrides.strings.get(&sid) {
            for m in re.find_iter(text) {
                extra.push(m.as_str().to_string());
            }
        }
    }
    wrapper.add_words(extra);
    Ok(wrapper)
}

pub fn build_texts(
    game: &GameInfo,
    thai: &HashMap<u32, String>,
    opts: &InstallOptions,
    progress: ProgressCallback<'_>,
    by_text: Option<&HashMap<String, String>>,
    overrides: &Overrides,
) -> Result<TextResult, TextBuilderError> {
    progress(0.0, "กำลังอ่านไฟล์ข้อความของเกม...");
    let mut skipped = Vec::new();
    let english = load_merged(game, "en", &mut skipped).ok_or_else(|| {
        let detail: Vec<String> = skipped.iter().map(|p| p.display().to_string()).collect();
        let suffix = if detail.is_empty() {
            String::new()
        } else {
            format!("\n\n{}", detail.join("\n"))
        };
        TextBuilderError::Invalid(format!(
            "อ่านไฟล์ en.w3strings ของเกมไม่ได้ ไฟล์อาจเสียหรือถูกโปรแกรมอื่นแก้ไข\nให้ใช้ Verify integrity of game files ใน Steam/GOG แล้วติดตั้งใหม่{suffix}"
        ))
    })?;

    let slot = if opts.slot == "en" {
        None
    } else {
        load_merged(game, &opts.slot, &mut skipped)
    };

    progress(0.4, "กำลังรวมคำแปล...");

    let version = if english.version >= VERSION_UTF8 {
        VERSION_UTF8
    } else {
        VERSION_UTF16
    };

    let mut keyed: HashSet<u32> = english.keys.keys().copied().collect();
    if let Some(ref s) = slot {
        keyed.extend(s.keys.keys().copied());
    }

    let mut ids: Vec<u32> = english.strings.keys().copied().collect();
    if let Some(ref s) = slot {
        let mut seen: HashSet<u32> = ids.iter().copied().collect();
        for &sid in s.strings.keys() {
            if seen.insert(sid) {
                ids.push(sid);
            }
        }
    }

    let double = opts.mode == MODE_DOUBLE;
    let wrapper = build_wrapper(overrides)?;

    // Resolve and wrap all strings in parallel across CPU cores.
    let processed: Vec<(u32, String, bool)> = ids
        .par_iter()
        .map(|&sid| {
            let en_text = english
                .strings
                .get(&sid)
                .or_else(|| slot.as_ref().and_then(|s| s.strings.get(&sid)))
                .map(String::as_str)
                .unwrap_or("");
            let th = thai_for(sid, en_text, thai, by_text, overrides);
            let is_translated =
                english.strings.contains_key(&sid) && overrides.counted(sid, th.is_some());
            let final_text = if let Some(th_raw) = th {
                let repaired = repair_tags(th_raw, en_text);
                let combined = if double
                    && !keyed.contains(&sid)
                    && !overrides.plain.contains(&sid)
                {
                    combine(&repaired, en_text, opts.thai_first)
                } else {
                    repaired
                };
                guard_trailing_mark(&wrapper.wrap(&combined))
            } else {
                en_text.to_string()
            };
            (sid, final_text, is_translated)
        })
        .collect();

    let mut out = W3Strings::new(&opts.slot, version);
    let mut translated = 0usize;
    for (sid, text, is_tr) in processed {
        if is_tr {
            translated += 1;
        }
        out.strings.insert(sid, text);
    }

    out.keys.extend(english.keys.iter().map(|(&k, &v)| (k, v)));
    if let Some(ref s) = slot {
        out.keys.extend(s.keys.iter().map(|(&k, &v)| (k, v)));
    }

    let mut files = HashMap::new();
    if opts.slot == SLOT_TR {
        out.strings.insert(LANGUAGE_NAME_ID, THAI_LABEL.into());
        let mut label = W3Strings::new("en", version);
        label.strings.insert(LANGUAGE_NAME_ID, THAI_LABEL.into());
        if let Some(&khex) = english.keys.get(&LANGUAGE_NAME_ID) {
            label.keys.insert(LANGUAGE_NAME_ID, khex);
        }
        files.insert("en.w3strings".into(), label.build()?);
    }

    progress(0.7, "กำลังสร้างไฟล์ข้อความ...");
    files.insert(format!("{}.w3strings", opts.slot), out.build()?);
    progress(1.0, "สร้างไฟล์ข้อความภาษาไทยเสร็จแล้ว");

    let total = english
        .strings
        .keys()
        .filter(|sid| !overrides.excluded.contains(sid))
        .count();
    Ok(TextResult {
        files,
        total,
        translated,
        skipped,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn repair_tags_handles_brackets_html_hex_and_w3_tags() {
        assert_eq!(
            repair_tags("< <IK_Use> > < I > < b > <BR/>", "<<IK_Use>>"),
            "<<IK_Use>> < I > <b> <br>"
        );
        assert_eq!(repair_tags("<i><b></FONT>", ""), "<i><b></font>");
        assert_eq!(
            repair_tags("<font color=#Ab12Cd'>Hi</font>", ""),
            "<font color=\"#Ab12Cd\">Hi</font>"
        );
        assert_eq!(
            repair_tags("กด <ik_use> เพื่อใช้ << IK_Jump >>", "Press <<IK_Use>> and <<IK_Jump>>"),
            "กด <<IK_Use>> เพื่อใช้ <<IK_Jump>>"
        );
        assert_eq!(
            repair_tags("<< IK_LeftMouse >>", ""),
            "<<IK_LeftMouse>>"
        );
    }

    #[test]
    fn combine_and_guard_trailing_mark() {
        assert_eq!(combine("หมาป่า", "Wolf", true), "หมาป่า  [Wolf]");
        assert_eq!(combine("หมาป่า", "Wolf", false), "Wolf  [หมาป่า]");
        assert_eq!(
            combine("หมาป่า<br>ตัวใหญ่", "Big wolf", true),
            "หมาป่า<br>ตัวใหญ่<br><br>[Big wolf]"
        );
        assert_eq!(guard_trailing_mark("เกรอลท์"), "เกรอลท์\u{00a0}");
        assert_eq!(guard_trailing_mark("เกรอลท"), "เกรอลท");
    }
}
