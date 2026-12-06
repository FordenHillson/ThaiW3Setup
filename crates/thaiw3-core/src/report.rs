//! Problem report: game version, installed mods, conflicts and `mods.settings`, sent to the report Worker.

use std::collections::{BTreeMap, HashMap, HashSet};
use std::fmt;
use std::path::{Path, PathBuf};
use std::sync::LazyLock;
use std::time::Duration;

use chrono::Local;
use regex::Regex;
use serde::de::{MapAccess, Visitor};
use serde::Deserializer;
use serde_json::Value as JsonValue;
use uuid::Uuid;

use crate::compat::{patch_mod_names, OK};
use crate::game_detect::{identify, GameInfo, EDITION_UNKNOWN, STEAM_APP_ID};
use crate::installer::{
    foreign_thai_mods, legacy_mods, renamed_our_mods, script_overlaps, status, strings_have_thai,
    MOD_SCRIPT, MOD_TEXT, OUR_MODS,
};
use crate::mods_settings::{documents_dir, settings_paths};
use crate::net;
use crate::options::InstallOptions;
use crate::osutil::{MACOS, WINDOWS};
use crate::paths::app_data_dir;
use crate::report_guide::{
    format_size, friendly_upload_error, get_category, Attachment, QuickFixHint,
};
use crate::wine::bottle_of;
use crate::VERSION;

pub const REPORT_URL: &str = "https://thaiw3setup-report.owltoool.workers.dev/report";
pub const MAGIC: &str = "ThaiW3Setup report";
pub const MAX_BYTES: usize = 200 * 1024;
pub const LOG_LINES: usize = 80;
pub const STRING_LANGS: &[&str] = &["tr", "en"];
pub const USER_SETTINGS_FILES: &[&str] = &["dx12user.settings", "user.settings"];
pub const AUDIO_KEYS: &[&str] = &[
    "MasterVolume",
    "SoundVolume",
    "MusicVolume",
    "VoiceoversVolume",
    "DynamicRange",
    "EnhancedHeadphoneMode",
    "Subtitles",
];
pub const HUD_KEYS: &[&str] = &[
    "HudVisibility",
    "HudSize",
    "OnelinersModule",
    "SubtitleScale",
    "DialogChoiceScale",
    "OnelinerScale",
    "NPCNames",
];
pub const GAMEPLAY_MOD_KEYS: &[&str] =
    &["ModioEnabled", "DisableModVerification", "DisableRestartPopups"];
pub const MODIO_GAME_ID: &str = "8254";
pub const CONTACT_MAX: usize = 200;
pub const CONTACT_LINE: usize = 3;

static WS_RE: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"\s+").expect("valid ws regex"));

pub fn report_url() -> String {
    std::env::var("THAIW3_REPORT_URL")
        .ok()
        .filter(|s| !s.is_empty())
        .unwrap_or_else(|| REPORT_URL.to_string())
}

fn home_dir() -> PathBuf {
    #[cfg(windows)]
    {
        std::env::var_os("USERPROFILE")
            .or_else(|| std::env::var_os("HOME"))
            .map(PathBuf::from)
            .unwrap_or_default()
    }
    #[cfg(not(windows))]
    {
        std::env::var_os("HOME")
            .map(PathBuf::from)
            .unwrap_or_default()
    }
}

fn username() -> String {
    std::env::var("USERNAME")
        .or_else(|_| std::env::var("USER"))
        .unwrap_or_default()
}

/// Redact home folder path and OS username (bounded by non-alphanumerics).
pub fn redact(text: &str) -> String {
    let mut out = text.to_string();
    let home = home_dir();
    let home_str = home.to_string_lossy();
    if !home_str.is_empty() {
        out = crate::report_guide::replace_case_insensitive_literal(
            &out,
            home_str.as_ref(),
            "%USERPROFILE%",
        );
    }
    let user = username();
    if user.chars().count() >= 3 {
        out = replace_word_case_insensitive(&out, &user, "<user>");
    }
    out
}

fn replace_word_case_insensitive(text: &str, word: &str, repl: &str) -> String {
    let text_lower = text.to_lowercase();
    let word_lower = word.to_lowercase();
    let wlen = word_lower.len();
    if wlen == 0 {
        return text.to_string();
    }
    let mut out = String::with_capacity(text.len());
    let mut pos = 0usize;
    while let Some(rel) = text_lower[pos..].find(&word_lower) {
        let abs = pos + rel;
        let end = abs + wlen;
        if end > text.len() {
            break;
        }
        let prev_ok = text[..abs]
            .chars()
            .next_back()
            .is_none_or(|c| !c.is_ascii_alphanumeric());
        let next_ok = text[end..]
            .chars()
            .next()
            .is_none_or(|c| !c.is_ascii_alphanumeric());
        if prev_ok && next_ok {
            out.push_str(&text[pos..abs]);
            out.push_str(repl);
            pos = end;
        } else {
            let step = text[abs..].chars().next().map(|c| c.len_utf8()).unwrap_or(1);
            out.push_str(&text[pos..abs + step]);
            pos = abs + step;
        }
    }
    out.push_str(&text[pos..]);
    out
}

fn decode_ini(data: &[u8]) -> String {
    if data.starts_with(&[0xff, 0xfe]) && data.len() >= 2 {
        let u16s: Vec<u16> = data[2..]
            .chunks_exact(2)
            .map(|c| u16::from_le_bytes([c[0], c[1]]))
            .collect();
        return String::from_utf16_lossy(&u16s);
    }
    if data.starts_with(&[0xfe, 0xff]) && data.len() >= 2 {
        let u16s: Vec<u16> = data[2..]
            .chunks_exact(2)
            .map(|c| u16::from_be_bytes([c[0], c[1]]))
            .collect();
        return String::from_utf16_lossy(&u16s);
    }
    let s = String::from_utf8_lossy(data);
    s.strip_prefix('\u{feff}').unwrap_or(&s).to_owned()
}

