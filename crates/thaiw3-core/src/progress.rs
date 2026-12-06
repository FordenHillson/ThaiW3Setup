//! Progress reporting and cooperative cancellation for long-running setup tasks.

use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::Arc;
use thiserror::Error;

#[derive(Debug, Error)]
#[error("ยกเลิกการทำงานแล้ว")]
pub struct Cancelled;

#[derive(Clone, Default)]
pub struct CancelToken(Arc<AtomicBool>);

impl CancelToken {
    pub fn new() -> Self {
        Self(Arc::new(AtomicBool::new(false)))
    }

    pub fn cancel(&self) {
        self.0.store(true, Ordering::SeqCst);
    }

    pub fn is_cancelled(&self) -> bool {
        self.0.load(Ordering::SeqCst)
    }

    pub fn check(&self) -> Result<(), Cancelled> {
        if self.is_cancelled() {
            Err(Cancelled)
        } else {
            Ok(())
        }
    }
}

pub type ProgressCallback<'a> = &'a dyn Fn(f32, &str);

pub fn noop(_fraction: f32, _message: &str) {}

/// Map a sub-task's `0.0..=1.0` progress onto `[start, end]` of the parent.
pub fn scaled<'a>(
    progress: ProgressCallback<'a>,
    start: f32,
    end: f32,
) -> impl Fn(f32, &str) + 'a {
    move |fraction: f32, message: &str| {
        let clamped = fraction.clamp(0.0, 1.0);
        progress(start + (end - start) * clamped, message);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::cell::RefCell;

    #[test]
    fn scaled_clamps_and_maps_range() {
        let seen = RefCell::new(Vec::new());
        let cb = |f: f32, m: &str| seen.borrow_mut().push((f, m.to_string()));
        let sub = scaled(&cb, 0.25, 0.75);
        sub(-0.5, "low");
        sub(0.5, "mid");
        sub(2.0, "high");
        drop(sub);
        let got = seen.into_inner();
        assert!((got[0].0 - 0.25).abs() < 1e-6);
        assert!((got[1].0 - 0.50).abs() < 1e-6);
        assert!((got[2].0 - 0.75).abs() < 1e-6);
    }

    #[test]
    fn cancel_token_trips_cleanly() {
        let tok = CancelToken::new();
        assert!(!tok.is_cancelled());
        assert!(tok.check().is_ok());
        tok.cancel();
        assert!(tok.is_cancelled());
        assert!(tok.check().is_err());
    }
}
