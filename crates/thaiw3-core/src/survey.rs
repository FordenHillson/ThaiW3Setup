//! Anonymous community survey state, machine-hash identity, and Supabase RPC client.

use std::collections::{BTreeMap, BTreeSet};
use std::fs;
use std::path::PathBuf;
use std::time::Duration;

use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};
use uuid::Uuid;

use crate::net;
use crate::osutil::{MACOS, WINDOWS};
use crate::paths::app_data_dir;
use crate::VERSION;

pub const SURVEY_ID: &str = "dlc-songs-of-the-past";
pub const CHOICE_COMMUNITY_MANUAL: &str = "community_manual";
pub const CHOICE_AI_DAY1: &str = "ai_day1";

/// Supabase Project URL (e.g. "https://xxxxxxxxxxxx.supabase.co").
/// Leave empty until your Supabase project is ready; can also be overridden via
/// `THAIW3_SURVEY_SUPABASE_URL` at compile time or runtime.
pub const DEFAULT_SUPABASE_URL: &str = "https://ajyugyrbkcwogosrbuzo.supabase.co";

/// Supabase Publishable / Anon key (safe to embed in desktop client; protected by RLS + RPCs).
/// Can also be overridden via `THAIW3_SURVEY_SUPABASE_ANON_KEY` at compile time or runtime.
pub const DEFAULT_SUPABASE_ANON_KEY: &str = "sb_publishable_6e7v4XVMgtmm6EYGfAQCBQ_zOM2DGCi";