pub(crate) fn content_dirs(game: &GameInfo) -> Vec<String> {
    let content = game.path.join("content");
    let Ok(rd) = std::fs::read_dir(&content) else {
        return Vec::new();
    };
    let mut entries: Vec<PathBuf> = rd.filter_map(|e| e.ok().map(|entry| entry.path())).collect();
    entries.sort_by_key(|p| {
        let is_dir = p.is_dir();
        let name = p.file_name().and_then(|s| s.to_str()).unwrap_or("");
        let num = name
            .chars()
            .filter(|c| c.is_ascii_digit())
            .collect::<String>()
            .parse::<u32>()
            .unwrap_or(0);
        (!is_dir, num, name.to_string())
    });

    let mut out = Vec::new();
    for d in entries {
        let name = d.file_name().and_then(|s| s.to_str()).unwrap_or("");
        if d.is_dir() {
            let count = if name == "content0" {
                std::fs::read_dir(&d)
                    .map(|r| r.filter_map(|e| e.ok()).count())
                    .unwrap_or(0)
            } else {
                count_files_recursive(&d)
            };
            let noun = if name == "content0" { "entries" } else { "files" };
            let mut line = format!("{name}/: {count} {noun}");
            if name == "content0" {
                let sound = d.join("soundspc.cache");
                let sound_info = match std::fs::metadata(&sound) {
                    Ok(m) if sound.is_file() => format!("{} bytes", m.len()),
                    _ => "missing".to_string(),
                };
                line.push_str(&format!(" (soundspc.cache: {sound_info})"));
            }
            out.push(line);
        } else {
            let size = std::fs::metadata(&d).map(|m| m.len()).unwrap_or(0);
            out.push(format!("{name}: {size} bytes"));
        }
    }
    out
}

fn count_files_recursive(dir: &Path) -> usize {
    let mut count = 0usize;
    let mut stack = vec![dir.to_path_buf()];
    while let Some(cur) = stack.pop() {
        let Ok(rd) = std::fs::read_dir(&cur) else {
            continue;
        };
        for entry in rd.filter_map(|e| e.ok()) {
            let p = entry.path();
            if p.is_dir() {
                stack.push(p);
            } else if p.is_file() {
                count += 1;
            }
        }
    }
    count
}

fn launcher_config(game: &GameInfo) -> String {
    let path = game.path.join("launcher-configuration.json");
    match std::fs::read_to_string(&path) {
        Ok(raw) => {
            let clean = raw.strip_prefix('\u{feff}').unwrap_or(&raw);
            WS_RE
                .replace_all(clean, " ")
                .chars()
                .take(600)
                .collect()
        }
        Err(err) if err.kind() == std::io::ErrorKind::NotFound => "(not found)".to_string(),
        Err(err) => format!("(unreadable: {err})"),
    }
}

pub(crate) fn summarize_user_settings(text: &str) -> Vec<String> {
    let mut sections_order: Vec<String> = Vec::new();
    let mut sections: HashMap<String, Vec<(String, String)>> = HashMap::new();
    let mut current: Option<String> = None;

    for raw in text.lines() {
        let line = raw.trim();
        if line.is_empty() || line.starts_with(';') || line.starts_with('#') {
            continue;
        }
        if line.starts_with('[') && line.ends_with(']') && line.len() >= 2 {
            let sec = line[1..line.len() - 1].trim().to_ascii_lowercase();
            if !sections.contains_key(&sec) {
                sections_order.push(sec.clone());
                sections.insert(sec.clone(), Vec::new());
            }
            current = Some(sec);
        } else if let Some(ref sec) = current {
            if let Some((k, v)) = line.split_once('=') {
                if let Some(vec) = sections.get_mut(sec) {
                    vec.push((k.trim().to_string(), v.trim().to_string()));
                }
            }
        }
    }

    let mut out = Vec::new();
    if let Some(loc) = sections.get("localization") {
        let items: Vec<String> = loc.iter().map(|(k, v)| format!("{k}={v}")).collect();
        if !items.is_empty() {
            out.push(format!("Localization: {}", items.join(", ")));
        }
    }
    let filter_keys = |sec: &str, allowed: &[&str], label: &str| -> Option<String> {
        let pairs = sections.get(sec)?;
        let by_lower: HashMap<String, (&str, &str)> = pairs
            .iter()
            .map(|(k, v)| (k.to_ascii_lowercase(), (k.as_str(), v.as_str())))
            .collect();
        let mut items = Vec::new();
        for key in allowed {
            if let Some((orig_k, v)) = by_lower.get(&key.to_ascii_lowercase()) {
                items.push(format!("{orig_k}={v}"));
            }
        }
        if items.is_empty() {
            None
        } else {
            Some(format!("{label}: {}", items.join(", ")))
        }
    };
    if let Some(s) = filter_keys("audio", AUDIO_KEYS, "Audio") {
        out.push(s);
    }
    if let Some(s) = filter_keys("hud", HUD_KEYS, "Hud") {
        out.push(s);
    }
    if let Some(mods) = sections.get("contentmanager/mods") {
        let items: Vec<String> = mods.iter().map(|(k, v)| format!("{k}={v}")).collect();
        if !items.is_empty() {
            out.push(format!("ContentManager/Mods: {}", items.join(", ")));
        }
    }
    if let Some(s) = filter_keys("gameplay", GAMEPLAY_MOD_KEYS, "Gameplay (mods)") {
        out.push(s);
    }

    if out.is_empty() {
        vec!["(no Localization/Audio/Hud/Mods entries)".to_string()]
    } else {
        out
    }
}

fn user_settings_lines(game: Option<&GameInfo>) -> Vec<String> {
    let mut lines = Vec::new();
    let mut seen = HashSet::new();
    let mut found = false;
    let gp = game.map(|g| g.path.as_path());
    for mods_path in settings_paths(gp) {
        let Some(folder) = mods_path.parent() else {
            continue;
        };
        for name in USER_SETTINGS_FILES {
            let path = folder.join(name);
            if !seen.insert(path.clone()) {
                continue;
            }
            match std::fs::read(&path) {
                Ok(raw) => {
                    found = true;
                    lines.push(String::new());
                    lines.push(format!("[user.settings] {}", path.display()));
                    lines.extend(summarize_user_settings(&decode_ini(&raw)));
                }
                Err(err) if err.kind() == std::io::ErrorKind::NotFound => continue,
                Err(err) => {
                    found = true;
                    lines.push(String::new());
                    lines.push(format!("[user.settings] {}", path.display()));
                    lines.push(format!("(unreadable: {err})"));
                }
            }
        }
    }
    if !found {
        lines.push(String::new());
        lines.push("[user.settings]".to_string());
        lines.push("(not found)".to_string());
    }
    lines
}

