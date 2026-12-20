//! English and Polish, side by side where the words are used.
use std::sync::atomic::{AtomicBool, Ordering};

static POLISH: AtomicBool = AtomicBool::new(false);

pub fn polish() -> bool { POLISH.load(Ordering::Relaxed) }
pub fn set_polish(on: bool) { POLISH.store(on, Ordering::Relaxed); }

pub fn tr<T>(english: T, polish_text: T) -> T { if polish() { polish_text } else { english } }

/// Whether the system is set to Polish.
pub fn system_is_polish() -> bool {
    ["LC_ALL", "LC_MESSAGES", "LANG"].iter().find_map(|v| std::env::var(v).ok().filter(|s| !s.is_empty())).is_some_and(|s| s.starts_with("pl"))
}
