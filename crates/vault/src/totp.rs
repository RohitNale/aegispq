//! RFC 6238 TOTP code generation on top of `totp-rs`.

use totp_rs::{Algorithm, Builder, Secret, Totp};
use zeroize::Zeroizing;

use crate::VaultError;

/// Strip spaces and `=` padding and uppercase a Base32 TOTP secret.
pub fn normalize_base32(secret: &str) -> String {
    secret
        .chars()
        .filter(|c| !c.is_whitespace() && *c != '=' && *c != '-')
        .collect::<String>()
        .to_ascii_uppercase()
}

fn parse_secret(normalized: &str) -> Result<Secret, VaultError> {
    if normalized.is_empty() {
        return Err(VaultError::InvalidEntry("TOTP secret is empty".into()));
    }
    if let Ok(secret) = Secret::try_from_base32(normalized) {
        return Ok(secret);
    }
    // Accept padded input as well.
    let rem = normalized.len() % 8;
    let padded = Zeroizing::new(if rem == 0 {
        normalized.to_owned()
    } else {
        format!("{normalized}{}", "=".repeat(8 - rem))
    });
    Secret::try_from_base32(&padded)
        .map_err(|_| VaultError::InvalidEntry("TOTP secret is not valid Base32".into()))
}

fn build_totp(secret: &str, digits: u8) -> Result<Totp, VaultError> {
    let normalized = Zeroizing::new(normalize_base32(secret));
    let secret = parse_secret(&normalized)?;
    Builder::new()
        .with_algorithm(Algorithm::SHA1)
        .with_digits(digits)
        .with_skew(1)
        .with_step_duration(30)
        .with_secret(secret)
        .build()
        .map_err(|e| VaultError::InvalidEntry(format!("invalid TOTP parameters: {e}")))
}

/// Generate a 6-digit TOTP code for a Base32 secret at `unix_time` seconds.
pub fn totp_code(secret_base32: &str, unix_time: u64) -> Result<String, VaultError> {
    let totp = build_totp(secret_base32, 6)?;
    Ok(totp.generate(unix_time).to_string())
}

/// Seconds remaining in the current 30-second TOTP window.
pub fn totp_remaining_seconds(unix_time: u64) -> u64 {
    30 - (unix_time % 30)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn matches_rfc6238_sha1_vector_truncated_to_6_digits() {
        // RFC 6238 Appendix B: ASCII secret "12345678901234567890" at T=59
        // yields 94287082 for 8 digits → 287082 for 6 digits.
        let secret = "GEZDGNBVGY3TQOJQGEZDGNBVGY3TQOJQ";
        assert_eq!(totp_code(secret, 59).unwrap(), "287082");
        assert_eq!(totp_code(secret, 1111111109).unwrap(), "081804");
    }

    #[test]
    fn accepts_lowercase_spaces_and_padding() {
        let secret = "gezd gnbv gy3t qojq gezd gnbv gy3t qojq====";
        assert_eq!(normalize_base32(secret), "GEZDGNBVGY3TQOJQGEZDGNBVGY3TQOJQ");
        assert_eq!(totp_code(secret, 59).unwrap(), "287082");
    }

    #[test]
    fn rejects_invalid_secrets() {
        assert!(totp_code("", 59).is_err());
        assert!(totp_code("not-base32-0189", 59).is_err());
    }

    #[test]
    fn remaining_seconds_in_window() {
        assert_eq!(totp_remaining_seconds(0), 30);
        assert_eq!(totp_remaining_seconds(59), 1);
        assert_eq!(totp_remaining_seconds(60), 30);
    }
}