pub(crate) fn describe_mod(path: &Path, check_content: bool) -> String {
    let mut files = Vec::new();
    let mut stack = vec![path.to_path_buf()];
    while let Some(dir) = stack.pop() {
        let Ok(rd) = std::fs::read_dir(&dir) else {
            continue;
        };
        for entry in rd.filter_map(|e| e.ok()) {
            let p = entry.path();
            if p.is_dir() {
                stack.push(p);
            } else if p.is_file() {
                files.push(p);
            }
        }
    }

    let mut notable: Vec<String> = files
        .iter()
        .filter_map(|f| {
            let ext = f.extension()?.to_str()?.to_ascii_lowercase();
            matches!(ext.as_str(), "w3strings" | "redswf" | "cache" | "w3speech")
                .then_some(())
                .and_then(|_| f.file_name())
                .map(|n| n.to_string_lossy().to_ascii_lowercase())
        })
        .collect();
    notable.sort();
    notable.dedup();
    notable.truncate(12);

    let scripts = files
        .iter()
        .filter(|f| {
            f.extension()
                .and_then(|s| s.to_str())
                .is_some_and(|e| e.eq_ignore_ascii_case("ws"))
        })
        .count();
    let bundles = files
        .iter()
        .filter(|f| {
            f.extension()
                .and_then(|s| s.to_str())
                .is_some_and(|e| e.eq_ignore_ascii_case("bundle"))
        })
        .count();

    let mut parts = vec![format!("{} files", files.len())];
    if scripts > 0 {
        parts.push(format!("{scripts} scripts"));
    }
    if bundles > 0 {
        parts.push(format!("{bundles} bundles"));
    }
    if !notable.is_empty() {
        parts.push(notable.join(", "));
    }
    if check_content && !path.join("content").is_dir() {
        parts.push("no content folder".to_string());
    }
    parts.join("; ")
}

pub(crate) fn mods_listing(mods_dir: &Path) -> Vec<String> {
    let Ok(rd) = std::fs::read_dir(mods_dir) else {
        return vec!["(empty)".to_string()];
    };
    let mut entries: Vec<PathBuf> = rd.filter_map(|e| e.ok().map(|entry| entry.path())).collect();
    entries.sort_by_key(|p| {
        let is_dir = p.is_dir();
        let name = p
            .file_name()
            .and_then(|s| s.to_str())
            .unwrap_or("")
            .to_ascii_lowercase();
        (!is_dir, name)
    });
    if entries.is_empty() {
        return vec!["(empty)".to_string()];
    }
    entries
        .into_iter()
        .map(|p| {
            let name = p.file_name().unwrap_or_default().to_string_lossy();
            if p.is_dir() {
                format!("{name}: {}", describe_mod(&p, true))
            } else {
                let sz = std::fs::metadata(&p).map(|m| m.len()).unwrap_or(0);
                format!("{name} (file, {sz} bytes)")
            }
        })
        .collect()
}

fn nested_mod_folders(root: &Path) -> Vec<String> {
    let mut out = Vec::new();
    for sub in ["mods", "dlc"] {
        let parent = root.join(sub);
        if let Ok(rd) = std::fs::read_dir(&parent) {
            let mut dirs: Vec<String> = rd
                .filter_map(|e| e.ok())
                .filter(|e| e.path().is_dir())
                .map(|e| e.file_name().to_string_lossy().into_owned())
                .collect();
            dirs.sort_by_key(|n| n.to_ascii_lowercase());
            for child in dirs {
                out.push(format!("{sub}/{child}"));
            }
        }
    }
    out
}

pub(crate) fn workshop_mods_listing(game: &GameInfo, workshop_dir: Option<&Path>) -> Vec<String> {
    let dir_buf;
    let dir = match workshop_dir {
        Some(d) => d,
        None => {
            let is_common = game
                .path
                .parent()
                .and_then(|p| p.file_name())
                .and_then(|s| s.to_str())
                .is_some_and(|n| n.eq_ignore_ascii_case("common"));
            if !is_common {
                return Vec::new();
            }
            let Some(steamapps) = game.path.parent().and_then(|p| p.parent()) else {
                return Vec::new();
            };
            dir_buf = steamapps.join("workshop/content").join(STEAM_APP_ID);
            &dir_buf
        }
    };
    if !dir.is_dir() {
        return Vec::new();
    }
    let Ok(rd) = std::fs::read_dir(dir) else {
        return Vec::new();
    };
    let mut entries: Vec<PathBuf> = rd.filter_map(|e| e.ok().map(|entry| entry.path())).collect();
    entries.sort_by_key(|p| {
        let is_dir = p.is_dir();
        let name = p
            .file_name()
            .and_then(|s| s.to_str())
            .unwrap_or("")
            .to_ascii_lowercase();
        (!is_dir, name)
    });

    entries
        .into_iter()
        .map(|p| {
            let name = p.file_name().unwrap_or_default().to_string_lossy();
            if p.is_dir() {
                let subs = nested_mod_folders(&p);
                let desc = describe_mod(&p, false);
                if subs.is_empty() {
                    format!("{name}: {desc}")
                } else {
                    format!("{name} ({}): {desc}", subs.join(", "))
                }
            } else {
                match std::fs::metadata(&p) {
                    Ok(m) => format!("{name} (file, {} bytes)", m.len()),
                    Err(_) => format!("{name} (file)"),
                }
            }
        })
        .collect()
}