const STATE_FILE: &str = "survey.json";
const SURVEY_HASH_PREFIX: &str = "thaiw3setup:survey";

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct SurveyCounts {
    pub community_manual: u64,
    pub ai_day1: u64,
    pub total: u64,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct SurveyStateDto {
    pub survey_id: String,
    pub configured: bool,
    pub is_open: bool,
    pub seen: bool,
    pub should_auto_popup: bool,
    pub my_choice: Option<String>,
    pub counts: Option<SurveyCounts>,
}

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
#[serde(default)]
struct LocalSurveyState {
    seen_surveys: BTreeSet<String>,
    choices: BTreeMap<String, String>,
    fallback_device_id: Option<String>,
}

#[derive(Debug, Deserialize)]
struct RpcSurveyCounts {
    #[serde(default)]
    community_manual: u64,
    #[serde(default)]
    ai_day1: u64,
    #[serde(default)]
    total: u64,
}

#[derive(Debug, Deserialize)]
struct RpcSurveyResponse {
    #[serde(default)]
    survey_id: String,
    #[serde(default)]
    is_open: bool,
    #[serde(default)]
    my_choice: Option<String>,
    #[serde(default)]
    counts: Option<RpcSurveyCounts>,
}

#[derive(Debug, Deserialize)]
struct SupabaseErrorBody {
    #[serde(default)]
    message: String,
    #[serde(default)]
    details: String,
    #[serde(default)]
    hint: String,
}

fn state_path() -> PathBuf {
    app_data_dir().join(STATE_FILE)
}

fn load_local_state() -> LocalSurveyState {
    let path = state_path();
    let Ok(raw) = fs::read_to_string(&path) else {
        return LocalSurveyState::default();
    };
    serde_json::from_str(&raw).unwrap_or_default()
}

fn save_local_state(state: &LocalSurveyState) -> Result<(), String> {
    let path = state_path();
    if let Some(parent) = path.parent() {
        fs::create_dir_all(parent).map_err(|e| format!("สร้างโฟลเดอร์เก็บข้อมูลไม่สำเร็จ: {e}"))?;
    }
    let json = serde_json::to_string_pretty(state)
        .map_err(|e| format!("แปลงข้อมูลแบบสอบถามไม่สำเร็จ: {e}"))?;
    fs::write(&path, json).map_err(|e| format!("บันทึกสถานะแบบสอบถามไม่สำเร็จ: {e}"))?;
    Ok(())
}

fn resolve_setting(runtime_key: &str, compile_val: Option<&str>, default_val: &str) -> String {
    if let Ok(v) = std::env::var(runtime_key) {
        let trimmed = v.trim();
        if !trimmed.is_empty() {
            return trimmed.to_string();
        }
    }
    if let Some(v) = compile_val {
        let trimmed = v.trim();
        if !trimmed.is_empty() {
            return trimmed.to_string();
        }
    }
    default_val.trim().to_string()
}

fn supabase_config() -> Option<(String, String)> {
    let url = resolve_setting(
        "THAIW3_SURVEY_SUPABASE_URL",
        option_env!("THAIW3_SURVEY_SUPABASE_URL"),
        DEFAULT_SUPABASE_URL,
    );
    let anon_key = resolve_setting(
        "THAIW3_SURVEY_SUPABASE_ANON_KEY",
        option_env!("THAIW3_SURVEY_SUPABASE_ANON_KEY"),
        DEFAULT_SUPABASE_ANON_KEY,
    );
    let clean_url = url.trim_end_matches('/').to_string();
    if clean_url.is_empty() || anon_key.is_empty() {
        None
    } else {
        Some((clean_url, anon_key))
    }
}

/// Validate that a choice string is one of the two supported survey options.
pub fn validate_choice(choice: &str) -> Result<(), String> {
    if choice == CHOICE_COMMUNITY_MANUAL || choice == CHOICE_AI_DAY1 {
        Ok(())
    } else {
        Err("ตัวเลือกแบบสอบถามไม่ถูกต้อง".to_string())
    }
}

/// Compute an anonymous, one-way 64-character lowercase SHA-256 hex digest for a device ID.
pub fn hash_device_id(survey_id: &str, raw_id: &str) -> String {
    let normalized = raw_id.trim().to_ascii_lowercase();
    let payload = format!("{SURVEY_HASH_PREFIX}:{survey_id}:v1:{normalized}");
    let digest = Sha256::digest(payload.as_bytes());
    let mut out = String::with_capacity(digest.len() * 2);
    for byte in digest {
        use std::fmt::Write as _;
        let _ = write!(out, "{byte:02x}");
    }
    out
}

#[cfg(windows)]
fn os_machine_id() -> Option<String> {
    use winreg::enums::{HKEY_LOCAL_MACHINE, KEY_READ, KEY_WOW64_64KEY};
    let hklm = winreg::RegKey::predef(HKEY_LOCAL_MACHINE);
    let subkey = r"SOFTWARE\Microsoft\Cryptography";
    let key = hklm
        .open_subkey_with_flags(subkey, KEY_READ | KEY_WOW64_64KEY)
        .or_else(|_| hklm.open_subkey(subkey))
        .ok()?;
    let val: String = key.get_value("MachineGuid").ok()?;
    let trimmed = val.trim();
    if trimmed.is_empty() {
        None
    } else {
        Some(trimmed.to_string())
    }
}

#[cfg(target_os = "macos")]
fn os_machine_id() -> Option<String> {
    let output = std::process::Command::new("ioreg")
        .args(["-rd1", "-c", "IOPlatformExpertDevice"])
        .output()
        .ok()?;
    if !output.status.success() {
        return None;
    }
    let stdout = String::from_utf8_lossy(&output.stdout);
    for line in stdout.lines() {
        if line.contains("IOPlatformUUID") {
            let parts: Vec<&str> = line.split('"').collect();
            if let Some(uuid) = parts.iter().rev().find(|s| s.contains('-')) {
                let trimmed = uuid.trim();
                if !trimmed.is_empty() {
                    return Some(trimmed.to_string());
                }
            }
        }
    }
    None
}

#[cfg(not(any(windows, target_os = "macos")))]
fn os_machine_id() -> Option<String> {
    None
}

fn device_hash_for(survey_id: &str, local: &mut LocalSurveyState) -> String {
    if let Some(raw) = os_machine_id() {
        return hash_device_id(survey_id, &raw);
    }
    let fallback = match local.fallback_device_id.as_deref() {
        Some(existing) if !existing.trim().is_empty() => existing.to_string(),
        _ => {
            let generated = Uuid::new_v4().to_string();
            local.fallback_device_id = Some(generated.clone());
            let _ = save_local_state(local);
            generated
        }
    };
    hash_device_id(survey_id, &fallback)
}

fn os_label() -> &'static str {
    if WINDOWS {
        "windows"
    } else if MACOS {
        "macos"
    } else {
        "other"
    }
}

