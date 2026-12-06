//! Wine prefixes on macOS. The game has no Mac build, so a Mac player's copy lives inside a bottle.
//!
//! A prefix is a folder holding `drive_c/` next to `dosdevices/`, where each drive letter is a symlink,
//! and `system.reg` / `user.reg` hold the same registry the Windows build reads.

use std::collections::{HashMap, HashSet};
use std::path::{Component, Path, PathBuf};
use std::sync::{LazyLock, Mutex};
use std::time::UNIX_EPOCH;

use regex::Regex;
use serde_json::Value as JsonValue;

pub const WHISKY_IDS: &[&str] = &["com.isaacmarovitz.Whisky", "com.franke.Whisky"];

pub const HIVES: &[(&str, &str)] = &[("machine", "system.reg"), ("user", "user.reg")];

static DRIVE_RE: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"(?s)^([A-Za-z]):[\\/](.*)$").expect("valid drive regex"));
static REG_SECTION_RE: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"(?m)^\[(.+?)\]").expect("valid reg section regex"));
static REG_KV_RE: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r#"^"(.*?)"\s*=\s*"(.*)"\s*$"#).expect("valid reg kv regex"));
static DRIVE_LETTER_RE: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"^[a-z]:$").expect("valid drive letter regex"));

#[derive(Hash, PartialEq, Eq, Clone)]
struct HiveKey {
    path: PathBuf,
    mtime_ns: u128,
    size: u64,
}

static HIVE_CACHE: LazyLock<Mutex<HashMap<HiveKey, String>>> =
    LazyLock::new(|| Mutex::new(HashMap::new()));

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Bottle {
    pub prefix: PathBuf,
    pub kind: String,
}

impl Bottle {
    pub fn new(prefix: impl Into<PathBuf>, kind: impl Into<String>) -> Self {
        Self {
            prefix: prefix.into(),
            kind: kind.into(),
        }
    }

    pub fn label(&self) -> String {
        format!("{}: {}", self.kind, self.name())
    }

    /// Whisky names the folder with a UUID and keeps the name the user typed in `Metadata.plist`.
    pub fn name(&self) -> String {
        let plist = read_plist(&self.prefix.join("Metadata.plist"));
        if let Some(name) = plist
            .as_ref()
            .and_then(|d| d.get("info"))
            .and_then(|v| v.as_dictionary())
            .and_then(|info| info.get("name"))
            .and_then(|v| v.as_string())
        {
            if !name.is_empty() {
                return name.to_string();
            }
        }
        self.prefix
            .file_name()
            .and_then(|s| s.to_str())
            .unwrap_or_default()
            .to_string()
    }

    /// Programs Whisky pinned in this bottle; it pins every exe the user runs from outside the bottle.
    pub fn pinned_programs(&self) -> Vec<PathBuf> {
        let plist = read_plist(&self.prefix.join("Metadata.plist"));
        let pins = plist
            .as_ref()
            .and_then(|d| d.get("info"))
            .and_then(|v| v.as_dictionary())
            .and_then(|info| info.get("pins"))
            .and_then(|v| v.as_array());

        let mut out = Vec::new();
        let Some(pins) = pins else { return out };
        for pin in pins {
            let Some(dict) = pin.as_dictionary() else { continue };
            let Some(url) = dict.get("url") else { continue };
            let raw = if let Some(u_dict) = url.as_dictionary() {
                u_dict.get("relative").and_then(|v| v.as_string())
            } else {
                url.as_string()
            };
            let Some(path) = raw.and_then(file_url) else { continue };
            let path = true_case(&path);
            if !out.contains(&path) {
                out.push(path);
            }
        }
        out
    }

    pub fn drive_c(&self) -> PathBuf {
        self.prefix.join("drive_c")
    }

    /// Translate `"D:\\Games\\x"` into a path on the host, or `None` when the drive is not mapped.
    pub fn host_path(&self, windows_path: &str) -> Option<PathBuf> {
        let caps = DRIVE_RE.captures(windows_path.trim())?;
        let letter = caps[1].to_ascii_lowercase();
        let rest = caps[2].replace('\\', "/");
        let root_link = self.prefix.join("dosdevices").join(format!("{letter}:"));
        let root = if root_link.is_symlink() || root_link.is_dir() {
            std::fs::canonicalize(&root_link).unwrap_or(root_link)
        } else if letter == "c" {
            let dc = self.drive_c();
            std::fs::canonicalize(&dc).unwrap_or(dc)
        } else {
            return None;
        };
        let parts: Vec<&str> = rest.split('/').filter(|p| !p.is_empty()).collect();
        Some(walk_insensitive(&root, &parts))
    }