/// Parse `modioModsConfig.json` preserving duplicate top-level `"mod"` keys via a streaming Serde Visitor.
pub(crate) fn parse_modio_config(text: &str) -> HashMap<i64, (bool, Option<i64>)> {
    struct TopPairsVisitor;

    impl<'de> Visitor<'de> for TopPairsVisitor {
        type Value = Vec<(String, JsonValue)>;

        fn expecting(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
            f.write_str("a JSON object with possibly repeated keys")
        }

        fn visit_map<A>(self, mut map: A) -> Result<Self::Value, A::Error>
        where
            A: MapAccess<'de>,
        {
            let mut pairs = Vec::new();
            while let Some((k, v)) = map.next_entry::<String, JsonValue>()? {
                pairs.push((k, v));
            }
            Ok(pairs)
        }
    }

    let mut de = serde_json::Deserializer::from_str(text);
    let Ok(pairs) = de.deserialize_map(TopPairsVisitor) else {
        return HashMap::new();
    };
    let mut out = HashMap::new();
    for (k, v) in pairs {
        if k != "mod" {
            continue;
        }
        let Some(obj) = v.as_object() else { continue };
        let Some(mod_id) = obj.get("modID").and_then(|x| x.as_i64()) else {
            continue;
        };
        let enabled = obj
            .get("isEnabled")
            .and_then(|x| x.as_bool())
            .unwrap_or(true);
        let priority = obj.get("priority").and_then(|x| x.as_i64());
        out.insert(mod_id, (enabled, priority));
    }
    out
}

fn modio_public_root(game: Option<&GameInfo>) -> Option<PathBuf> {
    if let Some(g) = game {
        if let Some(bottle) = bottle_of(&g.path) {
            return Some(bottle.drive_c().join("users/Public/mod.io").join(MODIO_GAME_ID));
        }
    }
    if WINDOWS {
        let pub_dir = std::env::var("PUBLIC").unwrap_or_else(|_| r"C:\Users\Public".to_string());
        return Some(PathBuf::from(pub_dir).join("mod.io").join(MODIO_GAME_ID));
    }
    None
}

pub(crate) fn modio_mods_listing(
    game: Option<&GameInfo>,
    public_root: Option<&Path>,
    config_paths: Option<&[PathBuf]>,
) -> Vec<String> {
    let default_cfg_paths: Vec<PathBuf>;
    let cfg_paths: &[PathBuf] = match config_paths {
        Some(p) => p,
        None => {
            default_cfg_paths = settings_paths(game.map(|g| g.path.as_path()))
                .into_iter()
                .filter_map(|p| p.parent().map(|dir| dir.join("modioModsConfig.json")))
                .collect();
            &default_cfg_paths
        }
    };

    let mut cfg = HashMap::new();
    for path in cfg_paths {
        if let Ok(raw) = std::fs::read(path) {
            cfg = parse_modio_config(&decode_ini(&raw));
            break;
        }
    }

    let owned_root;
    let root = match public_root {
        Some(r) => Some(r),
        None => {
            owned_root = modio_public_root(game);
            owned_root.as_deref()
        }
    };

    let mut state_meta: HashMap<i64, (String, String)> = HashMap::new();
    let mut disk_dirs: HashSet<i64> = HashSet::new();

    if let Some(r) = root {
        if let Ok(raw) = std::fs::read_to_string(r.join("metadata/state.json")) {
            if let Ok(val) = serde_json::from_str::<JsonValue>(&raw) {
                if let Some(mods_arr) = val.get("Mods").and_then(|x| x.as_array()) {
                    for m in mods_arr {
                        let Some(mid) = m.get("ID").and_then(|x| x.as_i64()) else {
                            continue;
                        };
                        let name = m
                            .get("Profile")
                            .and_then(|p| p.get("name"))
                            .and_then(|n| n.as_str())
                            .unwrap_or("")
                            .to_string();
                        let path_on_disk = m
                            .get("PathOnDisk")
                            .and_then(|s| s.as_str())
                            .unwrap_or("")
                            .to_string();
                        state_meta.insert(mid, (name, path_on_disk));
                    }
                }
            }
        }
        if let Ok(rd) = std::fs::read_dir(r.join("mods")) {
            for entry in rd.filter_map(|e| e.ok()) {
                if entry.path().is_dir() {
                    if let Ok(mid) = entry.file_name().to_string_lossy().parse::<i64>() {
                        disk_dirs.insert(mid);
                    }
                }
            }
        }
    }

    let mut all_ids: HashSet<i64> = cfg.keys().copied().collect();
    all_ids.extend(state_meta.keys().copied());
    all_ids.extend(disk_dirs);
    if all_ids.is_empty() {
        return Vec::new();
    }

    let mut sorted_ids: Vec<i64> = all_ids.into_iter().collect();
    sorted_ids.sort_by_key(|&mid| match cfg.get(&mid) {
        None => (true, true, 0i64, mid),
        Some((_, prio)) => (false, prio.is_none(), prio.unwrap_or(0), mid),
    });

    sorted_ids
        .into_iter()
        .map(|mid| {
            let (name, path_on_disk) = state_meta
                .get(&mid)
                .map(|(n, p)| (n.as_str(), p.as_str()))
                .unwrap_or(("", ""));
            let label = if name.is_empty() {
                mid.to_string()
            } else {
                format!("{mid} ({name})")
            };
            let status_text = match cfg.get(&mid) {
                Some(&(enabled, prio)) => {
                    let mut s = if enabled { "enabled" } else { "disabled" }.to_string();
                    if let Some(p) = prio {
                        s.push_str(&format!(", prio={p}"));
                    }
                    s
                }
                None => "unconfigured".to_string(),
            };

            let mut mod_dir = root
                .map(|r| r.join("mods").join(mid.to_string()))
                .filter(|c| c.is_dir());
            if mod_dir.is_none() && !path_on_disk.is_empty() {
                let cand = PathBuf::from(path_on_disk);
                if cand.is_dir() {
                    mod_dir = Some(cand);
                }
            }

            let detail = match mod_dir {
                Some(ref dir) => {
                    let subs = nested_mod_folders(dir);
                    let desc = describe_mod(dir, false);
                    if subs.is_empty() {
                        desc
                    } else {
                        format!("{}; {desc}", subs.join(", "))
                    }
                }
                None => "not on disk".to_string(),
            };
            format!("{label} [{status_text}]: {detail}")
        })
        .collect()
}

