//! Shared mutable runtime state managed by Tauri.

use std::collections::HashMap;
use std::sync::atomic::AtomicBool;
use std::sync::{Arc, Mutex};

use thaiw3_core::progress::CancelToken;
use thaiw3_core::report_guide::Attachment;
use thaiw3_core::search::SearchIndex;
use thaiw3_core::swf_font::{FontFamilyAtlas, FontGlyphAtlas};

#[derive(Default)]
pub struct AppState {
    pub active_cancel: Mutex<Option<CancelToken>>,
    pub search_index: Mutex<Option<Arc<SearchIndex>>>,
    pub report_details: Mutex<Option<String>>,
    pub attachment_cache: Mutex<HashMap<String, Attachment>>,
    pub font_atlas_cache: Mutex<HashMap<String, FontGlyphAtlas>>,
    pub font_family_cache: Mutex<HashMap<String, FontFamilyAtlas>>,
    pub updater_enabled: AtomicBool,
}

impl AppState {
    pub fn start_operation(&self) -> Result<CancelToken, String> {
        let mut guard = self
            .active_cancel
            .lock()
            .map_err(|_| "lock poisoned".to_string())?;
        if guard.as_ref().is_some_and(|t| !t.is_cancelled()) {
            return Err("มีงานที่กำลังทำงานอยู่ กรุณารอสักครู่หรือกดยกเลิกก่อน".to_string());
        }
        let token = CancelToken::new();
        *guard = Some(token.clone());
        Ok(token)
    }

    pub fn finish_operation(&self) {
        if let Ok(mut guard) = self.active_cancel.lock() {
            *guard = None;
        }
    }

    pub fn cancel_active(&self) -> bool {
        if let Ok(guard) = self.active_cancel.lock() {
            if let Some(ref token) = *guard {
                token.cancel();
                return true;
            }
        }
        false
    }
}

pub struct OperationGuard<'a> {
    state: &'a AppState,
    pub token: CancelToken,
}

impl<'a> OperationGuard<'a> {
    pub fn acquire(state: &'a AppState) -> Result<Self, String> {
        let token = state.start_operation()?;
        Ok(Self { state, token })
    }
}

impl Drop for OperationGuard<'_> {
    fn drop(&mut self) {
        self.state.finish_operation();
    }
}