    /// A string value out of `system.reg` / `user.reg`.
    pub fn registry(&self, hive: &str, key: &str, name: &str) -> Option<String> {
        let file = hive_filename(hive)?;
        let text = hive_text(&self.prefix.join(file));
        reg_lookup(&text, key, name)
    }

    /// Names of the subkeys directly under `under`, lowercased.
    pub fn registry_keys(&self, hive: &str, under: &str) -> Vec<String> {
        let Some(file) = hive_filename(hive) else {
            return Vec::new();
        };
        let text = hive_text(&self.prefix.join(file));
        reg_subkeys(&text, under)
    }

    /// Where each mapped drive letter actually points on the host.
    pub fn drives(&self) -> Vec<PathBuf> {
        let mut out = Vec::new();
        let dos = self.prefix.join("dosdevices");
        if let Ok(read_dir) = std::fs::read_dir(&dos) {
            let mut entries: Vec<_> = read_dir.filter_map(|e| e.ok()).collect();
            entries.sort_by_key(|e| e.file_name());
            for entry in entries {
                let name = entry.file_name().to_string_lossy().to_string();
                if !DRIVE_LETTER_RE.is_match(&name) {
                    continue;
                }
                if let Ok(target) = std::fs::canonicalize(entry.path()) {
                    if target.is_dir() && !out.contains(&target) {
                        out.push(target);
                    }
                }
            }
        }
        let dc = self.drive_c();
        if dc.is_dir() {
            let resolved = std::fs::canonicalize(&dc).unwrap_or(dc);
            if !out.contains(&resolved) {
                out.push(resolved);
            }
        }
        out
    }

    /// Documents of every user in the bottle; that is where `mods.settings` lives.
    pub fn documents_dirs(&self) -> Vec<PathBuf> {
        let users = self.drive_c().join("users");
        let Ok(entries) = std::fs::read_dir(&users) else {
            return Vec::new();
        };
        let mut user_dirs: Vec<PathBuf> = entries
            .filter_map(|e| e.ok().map(|entry| entry.path()))
            .collect();
        user_dirs.sort_by_key(|u| {
            let name = u.file_name().and_then(|s| s.to_str()).unwrap_or_default();
            (name.eq_ignore_ascii_case("public"), name.to_string())
        });
        let mut out = Vec::new();
        for user in user_dirs {
            let docs = user.join("Documents");
            if docs.is_dir() {
                out.push(docs);
            }
        }
        out
    }
}

fn hive_filename(hive: &str) -> Option<&'static str> {
    HIVES
        .iter()
        .find(|(k, _)| *k == hive)
        .map(|(_, filename)| *filename)
}

#[derive(Debug, Clone)]
pub(crate) struct BottleSearchDirs {
    pub(crate) home: PathBuf,
    pub(crate) containers: PathBuf,
    pub(crate) heroic_dir: PathBuf,
    pub(crate) include_default_roots: bool,
}

impl BottleSearchDirs {
    pub(crate) fn system_default() -> Self {
        let home = std::env::var_os("HOME")
            .map(PathBuf::from)
            .unwrap_or_else(|| PathBuf::from("."));
        Self {
            containers: home.join("Library/Containers"),
            heroic_dir: home.join("Library/Application Support/heroic"),
            home,
            include_default_roots: true,
        }
    }

    fn bottle_roots(&self) -> Vec<(PathBuf, &'static str)> {
        if !self.include_default_roots {
            return Vec::new();
        }
        let mut roots = vec![(
            self.home.join("Library/Application Support/CrossOver/Bottles"),
            "CrossOver",
        )];
        for app in WHISKY_IDS {
            roots.push((self.containers.join(app).join("Bottles"), "Whisky"));
        }
        roots.push((
            self.home.join("Library/Application Support/Whisky/Bottles"),
            "Whisky",
        ));
        roots.push((self.home.join("Games/Heroic/Prefixes"), "Heroic"));
        roots.push((self.home.join("Games/Heroic/Prefixes/default"), "Heroic"));
        roots.push((
            self.home.join("Library/Application Support/heroic/Prefixes/default"),
            "Heroic",
        ));
        roots.push((
            self.home.join("Library/Application Support/PortingKit/Bottles"),
            "Porting Kit",
        ));
        roots.push((self.home.join(".wine"), "Wine"));
        roots
    }