pub(crate) fn conflicts(game: &GameInfo) -> Vec<String> {
    let mut out = Vec::new();
    if !game.stale_content.is_empty() {
        out.push(format!("leftover 4.x folders: {}", game.stale_content.join(", ")));
    }
    if !game.loose_content.is_empty() {
        out.push(format!("mod files loose in content\\: {}", game.loose_content.join(", ")));
    }
    for p in legacy_mods(game) {
        let name = p.file_name().unwrap_or_default().to_string_lossy();
        out.push(format!("old w3tu Thai mod: mods\\{name}"));
    }
    for p in renamed_our_mods(game) {
        let name = p.file_name().unwrap_or_default().to_string_lossy();
        out.push(format!("renamed copy of our mod: mods\\{name}"));
    }
    for p in foreign_thai_mods(game, false) {
        let name = p.file_name().unwrap_or_default().to_string_lossy();
        out.push(format!("other Thai mod: mods\\{name}"));
    }
    for s in script_overlaps(game) {
        out.push(format!("same HUD scripts as {MOD_SCRIPT}: mods\\{s}"));
    }

    let st = status(game);
    if !st.modified.is_empty() {
        let slice: Vec<String> = st.modified.iter().take(8).cloned().collect();
        out.push(format!("our files changed since install: {}", slice.join(", ")));
    }
    for c in &st.compat {
        if c.state != OK {
            let parts_str = if c.parts.is_empty() {
                "-".to_string()
            } else {
                c.parts.join(", ")
            };
            let patch_str = if c.patch.is_empty() { "-" } else { &c.patch };
            let mut line = format!(
                "{} patch {}: parts {parts_str}; patch {patch_str}",
                c.mod_def.label, c.state
            );
            if !c.ahead.is_empty() {
                line.push_str(&format!("; loads ahead of patch: {}", c.ahead.join(", ")));
            }
            out.push(line);
        }
    }

    if game.mods_dir().is_dir() {
        if let Ok(rd) = std::fs::read_dir(game.mods_dir()) {
            let mut dirs: Vec<PathBuf> = rd
                .filter_map(|e| e.ok().map(|entry| entry.path()))
                .filter(|p| p.is_dir())
                .collect();
            dirs.sort();
            for mdir in dirs {
                let name = mdir.file_name().unwrap_or_default().to_string_lossy();
                if OUR_MODS.contains(&name.as_ref()) || patch_mod_names().contains(&name.as_ref()) {
                    continue;
                }
                let all_files = collect_files_rec(&mdir);
                for &lang in STRING_LANGS {
                    let target = format!("{lang}.w3strings");
                    if all_files.iter().any(|f| {
                        f.file_name()
                            .and_then(|s| s.to_str())
                            .is_some_and(|n| n.eq_ignore_ascii_case(&target))
                    }) {
                        out.push(format!("mods\\{name} has {lang}.w3strings (overrides {MOD_TEXT})"));
                    }
                }
                let mut fonts: Vec<String> = all_files
                    .iter()
                    .filter_map(|f| {
                        let fname = f.file_name()?.to_string_lossy().into_owned();
                        fname.to_ascii_lowercase().contains("font").then_some(fname)
                    })
                    .collect();
                fonts.sort();
                fonts.dedup();
                if !fonts.is_empty() {
                    fonts.truncate(6);
                    out.push(format!("mods\\{name} has font files: {}", fonts.join(", ")));
                }
            }
        }
    }

    for &lang in STRING_LANGS {
        for f in game.strings_files(lang) {
            let in_c0 = f
                .parent()
                .and_then(|p| p.file_name())
                .and_then(|s| s.to_str())
                == Some("content0");
            if in_c0 && strings_have_thai(&f, lang) {
                let rel = f.strip_prefix(&game.path).unwrap_or(&f);
                out.push(format!(
                    "game file {} contains Thai (modified by an old tool)",
                    rel.display()
                ));
            }
        }
    }
    out
}

fn collect_files_rec(dir: &Path) -> Vec<PathBuf> {
    let mut files = Vec::new();
    let mut stack = vec![dir.to_path_buf()];
    while let Some(cur) = stack.pop() {
        let Ok(rd) = std::fs::read_dir(&cur) else {
            continue;
        };
        for entry in rd.filter_map(|e| e.ok()) {
            let p = entry.path();
            if p.is_dir() {
                stack.push(p);
            } else if p.is_file() {
                files.push(p);
            }
        }
    }
    files
}

fn options_summary(options: Option<&InstallOptions>) -> String {
    let Some(opts) = options else {
        return "-".to_string();
    };
    let Ok(mut val) = serde_json::to_value(opts) else {
        return "-".to_string();
    };
    if let Some(map) = val.as_object_mut() {
        map.remove("custom_sheets");
        map.remove("known_default_sheets");
        map.remove("game_path");
    }
    let short = serde_json::to_string(&val).unwrap_or_else(|_| "{}".to_string());
    let sheets: Vec<String> = opts
        .custom_sheets
        .iter()
        .filter(|s| s.enabled)
        .map(|s| {
            if s.name.is_empty() {
                s.sheet_id.clone()
            } else {
                s.name.clone()
            }
        })
        .collect();
    let sheet_str = if sheets.is_empty() {
        "-".to_string()
    } else {
        sheets.join(", ")
    };
    format!("{short}\ncustom sheets enabled: {sheet_str}")
}

fn log_tail(path: &Path, lines: usize) -> String {
    let Ok(text) = std::fs::read_to_string(path) else {
        return "(no log)".to_string();
    };
    let all: Vec<&str> = text.lines().collect();
    let start = all.len().saturating_sub(lines);
    all[start..].join("\n")
}

pub fn format_contact(kind: &str, value: &str) -> String {
    let clean_val = WS_RE.replace_all(value, " ").trim().to_string();
    if clean_val.is_empty() {
        return String::new();
    }
    let clean_kind = WS_RE.replace_all(kind, " ").trim().to_string();
    let combined = if clean_kind.is_empty() {
        clean_val
    } else {
        format!("{clean_kind}: {clean_val}")
    };
    combined.chars().take(CONTACT_MAX).collect()
}

