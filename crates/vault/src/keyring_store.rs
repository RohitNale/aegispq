//! OS keychain integration (Windows Credential Manager, macOS Keychain,
//! Linux Secret Service) via the `keyring` crate.
//!
//! Used to remember the vault master password for biometric/OS-unlock style
//! convenience. All operations are best-effort and surface a typed error.

use crate::VaultError;

pub const SERVICE: &str = "com.aegispq.desktop";
pub const DEFAULT_ACCOUNT: &str = "vault-master";

#[cfg(any(target_os = "windows", target_os = "macos", target_os = "linux"))]
pub fn store_secret(account: &str, secret: &str) -> Result<(), VaultError> {
    let entry =
        keyring::Entry::new(SERVICE, account).map_err(|e| VaultError::Keyring(e.to_string()))?;
    entry
        .set_password(secret)
        .map_err(|e| VaultError::Keyring(e.to_string()))
}

#[cfg(any(target_os = "windows", target_os = "macos", target_os = "linux"))]
pub fn load_secret(account: &str) -> Result<Option<String>, VaultError> {
    let entry =
        keyring::Entry::new(SERVICE, account).map_err(|e| VaultError::Keyring(e.to_string()))?;
    match entry.get_password() {
        Ok(secret) => Ok(Some(secret)),
        Err(keyring::Error::NoEntry) => Ok(None),
        Err(e) => Err(VaultError::Keyring(e.to_string())),
    }
}

#[cfg(any(target_os = "windows", target_os = "macos", target_os = "linux"))]
pub fn delete_secret(account: &str) -> Result<(), VaultError> {
    let entry =
        keyring::Entry::new(SERVICE, account).map_err(|e| VaultError::Keyring(e.to_string()))?;
    match entry.delete_credential() {
        Ok(()) | Err(keyring::Error::NoEntry) => Ok(()),
        Err(e) => Err(VaultError::Keyring(e.to_string())),
    }
}

#[cfg(not(any(target_os = "windows", target_os = "macos", target_os = "linux")))]
pub fn store_secret(_account: &str, _secret: &str) -> Result<(), VaultError> {
    Err(VaultError::KeyringUnavailable)
}

#[cfg(not(any(target_os = "windows", target_os = "macos", target_os = "linux")))]
pub fn load_secret(_account: &str) -> Result<Option<String>, VaultError> {
    Err(VaultError::KeyringUnavailable)
}

#[cfg(not(any(target_os = "windows", target_os = "macos", target_os = "linux")))]
pub fn delete_secret(_account: &str) -> Result<(), VaultError> {
    Err(VaultError::KeyringUnavailable)
}
