//! Translate the pre-menu recap cutscene via `mainRecapMoviesMenu.ws` without touching the USM.

use std::fs;
use std::path::{Path, PathBuf};
use std::sync::OnceLock;

use regex::{NoExpand, Regex};
use thiserror::Error;

use crate::assets::storybook_bundle;
use crate::bundle::{iter_bundle, read_bundle};

pub const RECAP_MENU_REL: &str = "scripts/game/gui/main_menu/mainRecapMoviesMenu.ws";
pub const RECAP_USM_SUBS_EN: &str = "movies\\cutscenes\\gamestart\\subs\\recap_wip_en.subs";
pub const RECAP_USM_SUBS_TR: &str = "movies\\cutscenes\\gamestart\\subs\\recap_wip_tr.subs";
pub const MOVIES_BUNDLE: &str = "bundles/movies.bundle";

#[derive(Debug, Error)]
#[error("{0}")]
pub struct RecapScriptError(pub String);

fn subs_lines(data: &[u8]) -> Vec<String> {
    let units: Vec<u16> = data
        .chunks_exact(2)
        .map(|c| u16::from_le_bytes([c[0], c[1]]))
        .collect();
    let text = String::from_utf16_lossy(&units);
    let mut out = Vec::new();
    for raw in text.lines() {
        let line = raw.trim_start_matches('\u{feff}').trim();
        if line.is_empty() || line.chars().all(|c| c.is_ascii_digit()) {
            continue;
        }
        let mut parts = line.splitn(3, ", ");
        if let (Some(_), Some(_), Some(body)) = (parts.next(), parts.next(), parts.next()) {
            out.push(body.to_string());
        }
    }
    out
}

pub fn recap_pairs(content0: &Path) -> Result<Vec<(String, String)>, RecapScriptError> {
    let movies = content0.join(MOVIES_BUNDLE);
    if !movies.is_file() {
        return Err(RecapScriptError(format!("ไม่พบ {}", movies.display())));
    }
    let en_files = iter_bundle(&movies, |n, _| n == RECAP_USM_SUBS_EN)
        .map_err(|e| RecapScriptError(e.to_string()))?;
    let en_file = en_files
        .into_iter()
        .next()
        .ok_or_else(|| RecapScriptError("ไม่พบ recap_wip_en.subs ใน movies.bundle".into()))?;

    let sb_files =
        read_bundle(&storybook_bundle()).map_err(|e| RecapScriptError(e.to_string()))?;
    let th_file = sb_files
        .into_iter()
        .find(|f| f.path == RECAP_USM_SUBS_TR)
        .ok_or_else(|| RecapScriptError("ไม่พบ recap_wip_tr.subs ใน storybook.bundle".into()))?;

    let en = subs_lines(&en_file.data);
    let th = subs_lines(&th_file.data);
    if en.len() != th.len() || en.is_empty() {
        return Err(RecapScriptError(format!(
            "จำนวนบรรทัดซับไม่ตรงกัน EN={} TH={}",
            en.len(),
            th.len()
        )));
    }
    Ok(en.into_iter().zip(th).collect())
}

fn ws_escape(s: &str) -> String {
    s.replace('\\', "\\\\").replace('"', "\\\"")
}

fn mod_function(pairs: &[(String, String)]) -> String {
    let mut lines = vec![
        "\t// mod thai — map embedded EN recap subs to Thai".to_string(),
        "\tprivate function ModThaiRecapSub( subtitles : string ) : string".to_string(),
        "\t{".to_string(),
    ];
    for (en, th) in pairs {
        lines.push(format!("\t\tif( subtitles == \"{}\" )", ws_escape(en)));
        lines.push(format!("\t\t\treturn \"{}\";", ws_escape(th)));
    }
    lines.push("\t\treturn subtitles;".to_string());
    lines.push("\t}".to_string());
    lines.join("\n")
}

fn on_video_re() -> &'static Regex {
    static RE: OnceLock<Regex> = OnceLock::new();
    RE.get_or_init(|| {
        Regex::new(
            r"(?m)\tevent OnVideoSubtitles\( subtitles : string \)\s*\{\s*m_fxSetSubtitles\.InvokeSelfOneArg\( FlashArgString\( subtitles \) \);\s*\}",
        )
        .unwrap()
    })
}

pub fn patch_recap_menu_text(
    source: &str,
    pairs: &[(String, String)],
) -> Result<String, RecapScriptError> {
    let nl = if source.contains("\r\n") { "\r\n" } else { "\n" };
    let body = source.replace("\r\n", "\n");
    if body.contains("ModThaiRecapSub") {
        return Err(RecapScriptError("สคริปต์ถูกแพตช์อยู่แล้ว".into()));
    }
    let repl = format!(
        "{}\n\t\n\tevent OnVideoSubtitles( subtitles : string )\n\t{{\n\t\tm_fxSetSubtitles.InvokeSelfOneArg( FlashArgString( ModThaiRecapSub( subtitles ) ) );\n\t}}",
        mod_function(pairs)
    );
    let re = on_video_re();
    let count = re.find_iter(&body).count();
    if count != 1 {
        return Err(RecapScriptError(
            "ไม่พบ OnVideoSubtitles ใน mainRecapMoviesMenu.ws".into(),
        ));
    }
    let new = re.replace(&body, NoExpand(&repl));
    Ok(new.replace('\n', nl))
}

pub fn build_recap_menu_script(content0: &Path) -> Result<(PathBuf, Vec<u8>), RecapScriptError> {
    let rel = PathBuf::from(RECAP_MENU_REL);
    let src = content0.join(&rel);
    if !src.is_file() {
        return Err(RecapScriptError(format!("ไม่พบ {}", src.display())));
    }
    let raw = fs::read(&src).map_err(|e| RecapScriptError(e.to_string()))?;
    let (text, is_utf16_le, is_utf16_be) = if raw.starts_with(&[0xFF, 0xFE]) {
        let units: Vec<u16> = raw[2..]
            .chunks_exact(2)
            .map(|c| u16::from_le_bytes([c[0], c[1]]))
            .collect();
        (String::from_utf16_lossy(&units), true, false)
    } else if raw.starts_with(&[0xFE, 0xFF]) {
        let units: Vec<u16> = raw[2..]
            .chunks_exact(2)
            .map(|c| u16::from_be_bytes([c[0], c[1]]))
            .collect();
        (String::from_utf16_lossy(&units), false, true)
    } else {
        (String::from_utf8_lossy(&raw).into_owned(), false, false)
    };

    let patched = patch_recap_menu_text(&text, &recap_pairs(content0)?)?;
    let bytes = if is_utf16_le {
        let mut out = vec![0xFF, 0xFE];
        for u in patched.encode_utf16() {
            out.extend_from_slice(&u.to_le_bytes());
        }
        out
    } else if is_utf16_be {
        let mut out = vec![0xFE, 0xFF];
        for u in patched.encode_utf16() {
            out.extend_from_slice(&u.to_be_bytes());
        }
        out
    } else {
        patched.into_bytes()
    };
    Ok((rel, bytes))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn real_game_recap_menu_patches_if_present() {
        let content0 = Path::new(r"C:\Program Files (x86)\Steam\steamapps\common\The Witcher 3\content\content0");
        if !content0.join(RECAP_MENU_REL).is_file() {
            return;
        }
        let (rel, bytes) = build_recap_menu_script(content0).unwrap();
        assert_eq!(rel, PathBuf::from(RECAP_MENU_REL));
        let txt = String::from_utf8_lossy(&bytes);
        assert!(txt.contains("ModThaiRecapSub"));
    }
}