pub fn collect_details(
    game_path: &str,
    current_options: Option<&InstallOptions>,
    quick_fixes: &[QuickFixHint],
) -> String {
    let game = if game_path.is_empty() {
        None
    } else {
        Some(identify(Path::new(game_path), ""))
    };
    let mut lines: Vec<String> = Vec::new();
    match &game {
        None => lines.push("game: (no folder selected)".to_string()),
        Some(g) => {
            lines.push(format!("game path: {}", g.path.display()));
            let ed = if g.store.is_empty() {
                g.edition.clone()
            } else {
                format!("{} {}", g.edition, g.store)
            };
            lines.push(format!("game edition: {ed}"));
            let ver = if g.version.is_empty() {
                "(unknown)"
            } else {
                &g.version
            };
            lines.push(format!("game version: {ver}"));
            if g.edition != EDITION_UNKNOWN {
                lines.push(String::new());
                lines.push("[content]".to_string());
                lines.extend(content_dirs(g));
                lines.push(format!("launcher-configuration.json: {}", launcher_config(g)));
            }
            let st = status(g);
            lines.push(String::new());
            lines.push("[install status]".to_string());
            lines.push(format!(
                "installed: {}  version: {}  at: {}  percent: {:.2}",
                st.installed, st.version, st.installed_at, st.percent
            ));
            let mods_str = if st.mods.is_empty() {
                "-".to_string()
            } else {
                st.mods.join(", ")
            };
            lines.push(format!("our mods: {mods_str}"));
            lines.push(format!("options: {}", options_summary(st.options.as_ref())));

            lines.push(String::new());
            lines.push("[conflicts]".to_string());
            let conf = conflicts(g);
            if conf.is_empty() {
                lines.push("none found".to_string());
            } else {
                lines.extend(conf);
            }

            lines.push(String::new());
            lines.push("[mods]".to_string());
            if g.mods_dir().is_dir() {
                lines.extend(mods_listing(&g.mods_dir()));
            } else {
                lines.push("(no mods folder)".to_string());
            }

            let dlc_dir = g.path.join("dlc");
            lines.push(String::new());
            lines.push("[dlc]".to_string());
            let dlc_names = if dlc_dir.is_dir() {
                let mut names: Vec<String> = std::fs::read_dir(&dlc_dir)
                    .into_iter()
                    .flatten()
                    .filter_map(|e| e.ok())
                    .filter(|e| e.path().is_dir())
                    .map(|e| e.file_name().to_string_lossy().into_owned())
                    .collect();
                names.sort();
                if names.is_empty() {
                    "(none)".to_string()
                } else {
                    names.join(", ")
                }
            } else {
                "(none)".to_string()
            };
            lines.push(dlc_names);

            lines.push(String::new());
            lines.push("[workshop mods]".to_string());
            let ws = workshop_mods_listing(g, None);
            if ws.is_empty() {
                lines.push("(none)".to_string());
            } else {
                lines.extend(ws);
            }

            lines.push(String::new());
            lines.push("[mod.io mods]".to_string());
            let modio = modio_mods_listing(Some(g), None, None);
            if modio.is_empty() {
                lines.push("(none)".to_string());
            } else {
                lines.extend(modio);
            }
        }
    }

    if let Some(opts) = current_options {
        lines.push(String::new());
        lines.push("[current app options]".to_string());
        lines.push(options_summary(Some(opts)));
    }
    if WINDOWS {
        let in_od = documents_dir()
            .to_string_lossy()
            .to_ascii_lowercase()
            .contains("onedrive");
        lines.push(String::new());
        lines.push(format!(
            "onedrive documents: {}",
            if in_od { "yes" } else { "no" }
        ));
    }
    if !quick_fixes.is_empty() {
        lines.push(String::new());
        lines.push("[quick check hints]".to_string());
        for h in quick_fixes {
            lines.push(format!("- ({}) {}", h.code, h.title));
        }
    }

    for path in settings_paths(game.as_ref().map(|g| g.path.as_path())) {
        lines.push(String::new());
        lines.push(format!("[mods.settings] {}", path.display()));
        match std::fs::read_to_string(&path) {
            Ok(txt) => {
                let t = txt.trim();
                lines.push(if t.is_empty() { "(empty)" } else { t }.to_string());
            }
            Err(err) if err.kind() == std::io::ErrorKind::NotFound => {
                lines.push("(not found)".to_string())
            }
            Err(err) => lines.push(format!("(unreadable: {err})")),
        }
    }

    lines.extend(user_settings_lines(game.as_ref()));
    lines.push(String::new());
    lines.push("[install.log]".to_string());
    lines.push(log_tail(&app_data_dir().join("install.log"), LOG_LINES));

    redact(&lines.join("\n"))
}

fn platform_label() -> String {
    let os_name = if WINDOWS {
        "Windows"
    } else if MACOS {
        "macOS"
    } else {
        std::env::consts::OS
    };
    format!("{os_name}-{}", std::env::consts::ARCH)
}

