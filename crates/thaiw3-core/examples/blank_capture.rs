//! Build or remove the temporary `mod0000_BlankCapture` mod with invisible glyphs
//! so in-game UI boxes keep their exact dimensions without any rendered text.

use std::env;
use std::fs;
use std::path::PathBuf;
use std::process;

use thaiw3_core::assets::{font_files, write_mod_content};
use thaiw3_core::bundle::BundleFile;
use thaiw3_core::game_detect::find_games;
use thaiw3_core::swf_font::blank_glyphs;

const MOD_NAME: &str = "mod0000_BlankCapture";

fn parse_args() -> (Option<PathBuf>, String, bool) {
    let mut game: Option<PathBuf> = None;
    let mut font = "CSPraKas".to_string();
    let mut remove = false;

    let mut args = env::args().skip(1);
    while let Some(arg) = args.next() {
        match arg.as_str() {
            "--game" => {
                if let Some(v) = args.next() {
                    game = Some(PathBuf::from(v));
                }
            }
            "--font" => {
                if let Some(v) = args.next() {
                    font = v;
                }
            }
            "--remove" => {
                remove = true;
            }
            other => {
                eprintln!("Unknown argument: {other}");
                process::exit(2);
            }
        }
    }
    (game, font, remove)
}

fn resolve_game(explicit: Option<PathBuf>) -> PathBuf {
    if let Some(p) = explicit {
        return p;
    }
    let games = find_games();
    games
        .into_iter()
        .find(|g| g.supported())
        .map(|g| g.path)
        .unwrap_or_else(|| {
            eprintln!("Could not auto-detect supported Witcher 3 directory; pass --game <path>");
            process::exit(1);
        })
}

fn main() {
    let (game_arg, font, remove) = parse_args();
    let game_dir = resolve_game(game_arg);
    let mod_dir = game_dir.join("mods").join(MOD_NAME);

    if remove {
        if mod_dir.exists() {
            fs::remove_dir_all(&mod_dir).unwrap_or_else(|e| {
                eprintln!("Failed to remove {}: {e}", mod_dir.display());
                process::exit(1);
            });
            println!("Removed {}", mod_dir.display());
        } else {
            println!("Not installed: {}", mod_dir.display());
        }
        return;
    }

    let files = font_files(&font).unwrap_or_else(|e| {
        eprintln!("Failed to load font {font}: {e}");
        process::exit(1);
    });
    let blanked: Vec<BundleFile> = files
        .into_iter()
        .map(|f| {
            let data = blank_glyphs(&f.data).unwrap_or_else(|e| {
                eprintln!("Failed to blank glyphs in {}: {e}", f.path,);
                process::exit(1);
            });
            BundleFile { path: f.path, data }
        })
        .collect();

    let content_dir = mod_dir.join("content");
    write_mod_content(&content_dir, &blanked).unwrap_or_else(|e| {
        eprintln!("Failed to write mod content at {}: {e}", content_dir.display());
        process::exit(1);
    });
    println!("Installed invisible-glyph capture mod at {}", mod_dir.display());
}
