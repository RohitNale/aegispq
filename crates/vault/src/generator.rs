//! CSPRNG password + EFF diceware passphrase generation with entropy estimates.

use std::sync::OnceLock;

use rand::RngExt;
use rand::seq::SliceRandom;

use crate::VaultError;

/// EFF large wordlist (7776 words, 12.925 bits per word), CC-BY 3.0.
const WORDLIST_RAW: &str = include_str!("../data/eff_large_wordlist.txt");

const LOWER: &[u8] = b"abcdefghijklmnopqrstuvwxyz";
const UPPER: &[u8] = b"ABCDEFGHIJKLMNOPQRSTUVWXYZ";
const DIGITS: &[u8] = b"0123456789";
const SYMBOLS: &[u8] = b"!@#$%^&*()-_=+[]{};:,.?/";

/// Parsed EFF large wordlist.
pub fn wordlist() -> &'static [&'static str] {
    static WORDS: OnceLock<Vec<&'static str>> = OnceLock::new();
    WORDS.get_or_init(|| {
        WORDLIST_RAW
            .lines()
            .map(str::trim)
            .filter(|w| !w.is_empty())
            .collect()
    })
}

/// Generate a random password. `symbols` controls whether punctuation is included.
pub fn generate_password(length: usize, symbols: bool) -> Result<String, VaultError> {
    if !(8..=256).contains(&length) {
        return Err(VaultError::InvalidEntry(
            "password length must be 8–256".into(),
        ));
    }
    let mut alphabet: Vec<u8> = Vec::with_capacity(128);
    alphabet.extend_from_slice(LOWER);
    alphabet.extend_from_slice(UPPER);
    alphabet.extend_from_slice(DIGITS);
    if symbols {
        alphabet.extend_from_slice(SYMBOLS);
    }

    let mut rng = rand::rng();
    let mut chars: Vec<u8> = Vec::with_capacity(length);
    // Guarantee one character from every enabled class.
    chars.push(LOWER[rng.random_range(0..LOWER.len())]);
    chars.push(UPPER[rng.random_range(0..UPPER.len())]);
    chars.push(DIGITS[rng.random_range(0..DIGITS.len())]);
    if symbols {
        chars.push(SYMBOLS[rng.random_range(0..SYMBOLS.len())]);
    }
    while chars.len() < length {
        chars.push(alphabet[rng.random_range(0..alphabet.len())]);
    }
    chars.shuffle(&mut rng);
    // All characters are ASCII by construction.
    Ok(String::from_utf8(chars).expect("ASCII alphabet"))
}

/// Entropy in bits of a password drawn uniformly from the generator's alphabet.
pub fn password_entropy_bits(length: usize, symbols: bool) -> f64 {
    let pool = LOWER.len() + UPPER.len() + DIGITS.len() + if symbols { SYMBOLS.len() } else { 0 };
    length as f64 * (pool as f64).log2()
}

/// Generate a diceware passphrase from the EFF large wordlist.
pub fn generate_passphrase(words: usize, separator: &str) -> Result<String, VaultError> {
    if !(3..=24).contains(&words) {
        return Err(VaultError::InvalidEntry(
            "passphrase word count must be 3–24".into(),
        ));
    }
    let list = wordlist();
    if list.is_empty() {
        return Err(VaultError::Crypto("wordlist unavailable".into()));
    }
    let mut rng = rand::rng();
    let chosen: Vec<&str> = (0..words)
        .map(|_| list[rng.random_range(0..list.len())])
        .collect();
    Ok(chosen.join(if separator.is_empty() { "-" } else { separator }))
}

/// Entropy in bits of a passphrase using the EFF large wordlist (log2(7776) ≈ 12.92/word).
pub fn passphrase_entropy_bits(words: usize) -> f64 {
    let count = wordlist().len().max(2) as f64;
    words as f64 * count.log2()
}

/// Rough password entropy estimate based on the character classes present.
pub fn estimate_password_entropy(password: &str) -> f64 {
    if password.is_empty() {
        return 0.0;
    }
    let has_lower = password.chars().any(|c| c.is_ascii_lowercase());
    let has_upper = password.chars().any(|c| c.is_ascii_uppercase());
    let has_digit = password.chars().any(|c| c.is_ascii_digit());
    let has_symbol = password.chars().any(|c| !c.is_ascii_alphanumeric());
    let mut pool = 0usize;
    if has_lower {
        pool += 26;
    }
    if has_upper {
        pool += 26;
    }
    if has_digit {
        pool += 10;
    }
    if has_symbol {
        pool += SYMBOLS.len().max(33);
    }
    // Repeated-character penalty.
    let unique: std::collections::HashSet<char> = password.chars().collect();
    let effective_len = password.chars().count().min(unique.len() * 2);
    effective_len as f64 * (pool.max(1) as f64).log2()
}

