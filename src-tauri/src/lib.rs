//! Tauri v2 desktop shell entry module.

pub mod commands;
pub mod state;

use std::sync::atomic::Ordering;

use tauri::Manager;

use crate::state::AppState;

pub fn run() {
    tauri::Builder::default()
        .manage(AppState::default())
        .plugin(tauri_plugin_dialog::init())
        .plugin(tauri_plugin_opener::init())
        .setup(|app| {
            // Register tauri-plugin-updater only when `plugins.updater` is configured in
            // `tauri.conf.json`; local/portable builds without signing pubkey config fall
            // back cleanly to GitHub Releases version checks.
            if app
                .config()
                .plugins
                .0
                .get("updater")
                .is_some_and(|v| !v.is_null())
            {
                match app.handle().plugin(tauri_plugin_updater::Builder::new().build()) {
                    Ok(()) => {
                        app.state::<AppState>()
                            .updater_enabled
                            .store(true, Ordering::Relaxed);
                    }
                    Err(e) => {
                        tracing::warn!("updater plugin disabled: {e}");
                    }
                }
            }
            Ok(())
        })
        .invoke_handler(tauri::generate_handler![
            commands::get_app_info,
            commands::detect_games,
            commands::identify_game,
            commands::get_install_status,
            commands::load_options,
            commands::save_options,
            commands::reset_options,
            commands::list_profiles,
            commands::save_profile,
            commands::delete_profile,
            commands::get_fonts_info,
            commands::get_font_glyphs,
            commands::get_font_family_glyphs,
            commands::get_preview_scenes_assets,
            commands::list_compat_mods,
            commands::get_compat_status,
            commands::list_custom_sheets_stats,
            commands::add_custom_sheet,
            commands::precheck_install_conflicts,
            commands::install_mod,
            commands::export_mod,
            commands::export_compat_patch,
            commands::uninstall_mod,
            commands::check_coverage,
            commands::cancel_operation,
            commands::open_folder,
            commands::build_search_index,
            commands::query_translations,
            commands::get_report_categories,
            commands::diagnose_quick_fixes,
            commands::validate_report,
            commands::collect_report_details,
            commands::prepare_report_attachment,
            commands::submit_report,
            commands::check_update_info,
            commands::install_app_update,
            commands::get_survey_state,
            commands::submit_survey_vote,
            commands::mark_survey_seen,
        ])
        .run(tauri::generate_context!())
        .expect("error while running ThaiW3Setup");
}