    fn whisky_roots(&self) -> Vec<(PathBuf, &'static str)> {
        let mut out = Vec::new();
        for app in WHISKY_IDS {
            let plist_path = self.containers.join(app).join("BottleVM.plist");
            let Some(dict) = read_plist(&plist_path) else {
                continue;
            };
            let Some(paths) = dict.get("paths").and_then(|v| v.as_array()) else {
                continue;
            };
            for entry in paths {
                let raw = if let Some(d) = entry.as_dictionary() {
                    d.get("relative").and_then(|v| v.as_string())
                } else {
                    entry.as_string()
                };
                if let Some(p) = raw.and_then(file_url) {
                    out.push((p, "Whisky"));
                }
            }
        }
        out
    }

    fn heroic_prefix(&self, app_name: &str) -> Option<PathBuf> {
        let data = read_json(&self.heroic_dir.join("GamesConfig").join(format!("{app_name}.json")))?;
        let val = data
            .as_object()?
            .get(app_name)?
            .as_object()?
            .get("winePrefix")?
            .as_str()?;
        if val.is_empty() {
            None
        } else {
            Some(PathBuf::from(val))
        }
    }

    fn heroic_roots(&self) -> Vec<(PathBuf, &'static str)> {
        let mut out = Vec::new();
        if let Some(cfg) = read_json(&self.heroic_dir.join("config.json")) {
            if let Some(defaults) = cfg.get("defaultSettings").and_then(|v| v.as_object()) {
                for key in ["defaultWinePrefix", "winePrefix"] {
                    if let Some(val) = defaults.get(key).and_then(|v| v.as_str()) {
                        if !val.is_empty() {
                            out.push((PathBuf::from(val), "Heroic"));
                        }
                    }
                }
            }
        }
        let cfg_dir = self.heroic_dir.join("GamesConfig");
        if let Ok(entries) = std::fs::read_dir(&cfg_dir) {
            let mut paths: Vec<PathBuf> = entries
                .filter_map(|e| e.ok().map(|entry| entry.path()))
                .filter(|p| p.extension().and_then(|s| s.to_str()) == Some("json"))
                .collect();
            paths.sort();
            for path in paths {
                if let Some(stem) = path.file_stem().and_then(|s| s.to_str()) {
                    if let Some(prefix) = self.heroic_prefix(stem) {
                        out.push((prefix, "Heroic"));
                    }
                }
            }
        }
        out
    }

    fn heroic_library(&self) -> Vec<(String, PathBuf)> {
        let mut out = Vec::new();

        if let Some(side) = read_json(&self.heroic_dir.join("sideload_apps/library.json")) {
            if let Some(games) = side.get("games").and_then(|v| v.as_array()) {
                for game in games {
                    let Some(obj) = game.as_object() else { continue };
                    let install = obj
                        .get("install")
                        .and_then(|v| v.as_object())
                        .cloned()
                        .unwrap_or_default();
                    if !is_windows_game(&install) {
                        continue;
                    }
                    let exe_folder = install
                        .get("executable")
                        .and_then(|v| v.as_str())
                        .filter(|s| !s.is_empty())
                        .and_then(|s| Path::new(s).parent().map(Path::to_path_buf));
                    let folder = exe_folder.or_else(|| {
                        obj.get("folder_name")
                            .and_then(|v| v.as_str())
                            .filter(|s| !s.is_empty())
                            .map(PathBuf::from)
                    });
                    if let Some(f) = folder {
                        let app_name = obj
                            .get("app_name")
                            .and_then(|v| v.as_str())
                            .unwrap_or_default()
                            .to_string();
                        out.push((app_name, f));
                    }
                }
            }
        }

        if let Some(gog) = read_json(&self.heroic_dir.join("gog_store/installed.json")) {
            if let Some(games) = gog.get("installed").and_then(|v| v.as_array()) {
                for game in games {
                    let Some(obj) = game.as_object() else { continue };
                    if !is_windows_game(obj) {
                        continue;
                    }
                    if let Some(ip) = obj.get("install_path").and_then(|v| v.as_str()) {
                        let app = obj
                            .get("appName")
                            .and_then(|v| v.as_str())
                            .unwrap_or_default()
                            .to_string();
                        out.push((app, PathBuf::from(ip)));
                    }
                }
            }
        }

        if let Some(epic) = read_json(
            &self
                .heroic_dir
                .join("legendaryConfig/legendary/installed.json"),
        ) {
            if let Some(map) = epic.as_object() {
                for (app, game) in map {
                    let Some(obj) = game.as_object() else { continue };
                    if !is_windows_game(obj) {
                        continue;
                    }
                    if let Some(ip) = obj.get("install_path").and_then(|v| v.as_str()) {
                        out.push((app.clone(), PathBuf::from(ip)));
                    }
                }
            }
        }

        out.into_iter()
            .filter(|(_, folder)| folder.is_absolute())
            .collect()
    }