/// Map Supabase / PostgREST error payloads into friendly Thai messages.
pub fn parse_supabase_error(status: u16, body: &str) -> String {
    let parsed = serde_json::from_str::<SupabaseErrorBody>(body).ok();
    let combined = match parsed {
        Some(err) => format!("{} {} {}", err.message, err.details, err.hint),
        None => body.to_string(),
    };
    let upper = combined.to_ascii_uppercase();
    if upper.contains("SURVEY_CLOSED") {
        return "แบบสอบถามนี้ปิดรับความคิดเห็นแล้ว".to_string();
    }
    if upper.contains("RATE_LIMITED") || status == 429 {
        return "มีการส่งคำตอบบ่อยเกินไป กรุณารอสักครู่แล้วลองใหม่อีกครั้ง".to_string();
    }
    if upper.contains("INVALID_CHOICE") {
        return "ตัวเลือกแบบสอบถามไม่ถูกต้อง".to_string();
    }
    format!("เชื่อมต่อระบบแบบสอบถามไม่สำเร็จ (HTTP {status})")
}

fn call_rpc<P: Serialize>(
    url: &str,
    anon_key: &str,
    fn_name: &str,
    payload: &P,
    timeout_secs: u64,
) -> Result<RpcSurveyResponse, String> {
    let endpoint = format!("{url}/rest/v1/rpc/{fn_name}");
    let mut req = net::client()
        .post(&endpoint)
        .header("apikey", anon_key)
        .header("Content-Type", "application/json")
        .json(payload)
        .timeout(Duration::from_secs(timeout_secs));
    if !anon_key.starts_with("sb_publishable_") {
        req = req.header("Authorization", format!("Bearer {anon_key}"));
    }
    let resp = req
        .send()
        .map_err(|e| format!("ไม่สามารถเชื่อมต่อเซิร์ฟเวอร์แบบสอบถามได้: {e}"))?;

    let status = resp.status().as_u16();
    let text = resp
        .text()
        .map_err(|e| format!("อ่านข้อมูลตอบกลับจากเซิร์ฟเวอร์ไม่สำเร็จ: {e}"))?;

    if !(200..300).contains(&status) {
        return Err(parse_supabase_error(status, &text));
    }

    serde_json::from_str::<RpcSurveyResponse>(&text)
        .map_err(|e| format!("ข้อมูลแบบสอบถามจากเซิร์ฟเวอร์ไม่ถูกต้อง: {e}"))
}

fn map_counts(raw: Option<RpcSurveyCounts>) -> Option<SurveyCounts> {
    raw.map(|c| SurveyCounts {
        community_manual: c.community_manual,
        ai_day1: c.ai_day1,
        total: c.total,
    })
}

/// Mark a survey as seen locally so the startup auto-popup does not reappear.
pub fn mark_seen(survey_id: &str) -> Result<(), String> {
    let mut local = load_local_state();
    if local.seen_surveys.insert(survey_id.to_string()) {
        save_local_state(&local)?;
    }
    Ok(())
}

/// Fetch survey state from Supabase and synchronize local seen/choice cache.
pub fn fetch_state(survey_id: &str) -> Result<SurveyStateDto, String> {
    let cfg = supabase_config();
    fetch_state_with_config(
        survey_id,
        cfg.as_ref().map(|(u, k)| (u.as_str(), k.as_str())),
    )
}

