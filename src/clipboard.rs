//! Timed clipboard ownership tracking for auto-clearing copied secrets.

use std::collections::hash_map::DefaultHasher;
use std::hash::{Hash, Hasher};
use std::time::{Duration, Instant};

/// Tracks whether the system clipboard still holds a secret copied by AegisPQ.
#[derive(Debug, Default)]
pub struct ClipboardGuard {
    clear_at: Option<Instant>,
    hash: Option<u64>,
    label: String,
}

impl ClipboardGuard {
    /// Start tracking a secret copied to the clipboard with a clear deadline.
    pub fn arm(&mut self, text: &str, label: &str, ttl: Duration) -> u64 {
        let now = Instant::now();
        self.clear_at = Some(now + ttl);
        self.hash = Some(hash_text(text));
        self.label = label.to_owned();
        self.seconds_left_at(now).unwrap_or(ttl.as_secs())
    }

    /// True while a copied secret is pending auto-clear.
    pub fn is_armed(&self) -> bool {
        self.clear_at.is_some()
    }

    /// True when the clipboard contains a tracked hash (even before expiry).
    pub fn has_secret(&self) -> bool {
        self.hash.is_some()
    }

    /// Whole seconds remaining until auto-clear, rounded up.
    pub fn seconds_left(&self) -> Option<u64> {
        self.seconds_left_at(Instant::now())
    }

    /// True once the auto-clear deadline has passed.
    pub fn is_expired(&self, now: Instant) -> bool {
        self.clear_at.is_some_and(|expiry| now >= expiry)
    }

    /// True if `current_text` matches the tracked secret hash.
    pub fn matches(&self, current_text: &str) -> bool {
        self.hash
            .is_some_and(|expected| hash_text(current_text) == expected)
    }

    /// Reset tracking state after clearing the clipboard.
    pub fn clear(&mut self) {
        self.clear_at = None;
        self.hash = None;
        self.label.clear();
    }

    fn seconds_left_at(&self, now: Instant) -> Option<u64> {
        let expiry = self.clear_at?;
        let remaining = expiry.saturating_duration_since(now);
        Some((remaining.as_millis() as u64).div_ceil(1000))
    }
}

fn hash_text(text: &str) -> u64 {
    let mut hasher = DefaultHasher::new();
    text.hash(&mut hasher);
    hasher.finish()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn arm_matches_and_clear() {
        let mut guard = ClipboardGuard::default();
        assert!(!guard.is_armed());
        assert!(!guard.matches("s3cr3t"));

        let secs = guard.arm("s3cr3t", "password", Duration::from_secs(30));
        assert!((29..=30).contains(&secs));
        assert!(guard.is_armed());
        assert!(guard.has_secret());
        assert!(guard.matches("s3cr3t"));
        assert!(!guard.matches("other"));

        guard.clear();
        assert!(!guard.is_armed());
        assert!(!guard.has_secret());
        assert!(!guard.matches("s3cr3t"));
    }

    #[test]
    fn expiry_triggers_at_deadline() {
        let mut guard = ClipboardGuard::default();
        guard.arm("secret", "key", Duration::from_secs(5));
        let now = Instant::now();
        assert!(!guard.is_expired(now));
        assert!(guard.is_expired(now + Duration::from_secs(6)));
    }
}