    pub(crate) fn heroic_installs(&self) -> Vec<(PathBuf, Option<PathBuf>)> {
        self.heroic_library()
            .into_iter()
            .map(|(app, folder)| {
                let prefix = if app.is_empty() {
                    None
                } else {
                    self.heroic_prefix(&app)
                };
                (folder, prefix)
            })
            .collect()
    }

    fn roots(&self) -> Vec<(PathBuf, &'static str)> {
        let mut roots = self.bottle_roots();
        roots.extend(self.whisky_roots());
        roots.extend(self.heroic_roots());
        if let Some(env) = std::env::var_os("WINEPREFIX") {
            if !env.is_empty() {
                roots.insert(0, (PathBuf::from(env), "WINEPREFIX"));
            }
        }
        roots
    }

    pub(crate) fn bottles(&self) -> Vec<Bottle> {
        let mut out = Vec::new();
        let mut seen = HashSet::new();
        for (root, kind) in self.roots() {
            if !root.is_dir() {
                continue;
            }
            for bottle in prefixes_under(&root, kind) {
                let key = std::fs::canonicalize(&bottle.prefix).unwrap_or_else(|_| bottle.prefix.clone());
                if seen.insert(key) {
                    out.push(bottle);
                }
            }
        }
        out
    }

    fn kind_of(&self, prefix: &Path) -> &'static str {
        self.roots()
            .into_iter()
            .find(|(root, _)| root == prefix || prefix.starts_with(root))
            .map(|(_, kind)| kind)
            .unwrap_or("Wine")
    }

    pub(crate) fn bottle_of(&self, path: &Path) -> Option<Bottle> {
        let target = std::fs::canonicalize(path).unwrap_or_else(|_| path.to_path_buf());
        for ancestor in target.ancestors() {
            if ancestor.file_name().and_then(|s| s.to_str()) == Some("drive_c") {
                if let Some(parent) = ancestor.parent() {
                    if parent.join("dosdevices").is_dir() {
                        return Some(Bottle::new(parent, self.kind_of(parent)));
                    }
                }
            }
        }

        let found = self.bottles();
        let mut claimed: Vec<Bottle> = found
            .iter()
            .filter(|b| {
                b.pinned_programs().iter().any(|p| {
                    let rp = std::fs::canonicalize(p).unwrap_or_else(|_| p.clone());
                    paths_related(&target, &rp)
                })
            })
            .cloned()
            .collect();

        for (folder, prefix_opt) in self.heroic_installs() {
            let Some(prefix) = prefix_opt else { continue };
            let rf = std::fs::canonicalize(&folder).unwrap_or(folder);
            if paths_related(&target, &rf) {
                let rp = std::fs::canonicalize(&prefix).unwrap_or(prefix);
                if let Some(matching) = found
                    .iter()
                    .find(|b| std::fs::canonicalize(&b.prefix).unwrap_or_else(|_| b.prefix.clone()) == rp)
                {
                    if !claimed.contains(matching) {
                        claimed.push(matching.clone());
                    }
                }
            }
        }

        if !claimed.is_empty() {
            // Preserve first on a tie (same as Python's max() when ordered).
            let mut best = claimed[0].clone();
            let mut best_ts = last_played(&best);
            for b in claimed.into_iter().skip(1) {
                let ts = last_played(&b);
                if ts > best_ts {
                    best_ts = ts;
                    best = b;
                }
            }
            return Some(best);
        }

        let mut best: Option<Bottle> = None;
        let mut best_score: Option<(usize, f64)> = None;
        for bottle in found {
            let depth = bottle
                .drives()
                .into_iter()
                .filter(|d| &target == d || target.starts_with(d))
                .map(|d| d.components().count())
                .max()
                .unwrap_or(0);
            if depth == 0 {
                continue;
            }
            let score = (depth, last_played(&bottle));
            if best_score.is_none() || Some(score) > best_score {
                best_score = Some(score);
                best = Some(bottle);
            }
        }
        best
    }
}