pub fn compose_report(
    details: &str,
    note: &str,
    contact: &str,
    category_id: &str,
    answers: Option<&HashMap<String, String>>,
    captured_error: &str,
    attachments: &[Attachment],
) -> String {
    let cat = if category_id.is_empty() {
        None
    } else {
        get_category(category_id)
    };
    let mut lines = vec![
        MAGIC.to_string(),
        format!("app: {VERSION}"),
        format!("created: {}", Local::now().format("%Y-%m-%dT%H:%M:%S%:z")),
        format!("windows: {}", platform_label()),
        format!("documents: {}", documents_dir().display()),
    ];
    if let Some(ref c) = cat {
        lines.push(format!("category: {} ({})", c.id, c.label));
    } else if !category_id.is_empty() {
        lines.push(format!("category: {category_id}"));
    }
    if !note.trim().is_empty() {
        let single = WS_RE.replace_all(note, " ").trim().to_string();
        let summary: String = single.chars().take(100).collect();
        lines.push(format!("summary: {summary}"));
    }
    if !attachments.is_empty() {
        lines.push(format!("attachments: {}", attachments.len()));
    }

    if let Some(ref c) = cat {
        lines.push(String::new());
        lines.push("[problem category]".to_string());
        lines.push(format!("{} ({})", c.label, c.id));
    }
    if let Some(ans_map) = answers {
        let mut ans_lines = Vec::new();
        if let Some(ref c) = cat {
            for q in &c.questions {
                if let Some(val) = ans_map.get(q.key).map(|s| s.trim()).filter(|s| !s.is_empty()) {
                    ans_lines.push(format!("- {} {val}", q.label));
                }
            }
        } else {
            let mut sorted: BTreeMap<&String, &String> = ans_map.iter().collect();
            for (k, val) in sorted.iter_mut() {
                let v = val.trim();
                if !v.is_empty() {
                    ans_lines.push(format!("- {k}: {v}"));
                }
            }
        }
        if !ans_lines.is_empty() {
            lines.push(String::new());
            lines.push("[guided answers]".to_string());
            lines.extend(ans_lines);
        }
    }
    if !captured_error.trim().is_empty() {
        lines.push(String::new());
        lines.push("[captured error]".to_string());
        lines.push(captured_error.trim().to_string());
    }
    if !note.trim().is_empty() {
        lines.push(String::new());
        lines.push("[user note]".to_string());
        lines.push(note.trim().to_string());
    }
    if !attachments.is_empty() {
        lines.push(String::new());
        lines.push("[attachments]".to_string());
        for a in attachments {
            lines.push(format!(
                "- {} ({}, {})",
                a.name,
                format_size(a.size()),
                a.content_type
            ));
        }
    }
    lines.push(String::new());

    let mut text = format!("{}\n{details}", redact(&lines.join("\n")));
    if !contact.is_empty() {
        // Spliced at line index 3 AFTER redact() so email/handles containing OS username survive.
        let mut split_lines: Vec<&str> = text.splitn(CONTACT_LINE + 1, '\n').collect();
        if split_lines.len() >= CONTACT_LINE {
            let contact_line = format!("contact: {contact}");
            let mut rebuilt = Vec::with_capacity(split_lines.len() + 1);
            rebuilt.extend_from_slice(&split_lines[..CONTACT_LINE]);
            rebuilt.push(contact_line.as_str());
            rebuilt.extend_from_slice(&split_lines[CONTACT_LINE..]);
            text = rebuilt.join("\n");
        } else {
            split_lines.push("");
            text.push_str(&format!("\ncontact: {contact}"));
        }
    }

    if text.len() > MAX_BYTES {
        let mut end = MAX_BYTES;
        while end > 0 && !text.is_char_boundary(end) {
            end -= 1;
        }
        text.truncate(end);
        text.push_str("\n(truncated)");
    }
    text
}

pub fn build_report(
    game_path: &str,
    note: &str,
    contact: &str,
    category_id: &str,
    answers: Option<&HashMap<String, String>>,
    captured_error: &str,
    attachments: &[Attachment],
    current_options: Option<&InstallOptions>,
) -> String {
    let details = collect_details(game_path, current_options, &[]);
    compose_report(
        &details,
        note,
        contact,
        category_id,
        answers,
        captured_error,
        attachments,
    )
}

fn percent_encode_utf8(s: &str) -> String {
    let mut out = String::new();
    for b in s.as_bytes() {
        if b.is_ascii_alphanumeric() || matches!(b, b'-' | b'_' | b'.' | b'~') {
            out.push(*b as char);
        } else {
            out.push_str(&format!("%{b:02X}"));
        }
    }
    out
}

pub(crate) fn encode_multipart(text: &str, attachments: &[Attachment]) -> (Vec<u8>, String) {
    let boundary = format!("ThaiW3Report-{}", Uuid::new_v4().simple());
    let mut body = Vec::new();

    body.extend_from_slice(format!("--{boundary}\r\n").as_bytes());
    body.extend_from_slice(b"Content-Disposition: form-data; name=\"report\"\r\n");
    body.extend_from_slice(b"Content-Type: text/plain; charset=utf-8\r\n\r\n");
    body.extend_from_slice(text.as_bytes());
    body.extend_from_slice(b"\r\n");

    for (idx, att) in attachments.iter().enumerate() {
        let mut ascii_name: String = att
            .name
            .chars()
            .map(|c| {
                if c.is_ascii_alphanumeric() || matches!(c, '.' | '_' | '-') {
                    c
                } else {
                    '_'
                }
            })
            .collect();
        ascii_name = ascii_name.trim_matches('_').to_string();
        if ascii_name.is_empty() {
            ascii_name = format!("file_{}", idx + 1);
        }
        let quoted_utf8 = percent_encode_utf8(&att.name);
        body.extend_from_slice(format!("--{boundary}\r\n").as_bytes());
        body.extend_from_slice(
            format!(
                "Content-Disposition: form-data; name=\"file\"; filename=\"{ascii_name}\"; filename*=UTF-8''{quoted_utf8}\r\n"
            )
            .as_bytes(),
        );
        body.extend_from_slice(format!("Content-Type: {}\r\n\r\n", att.content_type).as_bytes());
        body.extend_from_slice(&att.data);
        body.extend_from_slice(b"\r\n");
    }

    body.extend_from_slice(format!("--{boundary}--\r\n").as_bytes());
    (body, format!("multipart/form-data; boundary={boundary}"))
}