fn fetch_state_with_config(
    survey_id: &str,
    config: Option<(&str, &str)>,
) -> Result<SurveyStateDto, String> {
    let mut local = load_local_state();
    let seen = local.seen_surveys.contains(survey_id);
    let cached_choice = local.choices.get(survey_id).cloned();

    let Some((url, anon_key)) = config else {
        return Ok(SurveyStateDto {
            survey_id: survey_id.to_string(),
            configured: false,
            is_open: false,
            seen,
            should_auto_popup: false,
            my_choice: cached_choice,
            counts: None,
        });
    };

    let device_hash = device_hash_for(survey_id, &mut local);
    #[derive(Serialize)]
    struct Req<'a> {
        p_survey_id: &'a str,
        p_device_hash: &'a str,
    }

    let rpc = call_rpc(
        url,
        anon_key,
        "get_survey_state",
        &Req {
            p_survey_id: survey_id,
            p_device_hash: &device_hash,
        },
        8,
    )?;

    let mut effective_seen = seen;
    if let Some(ref choice) = rpc.my_choice {
        let needs_sync = !seen || local.choices.get(survey_id) != Some(choice);
        if needs_sync {
            local.seen_surveys.insert(survey_id.to_string());
            local.choices.insert(survey_id.to_string(), choice.clone());
            let _ = save_local_state(&local);
        }
        effective_seen = true;
    }

    let should_auto_popup = rpc.is_open && !effective_seen && rpc.my_choice.is_none();

    Ok(SurveyStateDto {
        survey_id: if rpc.survey_id.is_empty() {
            survey_id.to_string()
        } else {
            rpc.survey_id
        },
        configured: true,
        is_open: rpc.is_open,
        seen: effective_seen,
        should_auto_popup,
        my_choice: rpc.my_choice,
        counts: map_counts(rpc.counts),
    })
}

/// Submit or update this device's vote for `survey_id`, returning updated real counts.
pub fn submit_vote(survey_id: &str, choice: &str) -> Result<SurveyStateDto, String> {
    let cfg = supabase_config();
    submit_vote_with_config(
        survey_id,
        choice,
        cfg.as_ref().map(|(u, k)| (u.as_str(), k.as_str())),
    )
}