fn read_plist(path: &Path) -> Option<plist::Dictionary> {
    match plist::Value::from_file(path) {
        Ok(val) => val.into_dictionary(),
        Err(err) => {
            if !is_not_found_plist(&err) {
                tracing::warn!(?path, %err, "cannot read plist");
            }
            None
        }
    }
}

fn is_not_found_plist(err: &plist::Error) -> bool {
    err.as_io()
        .is_some_and(|io_err| io_err.kind() == std::io::ErrorKind::NotFound)
}

fn read_json(path: &Path) -> Option<JsonValue> {
    match std::fs::read_to_string(path) {
        Ok(text) => match serde_json::from_str(&text) {
            Ok(v) => Some(v),
            Err(err) => {
                tracing::warn!(?path, %err, "cannot parse json");
                None
            }
        },
        Err(err) if err.kind() == std::io::ErrorKind::NotFound => None,
        Err(err) => {
            tracing::warn!(?path, %err, "cannot read json");
            None
        }
    }
}

/// Parse Whisky's `file://` URL or POSIX path strings.
pub fn file_url(value: &str) -> Option<PathBuf> {
    if value.is_empty() {
        return None;
    }
    if let Some(after_scheme) = value.strip_prefix("file://") {
        // file:///path or file://host/path
        let path_part = if after_scheme.starts_with('/') {
            after_scheme
        } else if let Some(idx) = after_scheme.find('/') {
            &after_scheme[idx..]
        } else {
            return None;
        };
        return Some(PathBuf::from(percent_decode(path_part)));
    }
    if let Some(after_scheme) = value.strip_prefix("file:") {
        return Some(PathBuf::from(percent_decode(after_scheme)));
    }
    if value.starts_with('/') {
        Some(PathBuf::from(value))
    } else {
        None
    }
}

fn percent_decode(input: &str) -> String {
    let bytes = input.as_bytes();
    let mut out = Vec::with_capacity(bytes.len());
    let mut i = 0;
    while i < bytes.len() {
        if bytes[i] == b'%' && i + 2 < bytes.len() {
            if let (Some(hi), Some(lo)) = (hex_val(bytes[i + 1]), hex_val(bytes[i + 2])) {
                out.push((hi << 4) | lo);
                i += 3;
                continue;
            }
        }
        out.push(bytes[i]);
        i += 1;
    }
    String::from_utf8_lossy(&out).into_owned()
}

fn hex_val(b: u8) -> Option<u8> {
    match b {
        b'0'..=b'9' => Some(b - b'0'),
        b'a'..=b'f' => Some(b - b'a' + 10),
        b'A'..=b'F' => Some(b - b'A' + 10),
        _ => None,
    }
}

fn hive_text(path: &Path) -> String {
    let Ok(meta) = std::fs::metadata(path) else {
        return String::new();
    };
    let mtime_ns = meta
        .modified()
        .ok()
        .and_then(|t| t.duration_since(UNIX_EPOCH).ok())
        .map(|d| d.as_nanos())
        .unwrap_or(0);
    let size = meta.len();
    let key = HiveKey {
        path: path.to_path_buf(),
        mtime_ns,
        size,
    };

    if let Ok(guard) = HIVE_CACHE.lock() {
        if let Some(cached) = guard.get(&key) {
            return cached.clone();
        }
    }

    let text = match std::fs::read(path) {
        Ok(bytes) => String::from_utf8_lossy(&bytes).into_owned(),
        Err(err) => {
            tracing::warn!(?path, %err, "cannot read registry hive");
            return String::new();
        }
    };

    if let Ok(mut guard) = HIVE_CACHE.lock() {
        if guard.len() >= 16 {
            guard.clear();
        }
        guard.insert(key, text.clone());
    }
    text
}

fn reg_norm(key: &str) -> String {
    key.trim_matches('\\').to_ascii_lowercase()
}

fn reg_unescape(text: &str) -> String {
    text.replace("\\\\", "\\")
}