/// Upload the report (and optional attachments); returns the id assigned by the Worker.
pub fn send_report(
    text: &str,
    attachments: &[Attachment],
    timeout_secs: u64,
) -> Result<String, String> {
    let url = report_url();
    if url.is_empty() {
        return Err("report server not configured".to_string());
    }
    let (payload, content_type) = if attachments.is_empty() {
        (text.as_bytes().to_vec(), "text/plain; charset=utf-8".to_string())
    } else {
        encode_multipart(text, attachments)
    };

    let resp = net::client()
        .post(&url)
        .header(reqwest::header::CONTENT_TYPE, &content_type)
        .header(reqwest::header::USER_AGENT, format!("ThaiW3Setup/{VERSION}"))
        .timeout(Duration::from_secs(timeout_secs))
        .body(payload)
        .send()
        .map_err(|e| format!("ไม่สามารถเชื่อมต่อเซิร์ฟเวอร์แจ้งปัญหาได้ ({e})"))?;

    let status = resp.status();
    let body_text = resp.text().unwrap_or_default();
    if !status.is_success() {
        return Err(friendly_upload_error(
            status.as_u16(),
            &body_text,
            !attachments.is_empty(),
        ));
    }
    let json: JsonValue = serde_json::from_str(&body_text)
        .map_err(|e| format!("รูปแบบผลลัพธ์จากเซิร์ฟเวอร์ไม่ถูกต้อง: {e}"))?;
    json.get("id")
        .and_then(|v| v.as_str())
        .map(str::to_string)
        .ok_or_else(|| "เซิร์ฟเวอร์ไม่ส่งรหัสรายงานกลับมา".to_string())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::game_detect::EDITION_REMASTERED;

    #[test]
    fn duplicate_mod_keys_parsed_from_modio_config() {
        let sample = r#"{
            "mod": { "modID": 5064211, "isEnabled": false, "priority": 0 },
            "mod": { "modID": 5082541, "isEnabled": true, "priority": 1 }
        }"#;
        let parsed = parse_modio_config(sample);
        assert_eq!(parsed.len(), 2);
        assert_eq!(parsed[&5064211], (false, Some(0)));
        assert_eq!(parsed[&5082541], (true, Some(1)));
    }

    #[test]
    fn summarize_user_settings_filters_keys() {
        let ini = "\
[Rendering]
Resolution=1920x1080
[Localization]
RequestedTextLanguage=TR
RequestedSpeechLanguage=EN
Subtitles=false
[Audio]
MasterVolume=100
SoundVolume=0
DynamicRange=2
EnhancedHeadphoneMode=true
UnrelatedAudioKey=1
[Hud]
HudVisibility=true
OnelinersModule=false
SubtitleScale=4
DialogChoiceScale=0
MinimapRotation=true
[ContentManager/Mods]
Enabled=true
EnabledLocal=false
EnabledWorkshop=true
[Gameplay]
AutosaveTimeInterval=10
ModioEnabled=true
DisableModVerification=false
";
        assert_eq!(
            summarize_user_settings(ini),
            vec![
                "Localization: RequestedTextLanguage=TR, RequestedSpeechLanguage=EN, Subtitles=false",
                "Audio: MasterVolume=100, SoundVolume=0, DynamicRange=2, EnhancedHeadphoneMode=true",
                "Hud: HudVisibility=true, OnelinersModule=false, SubtitleScale=4, DialogChoiceScale=0",
                "ContentManager/Mods: Enabled=true, EnabledLocal=false, EnabledWorkshop=true",
                "Gameplay (mods): ModioEnabled=true, DisableModVerification=false",
            ]
        );
        assert_eq!(
            summarize_user_settings("[Rendering]\nFoo=1\n"),
            vec!["(no Localization/Audio/Hud/Mods entries)"]
        );
    }

    #[test]
    fn compose_report_preserves_contact_at_line_3_after_redact() {
        let details = collect_details("", Some(&InstallOptions::default()), &[]);
        assert!(details.contains("[current app options]"));

        let contact = format_contact("Email", "  tester@example.com\n ");
        assert_eq!(contact, "Email: tester@example.com");
        assert_eq!(format_contact("LINE", " \n "), "");
        assert_eq!(format_contact("other", &"x".repeat(500)).chars().count(), 200);

        let report = compose_report(
            &details,
            "note line",
            &contact,
            "no_thai",
            None,
            "sample err",
            &[],
        );
        assert!(report.starts_with(MAGIC));
        let lines: Vec<&str> = report.lines().collect();
        assert!(lines[2].starts_with("created:"));
        assert_eq!(lines[3], format!("contact: {contact}"));
        assert!(report.contains("[problem category]"));
        assert!(report.contains("[captured error]"));
        assert!(report.contains("[user note]"));
    }

    #[test]
    fn modio_and_workshop_listings() {
        let dir = std::env::temp_dir().join(format!(
            "thaiw3_rep_{}",
            uuid::Uuid::new_v4().simple()
        ));
        let ws_game = dir.join("steamapps/common/The Witcher 3");
        std::fs::create_dir_all(ws_game.join("content/content0")).unwrap();
        let ws_mod = dir.join("steamapps/workshop/content/292030/123456789/mods/modAudio/content");
        std::fs::create_dir_all(&ws_mod).unwrap();
        std::fs::write(ws_mod.join("soundspc.cache"), b"sfx").unwrap();

        let gi = GameInfo {
            path: ws_game,
            edition: EDITION_REMASTERED.to_string(),
            store: "Steam".to_string(),
            notes: vec![],
            version: "5.0.15.0".to_string(),
            stale_content: vec![],
            loose_content: vec![],
        };
        let ws_lines = workshop_mods_listing(&gi, None);
        assert_eq!(ws_lines.len(), 1);
        assert!(ws_lines[0].contains("123456789 (mods/modAudio):"));
        assert!(ws_lines[0].contains("soundspc.cache"));

        let cfg_file = dir.join("modioModsConfig.json");
        std::fs::write(
            &cfg_file,
            r#"{
                "mod": { "modID": 5064211, "isEnabled": false, "priority": 0 },
                "mod": { "modID": 5082541, "isEnabled": true, "priority": 1 }
            }"#,
        )
        .unwrap();
        let pub_root = dir.join("pub");
        std::fs::create_dir_all(pub_root.join("metadata")).unwrap();
        std::fs::write(
            pub_root.join("metadata/state.json"),
            r#"{"Mods":[{"ID":5064211,"Profile":{"name":"Smart Camera"},"PathOnDisk":""},{"ID":5082541,"Profile":{"name":"Audio Overhaul"},"PathOnDisk":""}]}"#,
        )
        .unwrap();
        std::fs::create_dir_all(pub_root.join("mods/5064211/mods/modSmartCamera/content")).unwrap();
        std::fs::write(pub_root.join("mods/5064211/mods/modSmartCamera/content/blob0.bundle"), b"x").unwrap();

        let ml = modio_mods_listing(None, Some(&pub_root), Some(&[cfg_file]));
        assert_eq!(ml.len(), 2);
        assert!(ml[0].contains("5064211 (Smart Camera) [disabled, prio=0]"));
        assert!(ml[1].contains("5082541 (Audio Overhaul) [enabled, prio=1]"));

        let _ = std::fs::remove_dir_all(dir);
    }
}