/// Human-readable offline crack-time estimate assuming 10^12 guesses/second.
pub fn crack_time_label(bits: f64) -> String {
    if !bits.is_finite() || bits <= 0.0 {
        return "instant".to_owned();
    }
    // Average guesses = 2^bits / 2; seconds = guesses / 1e12.
    let log10_seconds = bits * std::f64::consts::LOG10_2 - 12.0 - std::f64::consts::LOG10_2;
    if log10_seconds < 0.0 {
        return "under 1 second".to_owned();
    }
    if log10_seconds < 1.7 {
        return format!("~{:.1} seconds", 10f64.powf(log10_seconds));
    }
    if log10_seconds < 3.6 {
        return format!("~{:.1} minutes", 10f64.powf(log10_seconds) / 60.0);
    }
    if log10_seconds < 4.95 {
        return format!("~{:.1} hours", 10f64.powf(log10_seconds) / 3600.0);
    }
    if log10_seconds < 7.0 {
        return format!("~{:.1} days", 10f64.powf(log10_seconds) / 86_400.0);
    }
    let years_log10 = log10_seconds - 7.5; // seconds/year ≈ 3.156e7
    if years_log10 < 6.0 {
        return format!("~{:.0} years", 10f64.powf(years_log10));
    }
    if years_log10 < 12.0 {
        return format!("~{:.1} million years", 10f64.powf(years_log10) / 1e6);
    }
    if years_log10 < 15.0 {
        return format!("~{:.1} billion years", 10f64.powf(years_log10) / 1e9);
    }
    format!("~10^{:.0} years", years_log10)
}

/// Strength bucket for the meter.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Strength {
    Weak,
    Fair,
    Strong,
    Excellent,
}

impl Strength {
    pub fn from_bits(bits: f64) -> Self {
        if bits < 60.0 {
            Self::Weak
        } else if bits < 85.0 {
            Self::Fair
        } else if bits < 120.0 {
            Self::Strong
        } else {
            Self::Excellent
        }
    }

    pub const fn label(self) -> &'static str {
        match self {
            Self::Weak => "WEAK",
            Self::Fair => "FAIR",
            Self::Strong => "STRONG",
            Self::Excellent => "EXCELLENT",
        }
    }
}

pub fn password_strength(bits: f64) -> Strength {
    Strength::from_bits(bits)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn wordlist_is_the_full_eff_list() {
        let list = wordlist();
        assert_eq!(list.len(), 7776);
        assert_eq!(list[0], "abacus");
        assert!(list.iter().all(|w| !w.is_empty()));
    }

    #[test]
    fn password_has_requested_length_and_classes() {
        for len in [12usize, 20, 32] {
            for symbols in [false, true] {
                let pwd = generate_password(len, symbols).unwrap();
                assert_eq!(pwd.len(), len);
                assert!(pwd.chars().any(|c| c.is_ascii_lowercase()));
                assert!(pwd.chars().any(|c| c.is_ascii_uppercase()));
                assert!(pwd.chars().any(|c| c.is_ascii_digit()));
                let has_symbol = pwd.chars().any(|c| !c.is_ascii_alphanumeric());
                assert_eq!(has_symbol, symbols);
            }
        }
        assert!(generate_password(7, true).is_err());
        assert!(generate_password(257, true).is_err());
    }

    #[test]
    fn passwords_are_random() {
        let a = generate_password(32, true).unwrap();
        let b = generate_password(32, true).unwrap();
        assert_ne!(a, b);
    }

    #[test]
    fn passphrase_uses_wordlist_and_validates_count() {
        let phrase = generate_passphrase(5, "-").unwrap();
        let parts: Vec<&str> = phrase.split('-').collect();
        assert_eq!(parts.len(), 5);
        for part in &parts {
            assert!(wordlist().contains(part), "{part} not in wordlist");
        }
        assert!(generate_passphrase(2, "-").is_err());
        assert!(generate_passphrase(25, "-").is_err());
    }

    #[test]
    fn entropy_and_crack_time_are_sane() {
        assert!((passphrase_entropy_bits(6) - 77.55).abs() < 0.1);
        let bits = password_entropy_bits(20, true);
        assert!(bits > 120.0 && bits < 135.0);
        assert_eq!(crack_time_label(10.0), "under 1 second");
        let label = crack_time_label(256.0);
        assert!(label.contains("10^") || label.contains("years"), "{label}");
        assert_eq!(estimate_password_entropy(""), 0.0);
        assert!(estimate_password_entropy("aB3!aB3!") < estimate_password_entropy("aB3!xY7@qZ2#"));
    }
}