pub(crate) fn reg_lookup(text: &str, key: &str, name: &str) -> Option<String> {
    let wanted_key = reg_norm(key);
    let wanted_name = name.to_ascii_lowercase();
    let mut in_section = false;
    for line in text.lines() {
        if line.starts_with('[') {
            let section = line
                .find(']')
                .map(|idx| &line[1..idx])
                .unwrap_or("");
            in_section = reg_norm(&reg_unescape(section)) == wanted_key;
        } else if in_section && line.starts_with('"') {
            if let Some(caps) = REG_KV_RE.captures(line) {
                if caps[1].to_ascii_lowercase() == wanted_name {
                    return Some(reg_unescape(&caps[2]));
                }
            }
        }
    }
    None
}

pub(crate) fn reg_subkeys(text: &str, under: &str) -> Vec<String> {
    let prefix = format!("{}\\", reg_norm(under));
    let mut out = Vec::new();
    for caps in REG_SECTION_RE.captures_iter(text) {
        let norm = reg_norm(&reg_unescape(&caps[1]));
        if let Some(rest) = norm.strip_prefix(&prefix) {
            let child = rest.split('\\').next().unwrap_or_default();
            if !child.is_empty() && !out.iter().any(|existing| existing == child) {
                out.push(child.to_string());
            }
        }
    }
    out
}

fn walk_insensitive(root: &Path, parts: &[&str]) -> PathBuf {
    let mut current = root.to_path_buf();
    for (i, part) in parts.iter().enumerate() {
        let exact = current.join(part);
        if exact.exists() {
            current = exact;
            continue;
        }
        let found = std::fs::read_dir(&current).ok().and_then(|rd| {
            rd.filter_map(|e| e.ok()).find(|entry| {
                entry
                    .file_name()
                    .to_string_lossy()
                    .eq_ignore_ascii_case(part)
            })
        });
        match found {
            Some(entry) => current = entry.path(),
            None => {
                for rem in &parts[i..] {
                    current.push(rem);
                }
                return current;
            }
        }
    }
    current
}

fn true_case(path: &Path) -> PathBuf {
    if !path.is_absolute() {
        return path.to_path_buf();
    }
    let mut current = PathBuf::new();
    let comps: Vec<Component<'_>> = path.components().collect();
    let mut idx = 0;
    while idx < comps.len() {
        match comps[idx] {
            Component::Prefix(_) | Component::RootDir => {
                current.push(comps[idx].as_os_str());
                idx += 1;
            }
            _ => break,
        }
    }
    for i in idx..comps.len() {
        let part = comps[i].as_os_str().to_string_lossy();
        let Ok(rd) = std::fs::read_dir(&current) else {
            for rem in &comps[i..] {
                current.push(rem.as_os_str());
            }
            return current;
        };
        let names: Vec<String> = rd
            .filter_map(|e| e.ok())
            .map(|e| e.file_name().to_string_lossy().into_owned())
            .collect();
        if names.iter().any(|n| n == part.as_ref()) {
            current.push(part.as_ref());
        } else if let Some(matched) = names.iter().find(|n| n.eq_ignore_ascii_case(&part)) {
            current.push(matched);
        } else {
            current.push(part.as_ref());
        }
    }
    current
}

pub(crate) fn prefixes_under(root: &Path, kind: &str) -> Vec<Bottle> {
    if root.join("drive_c").is_dir() {
        return vec![Bottle::new(root, kind)];
    }
    let Ok(entries) = std::fs::read_dir(root) else {
        return Vec::new();
    };
    let mut children: Vec<PathBuf> = entries
        .filter_map(|e| e.ok().map(|entry| entry.path()))
        .collect();
    children.sort();
    let mut out = Vec::new();
    for child in children {
        if child.join("drive_c").is_dir() {
            out.push(Bottle::new(child, kind));
        } else if child.join("pfx").join("drive_c").is_dir() {
            out.push(Bottle::new(child.join("pfx"), kind));
        }
    }
    out
}

fn is_windows_game(entry: &serde_json::Map<String, JsonValue>) -> bool {
    entry
        .get("platform")
        .and_then(|v| v.as_str())
        .filter(|s| !s.is_empty())
        .unwrap_or("windows")
        .eq_ignore_ascii_case("windows")
}

fn paths_related(a: &Path, b: &Path) -> bool {
    a == b || b.starts_with(a) || a.starts_with(b)
}