fn submit_vote_with_config(
    survey_id: &str,
    choice: &str,
    config: Option<(&str, &str)>,
) -> Result<SurveyStateDto, String> {
    validate_choice(choice)?;

    let Some((url, anon_key)) = config else {
        return Err("ยังไม่ได้ตั้งค่าการเชื่อมต่อแบบสอบถาม (Supabase URL / Anon Key)".to_string());
    };

    let mut local = load_local_state();
    let device_hash = device_hash_for(survey_id, &mut local);

    #[derive(Serialize)]
    struct Req<'a> {
        p_survey_id: &'a str,
        p_device_hash: &'a str,
        p_choice: &'a str,
        p_app_version: &'a str,
        p_os: &'a str,
    }

    let rpc = call_rpc(
        url,
        anon_key,
        "submit_survey_vote",
        &Req {
            p_survey_id: survey_id,
            p_device_hash: &device_hash,
            p_choice: choice,
            p_app_version: VERSION,
            p_os: os_label(),
        },
        12,
    )?;

    let saved_choice = rpc.my_choice.clone().unwrap_or_else(|| choice.to_string());
    local.seen_surveys.insert(survey_id.to_string());
    local
        .choices
        .insert(survey_id.to_string(), saved_choice.clone());
    save_local_state(&local)?;

    Ok(SurveyStateDto {
        survey_id: if rpc.survey_id.is_empty() {
            survey_id.to_string()
        } else {
            rpc.survey_id
        },
        configured: true,
        is_open: rpc.is_open,
        seen: true,
        should_auto_popup: false,
        my_choice: Some(saved_choice),
        counts: map_counts(rpc.counts),
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::paths::TEST_ENV_LOCK;
    use std::env;

    #[test]
    fn hash_device_id_is_deterministic_and_64_hex() {
        let h1 = hash_device_id(SURVEY_ID, "  ABC-123-DEF  ");
        let h2 = hash_device_id(SURVEY_ID, "abc-123-def");
        assert_eq!(h1, h2);
        assert_eq!(h1.len(), 64);
        assert!(h1
            .chars()
            .all(|c| c.is_ascii_digit() || ('a'..='f').contains(&c)));

        let h_other_survey = hash_device_id("another-survey", "abc-123-def");
        let h_other_id = hash_device_id(SURVEY_ID, "xyz-999");
        assert_ne!(h1, h_other_survey);
        assert_ne!(h1, h_other_id);
    }

    #[test]
    fn validate_choice_accepts_known_and_rejects_other() {
        assert!(validate_choice(CHOICE_COMMUNITY_MANUAL).is_ok());
        assert!(validate_choice(CHOICE_AI_DAY1).is_ok());
        assert!(validate_choice("").is_err());
        assert!(validate_choice("something_else").is_err());
    }

    #[test]
    fn parse_supabase_error_maps_known_codes() {
        let closed = parse_supabase_error(400, r#"{"message":"SURVEY_CLOSED"}"#);
        assert!(closed.contains("ปิดรับความคิดเห็น"));

        let limited = parse_supabase_error(400, r#"{"message":"RATE_LIMITED"}"#);
        assert!(limited.contains("บ่อยเกินไป"));

        let http_429 = parse_supabase_error(429, "too many requests");
        assert!(http_429.contains("บ่อยเกินไป"));

        let generic = parse_supabase_error(500, "internal error");
        assert!(generic.contains("HTTP 500"));
    }

    #[test]
    fn local_state_and_unconfigured_fetch_roundtrip() {
        let _guard = TEST_ENV_LOCK.lock().unwrap();
        let temp_root = env::temp_dir().join(format!("thaiw3_survey_test_{}", std::process::id()));
        let _ = fs::remove_dir_all(&temp_root);

        let prev_data = env::var_os("THAIW3SETUP_DATA");
        let prev_url = env::var_os("THAIW3_SURVEY_SUPABASE_URL");
        let prev_key = env::var_os("THAIW3_SURVEY_SUPABASE_ANON_KEY");

        // Safety: serialized by TEST_ENV_LOCK across unit tests.
        unsafe {
            env::set_var("THAIW3SETUP_DATA", &temp_root);
            env::remove_var("THAIW3_SURVEY_SUPABASE_URL");
            env::remove_var("THAIW3_SURVEY_SUPABASE_ANON_KEY");
        }

        assert!(supabase_config().is_some());

        let initial =
            fetch_state_with_config(SURVEY_ID, None).expect("unconfigured fetch_state should succeed");
        assert!(!initial.configured);
        assert!(!initial.is_open);
        assert!(!initial.seen);
        assert!(!initial.should_auto_popup);
        assert_eq!(initial.my_choice, None);
        assert_eq!(initial.counts, None);

        mark_seen(SURVEY_ID).expect("mark_seen should persist");
        let after_seen = fetch_state_with_config(SURVEY_ID, None)
            .expect("fetch_state after mark_seen should succeed");
        assert!(after_seen.seen);
        assert!(!after_seen.should_auto_popup);

        let err = submit_vote_with_config(SURVEY_ID, CHOICE_COMMUNITY_MANUAL, None)
            .expect_err("submit without Supabase config must return error");
        assert!(err.contains("Supabase"));

        match prev_data {
            Some(v) => unsafe { env::set_var("THAIW3SETUP_DATA", v) },
            None => unsafe { env::remove_var("THAIW3SETUP_DATA") },
        }
        match prev_url {
            Some(v) => unsafe { env::set_var("THAIW3_SURVEY_SUPABASE_URL", v) },
            None => unsafe { env::remove_var("THAIW3_SURVEY_SUPABASE_URL") },
        }
        match prev_key {
            Some(v) => unsafe { env::set_var("THAIW3_SURVEY_SUPABASE_ANON_KEY", v) },
            None => unsafe { env::remove_var("THAIW3_SURVEY_SUPABASE_ANON_KEY") },
        }
        let _ = fs::remove_dir_all(&temp_root);
    }
}
