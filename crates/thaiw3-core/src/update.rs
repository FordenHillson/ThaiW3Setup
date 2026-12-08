//! Check GitHub Releases for a newer version and pick the platform-appropriate archive.

use std::sync::LazyLock;

use regex::Regex;
use serde::{Deserialize, Serialize};
use serde_json::Value as JsonValue;

use crate::net;
use crate::osutil::MACOS;
use crate::VERSION;

pub const REPO: &str = "FordenHillson/ThaiW3Setup";
pub const MAC_TAG: &str = "macos";
pub const LATEST_URL: &str = "https://api.github.com/repos/FordenHillson/ThaiW3Setup/releases/latest";
pub const RELEASES_API: &str = "https://api.github.com/repos/FordenHillson/ThaiW3Setup/releases?per_page=30";
pub const RELEASES_URL: &str = "https://github.com/FordenHillson/ThaiW3Setup/releases";

static DIGITS_RE: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"\d+").expect("valid digits regex"));

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ReleaseInfo {
    pub version: String,
    pub notes: String,
    pub download_url: String,
    pub page_url: String,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Asset {
    pub name: String,
    pub download_url: String,
}

/// Parse up to 4 numeric components from a version string (e.g. `"v1.10.0"` -> `[1, 10, 0]`).
pub fn parse_version(tag: &str) -> Vec<u32> {
    let nums: Vec<u32> = DIGITS_RE
        .find_iter(tag)
        .filter_map(|m| m.as_str().parse::<u32>().ok())
        .take(4)
        .collect();
    if nums.is_empty() {
        vec![0]
    } else {
        nums
    }
}

#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord)]
enum PreIdent {
    Num(u32),
    Text(String),
}

fn version_sort_key(tag: &str) -> (Vec<u32>, bool, Vec<PreIdent>) {
    let trimmed = tag.trim().trim_start_matches(['v', 'V']);
    let without_build = trimmed.split_once('+').map(|(a, _)| a).unwrap_or(trimmed);
    let (core_str, pre_str) = match without_build.split_once('-') {
        Some((before, after)) if before.bytes().any(|b| b.is_ascii_digit()) => {
            (before, Some(after))
        }
        _ => (without_build, None),
    };

    let core_nums = parse_version(core_str);
    let Some(pre) = pre_str.filter(|s| !s.is_empty()) else {
        return (core_nums, true, Vec::new());
    };

    let idents = pre
        .split('.')
        .filter(|p| !p.is_empty())
        .map(|part| {
            if part.bytes().all(|b| b.is_ascii_digit()) {
                if let Ok(n) = part.parse::<u32>() {
                    return PreIdent::Num(n);
                }
            }
            PreIdent::Text(part.to_ascii_lowercase())
        })
        .collect();

    (core_nums, false, idents)
}

/// Pick the `.zip` asset matching the current OS (`macos` tag iff `macos` is true).
pub fn pick_download_for_os(assets: &[Asset], is_macos: bool) -> String {
    for asset in assets {
        let lower = asset.name.to_ascii_lowercase();
        if lower.ends_with(".zip") && lower.contains(MAC_TAG) == is_macos {
            return asset.download_url.clone();
        }
    }
    String::new()
}

pub fn pick_download(assets: &[Asset]) -> String {
    pick_download_for_os(assets, MACOS)
}

pub(crate) fn parse_release_value(val: &JsonValue, is_macos: bool) -> Option<ReleaseInfo> {
    let obj = val.as_object()?;
    let tag = obj.get("tag_name").and_then(|v| v.as_str()).unwrap_or("");
    let version = tag.trim_start_matches('v').to_string();
    let notes = obj
        .get("body")
        .and_then(|v| v.as_str())
        .unwrap_or("")
        .to_string();
    let page_url = obj
        .get("html_url")
        .and_then(|v| v.as_str())
        .unwrap_or(RELEASES_URL)
        .to_string();

    let assets: Vec<Asset> = obj
        .get("assets")
        .and_then(|v| v.as_array())
        .map(|arr| {
            arr.iter()
                .filter_map(|a| {
                    let name = a.get("name")?.as_str()?.to_string();
                    let download_url = a.get("browser_download_url")?.as_str()?.to_string();
                    Some(Asset { name, download_url })
                })
                .collect()
        })
        .unwrap_or_default();

    let dl = pick_download_for_os(&assets, is_macos);
    if is_macos && dl.is_empty() {
        return None;
    }

    Some(ReleaseInfo {
        version,
        notes,
        download_url: if dl.is_empty() {
            RELEASES_URL.to_string()
        } else {
            dl
        },
        page_url,
    })
}

pub(crate) fn select_latest_from_json(
    latest_json: Option<&JsonValue>,
    releases_json: Option<&JsonValue>,
    is_macos: bool,
) -> Option<ReleaseInfo> {
    if !is_macos {
        if let Some(val) = latest_json {
            return parse_release_value(val, false);
        }
        return None;
    }

    let arr = releases_json?.as_array()?;
    let mut best: Option<((Vec<u32>, bool, Vec<PreIdent>), ReleaseInfo)> = None;
    for rel in arr {
        if rel.get("draft").and_then(|v| v.as_bool()).unwrap_or(false) {
            continue;
        }
        let Some(info) = parse_release_value(rel, true) else {
            continue;
        };
        let key = version_sort_key(&info.version);
        if best.as_ref().is_none_or(|(b_key, _)| key > *b_key) {
            best = Some((key, info));
        }
    }
    best.map(|(_, info)| info)
}

fn fetch_json(url: &str) -> Result<JsonValue, String> {
    let bytes = net::get_bytes(url, "ThaiW3Setup", 5).map_err(|e| e.to_string())?;
    serde_json::from_slice(&bytes).map_err(|e| e.to_string())
}

pub fn fetch_latest() -> Option<ReleaseInfo> {
    if !MACOS {
        let val = fetch_json(LATEST_URL).ok()?;
        return select_latest_from_json(Some(&val), None, false);
    }
    let val = fetch_json(RELEASES_API).ok()?;
    select_latest_from_json(None, Some(&val), true)
}

pub fn is_newer(remote: &str, local: &str) -> bool {
    version_sort_key(remote) > version_sort_key(local)
}

pub fn check_for_update() -> Option<ReleaseInfo> {
    let info = fetch_latest()?;
    if is_newer(&info.version, VERSION) {
        Some(info)
    } else {
        None
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn asset(name: &str, url: &str) -> Asset {
        Asset {
            name: name.to_string(),
            download_url: url.to_string(),
        }
    }

    #[test]
    fn pick_download_matches_target_platform() {
        let win = asset("ThaiW3Setup-0.5.0.zip", "https://x/win.zip");
        let mac = asset("ThaiW3Setup-macos-arm64-0.5.0.zip", "https://x/mac.zip");
        let txt = asset("ThaiW3Setup-0.5.0.zip.sha256", "https://x/sum");

        for (is_mac, ours, other) in [(true, &mac, &win), (false, &win, &mac)] {
            assert_eq!(
                pick_download_for_os(&[txt.clone(), win.clone(), mac.clone()], is_mac),
                ours.download_url
            );
            assert_eq!(
                pick_download_for_os(&[mac.clone(), win.clone()], is_mac),
                ours.download_url
            );
            assert_eq!(pick_download_for_os(&[other.clone()], is_mac), "");
            assert_eq!(pick_download_for_os(&[txt.clone()], is_mac), "");
            assert_eq!(pick_download_for_os(&[], is_mac), "");
        }
    }

    #[test]
    fn release_selection_windows_vs_macos() {
        let releases = serde_json::json!([
            {
                "tag_name": "v9.9.11",
                "body": "draft",
                "html_url": "https://x/tag/v9.9.11",
                "draft": true,
                "prerelease": false,
                "assets": [{"name": "ThaiW3Setup-macos-arm64-9.9.11.zip", "browser_download_url": "https://x/mac11.zip"}]
            },
            {
                "tag_name": "v9.9.10",
                "body": "pre",
                "html_url": "https://x/tag/v9.9.10",
                "draft": false,
                "prerelease": true,
                "assets": [{"name": "ThaiW3Setup-macos-arm64-9.9.10.zip", "browser_download_url": "https://x/mac10.zip"}]
            },
            {
                "tag_name": "v9.9.9",
                "body": "stable",
                "html_url": "https://x/tag/v9.9.9",
                "draft": false,
                "prerelease": false,
                "assets": [{"name": "ThaiW3Setup-9.9.9.zip", "browser_download_url": "https://x/win9.zip"}]
            }
        ]);

        // macOS picks highest non-draft with mac asset (9.9.10)
        let mac_best = select_latest_from_json(None, Some(&releases), true).unwrap();
        assert_eq!(mac_best.version, "9.9.10");
        assert_eq!(mac_best.download_url, "https://x/mac10.zip");

        // Windows picks /releases/latest directly
        let latest_win = &releases[2];
        let win_best = select_latest_from_json(Some(latest_win), None, false).unwrap();
        assert_eq!(win_best.version, "9.9.9");
        assert_eq!(win_best.download_url, "https://x/win9.zip");
    }

    #[test]
    fn version_comparison_and_sorting() {
        assert_eq!(parse_version("v1.2.3"), vec![1, 2, 3]);
        assert!(parse_version("1.10.0") > parse_version("1.9.9"));
        assert_eq!(parse_version("nonsense"), vec![0]);
        assert!(is_newer("1.0.0", "0.6.4"));
        assert!(!is_newer("0.6.4", "1.0.0"));

        // SemVer pre-release ordering
        assert!(is_newer("1.0.0-alpha.1", "0.6.4"));
        assert!(is_newer("1.0.0-alpha.2", "1.0.0-alpha.1"));
        assert!(!is_newer("1.0.0-alpha.1", "1.0.0-alpha.2"));
        assert!(is_newer("1.0.0-alpha.10", "1.0.0-alpha.2"));
        assert!(is_newer("1.0.0-beta.1", "1.0.0-alpha.2"));
        assert!(is_newer("1.0.0", "1.0.0-alpha.2"));
        assert!(!is_newer("1.0.0-alpha.2", "1.0.0"));
        assert!(!is_newer("macos-preview-0.4.8", "0.6.4"));
        assert!(is_newer("0.6.4", "macos-preview-0.4.8"));
    }
}