fn last_played(bottle: &Bottle) -> f64 {
    let mut latest = 0.0_f64;
    for docs in bottle.documents_dirs() {
        let dir = docs.join("The Witcher 3");
        let Ok(entries) = std::fs::read_dir(dir) else {
            continue;
        };
        for entry in entries.filter_map(|e| e.ok()) {
            let p = entry.path();
            if p.extension().and_then(|s| s.to_str()) == Some("settings") {
                if let Ok(meta) = p.metadata() {
                    if let Ok(modified) = meta.modified() {
                        if let Ok(dur) = modified.duration_since(UNIX_EPOCH) {
                            latest = latest.max(dur.as_secs_f64());
                        }
                    }
                }
            }
        }
    }
    latest
}

pub fn heroic_installs() -> Vec<(PathBuf, Option<PathBuf>)> {
    BottleSearchDirs::system_default().heroic_installs()
}

pub fn bottles() -> Vec<Bottle> {
    BottleSearchDirs::system_default().bottles()
}

pub fn bottle_of(path: &Path) -> Option<Bottle> {
    BottleSearchDirs::system_default().bottle_of(path)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn temp_dir(name: &str) -> PathBuf {
        let base = std::env::temp_dir().join(format!(
            "thaiw3_wine_{name}_{}",
            uuid::Uuid::new_v4().simple()
        ));
        std::fs::create_dir_all(&base).unwrap();
        base
    }

    #[test]
    fn reg_lookup_and_subkeys_case_insensitive() {
        let reg = "\
WINE REGISTRY Version 2

[Software\\\\Valve\\\\Steam] 1700000000
\"SteamPath\"=\"C:\\\\Program Files (x86)\\\\Steam\"

[Software\\\\Wow6432Node\\\\GOG.com\\\\Games\\\\1207664663] 1700000000
\"gameName\"=\"The Witcher 3: Wild Hunt\"
\"path\"=\"D:\\\\GOG\\\\The Witcher 3\"

[Software\\\\Wow6432Node\\\\GOG.com\\\\Games\\\\9999] 1700000000
\"gameName\"=\"Cyberpunk 2077\"
";
        assert_eq!(
            reg_lookup(reg, r"software\valve\steam", "steampath").as_deref(),
            Some(r"C:\Program Files (x86)\Steam")
        );
        assert_eq!(reg_lookup(reg, r"Software\Valve\Steam", "Missing"), None);
        let mut keys = reg_subkeys(reg, r"Software\Wow6432Node\GOG.com\Games");
        keys.sort();
        assert_eq!(keys, vec!["1207664663", "9999"]);
    }

    #[test]
    fn prefixes_under_flat_and_heroic_pfx() {
        let root = temp_dir("prefixes");
        std::fs::create_dir_all(root.join("Flat/drive_c")).unwrap();
        std::fs::create_dir_all(root.join("Heroic game/pfx/drive_c")).unwrap();
        std::fs::create_dir_all(root.join("not a bottle")).unwrap();

        let mut found: Vec<String> = prefixes_under(&root, "CrossOver")
            .into_iter()
            .map(|b| b.prefix.file_name().unwrap().to_string_lossy().into_owned())
            .collect();
        found.sort();
        assert_eq!(found, vec!["Flat", "pfx"]);
        assert_eq!(
            Bottle::new(root.join("Flat"), "Wine").name(),
            "Flat"
        );
        let _ = std::fs::remove_dir_all(root);
    }

    #[test]
    fn file_url_decodes_spaces_and_paths() {
        assert_eq!(
            file_url("file:///Users/test/My%20Games/witcher3.exe"),
            Some(PathBuf::from("/Users/test/My Games/witcher3.exe"))
        );
        assert_eq!(file_url("/abs/path"), Some(PathBuf::from("/abs/path")));
        assert_eq!(file_url(""), None);
    }

    #[test]
    fn walk_insensitive_finds_mixed_case() {
        let root = temp_dir("walk");
        std::fs::create_dir_all(root.join("MixedCase")).unwrap();
        let resolved = walk_insensitive(&root, &["mixedcase", "sub"]);
        assert!(resolved.parent().unwrap().is_dir());
        assert_eq!(resolved.file_name().unwrap(), "sub");
        if !root.join("mixedcase").exists() {
            assert_eq!(resolved, root.join("MixedCase").join("sub"));
        }
        let _ = std::fs::remove_dir_all(root);
    }
}
