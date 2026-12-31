//! `mods.settings` in `Documents/The Witcher 3`: per-mod `Enabled` and `Priority`,
//! written by the game's mod menu and by The Witcher 3 Mod Manager.
//!
//! Read only; the Mod Manager rewrites it, so we never do.
//! A lower `Priority` wins. Mods without a `Priority` load after every mod
//! that has one, in name order.

use std::collections::HashMap;
use std::path::{Path, PathBuf};

use crate::osutil::WINDOWS;
use crate::wine::bottle_of;

pub const FILE_NAME: &str = "mods.settings";

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ModSetting {
    pub enabled: bool,
    pub priority: Option<i32>,
}

impl Default for ModSetting {
    fn default() -> Self {
        Self {
            enabled: true,
            priority: None,
        }
    }
}

fn home_dir() -> PathBuf {
    #[cfg(windows)]
    {
        std::env::var_os("USERPROFILE")
            .or_else(|| std::env::var_os("HOME"))
            .map(PathBuf::from)
            .unwrap_or_else(|| PathBuf::from("."))
    }
    #[cfg(not(windows))]
    {
        std::env::var_os("HOME")
            .map(PathBuf::from)
            .unwrap_or_else(|| PathBuf::from("."))
    }
}

/// Resolve the user's Documents folder (accounting for Windows folder redirection).
pub fn documents_dir() -> PathBuf {
    #[cfg(windows)]
    {
        use windows_sys::Win32::UI::Shell::SHGetFolderPathW;
        let mut buf = [0u16; 260];
        // CSIDL_PERSONAL = 5
        let hr = unsafe { SHGetFolderPathW(std::ptr::null_mut(), 5, std::ptr::null_mut(), 0, buf.as_mut_ptr()) };
        if hr == 0 {
            let len = buf.iter().position(|&c| c == 0).unwrap_or(buf.len());
            if len > 0 {
                return PathBuf::from(String::from_utf16_lossy(&buf[..len]));
            }
        }
    }
    home_dir().join("Documents")
}

/// Candidate locations for `mods.settings`. Inside a Wine bottle, the bottle's own Documents comes first.
pub fn settings_paths(game_path: Option<&Path>) -> Vec<PathBuf> {
    let mut paths = Vec::new();
    if let Some(gp) = game_path {
        if let Some(bottle) = bottle_of(gp) {
            for d in bottle.documents_dirs() {
                paths.push(d.join("The Witcher 3").join(FILE_NAME));
            }
        }
    }
    let home = home_dir();
    paths.push(documents_dir().join("The Witcher 3").join(FILE_NAME));
    paths.push(home.join("Documents").join("The Witcher 3").join(FILE_NAME));
    if WINDOWS {
        paths.push(home.join("OneDrive").join("Documents").join("The Witcher 3").join(FILE_NAME));
    }
    let mut out = Vec::with_capacity(paths.len());
    for p in paths {
        if !out.contains(&p) {
            out.push(p);
        }
    }
    out
}

fn decode_settings_bytes(data: &[u8]) -> String {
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

/// Parse `mods.settings` INI text keyed by lowercased mod folder name.
pub fn parse(text: &str) -> HashMap<String, ModSetting> {
    let mut sections: Vec<(String, HashMap<String, String>)> = Vec::new();
    let mut current: Option<usize> = None;

    for raw_line in text.lines() {
        let line = raw_line.trim();
        if line.is_empty() || line.starts_with(';') || line.starts_with('#') {
            continue;
        }
        if line.starts_with('[') && line.ends_with(']') && line.len() >= 2 {
            let name = line[1..line.len() - 1].trim().to_string();
            sections.push((name, HashMap::new()));
            current = Some(sections.len() - 1);
        } else if let Some(idx) = current {
            if let Some((k, v)) = line.split_once('=') {
                sections[idx]
                    .1
                    .insert(k.trim().to_ascii_lowercase(), v.trim().to_string());
            }
        }
    }

    let mut out = HashMap::new();
    for (name, sec) in sections {
        let priority = sec
            .get("priority")
            .filter(|s| !s.is_empty())
            .and_then(|s| s.parse::<i32>().ok());
        let enabled_str = sec.get("enabled").map(|s| s.as_str()).unwrap_or("1");
        let enabled = !matches!(enabled_str.to_ascii_lowercase().as_str(), "0" | "false");
        out.insert(name.to_ascii_lowercase(), ModSetting { enabled, priority });
    }
    out
}

/// Read the first `mods.settings` found, or an empty map when none exists.
pub fn read(game_path: Option<&Path>) -> HashMap<String, ModSetting> {
    for path in settings_paths(game_path) {
        match std::fs::read(&path) {
            Ok(bytes) => return parse(&decode_settings_bytes(&bytes)),
            Err(err) if err.kind() == std::io::ErrorKind::NotFound => continue,
            Err(err) => tracing::warn!(?path, %err, "cannot read mods.settings"),
        }
    }
    HashMap::new()
}

pub fn rank(name: &str, setting: ModSetting) -> (bool, i32, String) {
    (
        setting.priority.is_none(),
        setting.priority.unwrap_or(0),
        name.to_ascii_lowercase(),
    )
}

/// The mods in `others` that load ahead of `patch` and therefore override its files.
pub fn loses_to(patch: &str, others: &[String], settings: &HashMap<String, ModSetting>) -> Vec<String> {
    let mine = settings.get(&patch.to_ascii_lowercase()).copied().unwrap_or_default();
    let mine_rank = rank(patch, mine);
    others
        .iter()
        .filter(|o| {
            let s = settings.get(&o.to_ascii_lowercase()).copied().unwrap_or_default();
            rank(o, s) < mine_rank
        })
        .cloned()
        .collect()
}

/// Whether `name` is disabled in `mods.settings`.
pub fn disabled(name: &str, settings: &HashMap<String, ModSetting>) -> bool {
    !settings
        .get(&name.to_ascii_lowercase())
        .copied()
        .unwrap_or_default()
        .enabled
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parse_and_priority_ranking() {
        let ini = "\
[modAlpha]
Enabled=1
Priority=5

[modBeta]
Enabled=0
Priority=10

[modGamma]
Enabled=true
";
        let map = parse(ini);
        assert_eq!(map["modalpha"], ModSetting { enabled: true, priority: Some(5) });
        assert_eq!(map["modbeta"], ModSetting { enabled: false, priority: Some(10) });
        assert_eq!(map["modgamma"], ModSetting { enabled: true, priority: None });
        assert!(disabled("modBeta", &map));
        assert!(!disabled("modAlpha", &map));

        let losers = loses_to(
            "modThai",
            &["modAlpha".to_string(), "modZeta".to_string()],
            &map,
        );
        // modAlpha has priority 5 (beats None); modZeta has None & "modzeta" > "modthai"
        assert_eq!(losers, vec!["modAlpha".to_string()]);
    }

    #[test]
    fn decode_utf16_le_and_utf8_bom() {
        let mut utf16 = vec![0xffu8, 0xfe];
        for ch in "[modA]\nEnabled=0\n".encode_utf16() {
            utf16.extend_from_slice(&ch.to_le_bytes());
        }
        let parsed = parse(&decode_settings_bytes(&utf16));
        assert!(disabled("modA", &parsed));

        let mut utf8_bom = b"\xef\xbb\xbf[modB]\nPriority=2\n".to_vec();
        let parsed2 = parse(&decode_settings_bytes(&utf8_bom));
        assert_eq!(parsed2["modb"].priority, Some(2));
        utf8_bom.clear();
    }
}
