//! Offline encrypted credential vault.
//!
//! * Key derivation: **Argon2id** (RFC 9106) with a random 128-bit salt.
//! * Encryption at rest: **XChaCha20-Poly1305** (192-bit random nonce) with the
//!   full header (magic, KDF parameters, salt, nonce) bound as AEAD associated data.
//! * Memory hygiene: derived keys, plaintext buffers, and decrypted entries are
//!   zeroized on drop.
//! * Optional OS keychain unlock through the `keyring` crate.
#![forbid(unsafe_code)]

pub mod generator;
pub mod keyring_store;
pub mod totp;

use std::fs;
use std::path::{Path, PathBuf};

use aegispq_fs::{WriteOptions, write_atomic};
use argon2::{Algorithm, Argon2, Params, Version};
use chacha20poly1305::aead::{Aead, KeyInit, Payload};
use chacha20poly1305::{Key, XChaCha20Poly1305, XNonce};
use rand::Rng;
use serde::{Deserialize, Serialize};
use thiserror::Error;
use zeroize::{Zeroize, ZeroizeOnDrop, Zeroizing};

pub use generator::{
    crack_time_label, estimate_password_entropy, generate_passphrase, generate_password,
    passphrase_entropy_bits, password_entropy_bits, password_strength,
};
pub use totp::{normalize_base32, totp_code, totp_remaining_seconds};

pub const VAULT_MAGIC: &[u8; 8] = b"AEGPQV1\0";
pub const VAULT_VERSION: u8 = 1;
pub const SALT_LEN: usize = 16;
pub const NONCE_LEN: usize = 24;
pub const KEY_LEN: usize = 32;

#[derive(Debug, Error)]
pub enum VaultError {
    #[error("I/O error: {0}")]
    Io(#[from] std::io::Error),
    #[error("vault file is corrupt or truncated: {0}")]
    Corrupt(String),
    #[error("invalid master password or tampered vault")]
    InvalidPassword,
    #[error("cryptographic operation failed: {0}")]
    Crypto(String),
    #[error("serialization failed: {0}")]
    Serialize(#[from] serde_json::Error),
    #[error("invalid entry: {0}")]
    InvalidEntry(String),
    #[error("keyring error: {0}")]
    Keyring(String),
    #[error("no OS keyring backend is available on this platform")]
    KeyringUnavailable,
}

/// Argon2id cost parameters persisted in the vault header.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub struct KdfParams {
    /// Memory cost in KiB.
    pub memory_kib: u32,
    /// Iterations.
    pub iterations: u32,
    /// Parallelism lanes.
    pub parallelism: u32,
}

impl Default for KdfParams {
    fn default() -> Self {
        // 64 MiB, 3 passes, 1 lane — interactive desktop unlock target (~150–400 ms).
        Self {
            memory_kib: 64 * 1024,
            iterations: 3,
            parallelism: 1,
        }
    }
}

impl KdfParams {
    /// Fast parameters for unit tests only. Never persisted by the app.
    #[doc(hidden)]
    pub const fn test_fast() -> Self {
        Self {
            memory_kib: 8 * 1024,
            iterations: 1,
            parallelism: 1,
        }
    }

    fn validate(&self) -> Result<(), VaultError> {
        // Guard against absurd header values causing unbounded memory allocation.
        if self.memory_kib < 8 * 8 || self.memory_kib > 1024 * 1024 {
            return Err(VaultError::Corrupt("KDF memory cost out of range".into()));
        }
        if self.iterations == 0 || self.iterations > 64 {
            return Err(VaultError::Corrupt("KDF iterations out of range".into()));
        }
        if self.parallelism == 0 || self.parallelism > 16 {
            return Err(VaultError::Corrupt("KDF parallelism out of range".into()));
        }
        Ok(())
    }
}

/// Vault entry categories.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum EntryCategory {
    SshPassphrase,
    LoginPassword,
    ApiToken,
    RecoveryCode,
}

impl EntryCategory {
    pub const ALL: [EntryCategory; 4] = [
        EntryCategory::SshPassphrase,
        EntryCategory::LoginPassword,
        EntryCategory::ApiToken,
        EntryCategory::RecoveryCode,
    ];

    pub const fn label(self) -> &'static str {
        match self {
            Self::SshPassphrase => "SSH Passphrases",
            Self::LoginPassword => "Logins & Passwords",
            Self::ApiToken => "API Tokens & Env Secrets",
            Self::RecoveryCode => "Recovery Codes",
        }
    }

    /// Short category tag used in dense list rows.
    pub const fn tag(self) -> &'static str {
        match self {
            Self::SshPassphrase => "SSH",
            Self::LoginPassword => "LOGIN",
            Self::ApiToken => "TOKEN",
            Self::RecoveryCode => "RECOVERY",
        }
    }
}

/// A single encrypted vault record. Secret fields are wiped on drop.
#[derive(Clone, Serialize, Deserialize, Zeroize, ZeroizeOnDrop)]
pub struct VaultEntry {
    #[zeroize(skip)]
    pub id: String,
    #[zeroize(skip)]
    pub category: EntryCategory,
    pub title: String,
    pub username: String,
    pub secret: String,
    #[serde(default)]
    pub totp_secret: Option<String>,
    #[serde(default)]
    pub url: String,
    #[serde(default)]
    pub notes: String,
    #[serde(default)]
    #[zeroize(skip)]
    pub created_at: i64,
    #[serde(default)]
    #[zeroize(skip)]
    pub updated_at: i64,
}

impl std::fmt::Debug for VaultEntry {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("VaultEntry")
            .field("id", &self.id)
            .field("category", &self.category)
            .field("title", &"[REDACTED]")
            .field("username", &"[REDACTED]")
            .field("secret", &"[REDACTED]")
            .field(
                "totp_secret",
                &self.totp_secret.as_ref().map(|_| "[REDACTED]"),
            )
            .field("url", &"[REDACTED]")
            .field("notes", &"[REDACTED]")
            .field("created_at", &self.created_at)
            .field("updated_at", &self.updated_at)
            .finish()
    }
}

impl VaultEntry {
    pub fn new(
        category: EntryCategory,
        title: impl Into<String>,
        username: impl Into<String>,
        secret: impl Into<String>,
    ) -> Self {
        let now = chrono::Utc::now().timestamp();
        Self {
            id: new_id(),
            category,
            title: title.into(),
            username: username.into(),
            secret: secret.into(),
            totp_secret: None,
            url: String::new(),
            notes: String::new(),
            created_at: now,
            updated_at: now,
        }
    }

    pub fn with_totp(mut self, totp_secret: impl Into<String>) -> Self {
        self.totp_secret = Some(totp_secret.into());
        self
    }

    pub fn with_url(mut self, url: impl Into<String>) -> Self {
        self.url = url.into();
        self
    }

    pub fn with_notes(mut self, notes: impl Into<String>) -> Self {
        self.notes = notes.into();
        self
    }

    /// Current TOTP code derived from this entry's optional TOTP secret.
    pub fn current_totp(&self, unix_time: u64) -> Option<Result<String, VaultError>> {
        self.totp_secret
            .as_deref()
            .filter(|s| !s.trim().is_empty())
            .map(|secret| totp_code(secret, unix_time))
    }
}

fn new_id() -> String {
    let mut bytes = [0u8; 12];
    rand::rng().fill_bytes(&mut bytes);
    hex::encode(bytes)
}

#[derive(Serialize, Deserialize)]
struct VaultPayload {
    version: u8,
    entries: Vec<VaultEntry>,
}

/// Unlocked vault held in memory. Locks (and zeroizes its key) when dropped.
pub struct Vault {
    path: PathBuf,
    key: Zeroizing<[u8; KEY_LEN]>,
    salt: [u8; SALT_LEN],
    kdf: KdfParams,
    entries: Vec<VaultEntry>,
}

impl std::fmt::Debug for Vault {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("Vault")
            .field("path", &self.path)
            .field("entries", &self.entries.len())
            .field("kdf", &self.kdf)
            .finish_non_exhaustive()
    }
}

fn derive_key(
    password: &str,
    salt: &[u8; SALT_LEN],
    kdf: KdfParams,
) -> Result<Zeroizing<[u8; KEY_LEN]>, VaultError> {
    kdf.validate()?;
    let params = Params::new(
        kdf.memory_kib,
        kdf.iterations,
        kdf.parallelism,
        Some(KEY_LEN),
    )
    .map_err(|e| VaultError::Crypto(e.to_string()))?;
    let argon = Argon2::new(Algorithm::Argon2id, Version::V0x13, params);
    let mut key = Zeroizing::new([0u8; KEY_LEN]);
    argon
        .hash_password_into(password.as_bytes(), salt, key.as_mut())
        .map_err(|e| VaultError::Crypto(e.to_string()))?;
    Ok(key)
}

fn random_array<const N: usize>() -> [u8; N] {
    let mut bytes = [0u8; N];
    rand::rng().fill_bytes(&mut bytes);
    bytes
}

fn encode_header(kdf: KdfParams, salt: &[u8; SALT_LEN], nonce: &[u8; NONCE_LEN]) -> Vec<u8> {
    let mut header = Vec::with_capacity(8 + 1 + 12 + 1 + SALT_LEN + NONCE_LEN);
    header.extend_from_slice(VAULT_MAGIC);
    header.push(VAULT_VERSION);
    header.extend_from_slice(&kdf.memory_kib.to_le_bytes());
    header.extend_from_slice(&kdf.iterations.to_le_bytes());
    header.extend_from_slice(&kdf.parallelism.to_le_bytes());
    header.push(SALT_LEN as u8);
    header.extend_from_slice(salt);
    header.extend_from_slice(nonce);
    header
}

struct ParsedHeader {
    kdf: KdfParams,
    salt: [u8; SALT_LEN],
    nonce: [u8; NONCE_LEN],
    body_offset: usize,
}

fn parse_header(blob: &[u8]) -> Result<ParsedHeader, VaultError> {
    let corrupt = |msg: &str| VaultError::Corrupt(msg.to_owned());
    if blob.len() < 8 + 1 + 12 + 1 + SALT_LEN + NONCE_LEN + 16 {
        return Err(corrupt("file too short"));
    }
    if &blob[..8] != VAULT_MAGIC {
        return Err(corrupt("bad magic bytes"));
    }
    if blob[8] != VAULT_VERSION {
        return Err(VaultError::Corrupt(format!(
            "unsupported vault version {}",
            blob[8]
        )));
    }
    let read_u32 = |off: usize| -> u32 {
        u32::from_le_bytes([blob[off], blob[off + 1], blob[off + 2], blob[off + 3]])
    };
    let kdf = KdfParams {
        memory_kib: read_u32(9),
        iterations: read_u32(13),
        parallelism: read_u32(17),
    };
    let salt_len = blob[21] as usize;
    if salt_len != SALT_LEN {
        return Err(corrupt("unexpected salt length"));
    }
    let mut salt = [0u8; SALT_LEN];
    salt.copy_from_slice(&blob[22..22 + SALT_LEN]);
    let nonce_off = 22 + SALT_LEN;
    let mut nonce = [0u8; NONCE_LEN];
    nonce.copy_from_slice(&blob[nonce_off..nonce_off + NONCE_LEN]);
    Ok(ParsedHeader {
        kdf,
        salt,
        nonce,
        body_offset: nonce_off + NONCE_LEN,
    })
}

pub fn encrypt_payload(
    plaintext: &[u8],
    key: &[u8; KEY_LEN],
    kdf: KdfParams,
    salt: &[u8; SALT_LEN],
) -> Result<Vec<u8>, VaultError> {
    let nonce_bytes = random_array::<NONCE_LEN>();
    let header = encode_header(kdf, salt, &nonce_bytes);
    let key_arr = Zeroizing::new(Key::from(*key));
    let cipher = XChaCha20Poly1305::new(&key_arr);
    let ciphertext = cipher
        .encrypt(
            &XNonce::from(nonce_bytes),
            Payload {
                msg: plaintext,
                aad: &header,
            },
        )
        .map_err(|_| VaultError::Crypto("encryption failed".into()))?;
    let mut blob = header;
    blob.extend_from_slice(&ciphertext);
    Ok(blob)
}

type DecryptedPayload = (
    Zeroizing<Vec<u8>>,
    KdfParams,
    [u8; SALT_LEN],
    Zeroizing<[u8; KEY_LEN]>,
);

pub fn decrypt_payload(blob: &[u8], password: &str) -> Result<DecryptedPayload, VaultError> {
    let header = parse_header(blob)?;
    header.kdf.validate()?;
    let key = derive_key(password, &header.salt, header.kdf)?;
    let key_arr = Zeroizing::new(Key::from(*key));
    let cipher = XChaCha20Poly1305::new(&key_arr);
    let plaintext = cipher
        .decrypt(
            &XNonce::from(header.nonce),
            Payload {
                msg: &blob[header.body_offset..],
                aad: &blob[..header.body_offset],
            },
        )
        .map_err(|_| VaultError::InvalidPassword)?;
    Ok((Zeroizing::new(plaintext), header.kdf, header.salt, key))
}

impl Vault {
    /// Create a new empty vault at `path`. Fails if the file already exists.
    pub fn create(
        path: impl AsRef<Path>,
        password: &str,
        kdf: KdfParams,
    ) -> Result<Self, VaultError> {
        let path = path.as_ref().to_path_buf();
        if path.exists() {
            return Err(VaultError::Io(std::io::Error::new(
                std::io::ErrorKind::AlreadyExists,
                "vault already exists at this path",
            )));
        }
        if password.is_empty() {
            return Err(VaultError::InvalidEntry(
                "master password must not be empty".into(),
            ));
        }
        Self::create_overwrite(path, password, kdf)
    }

    /// Create a new empty vault, replacing any existing file. Used for reset flows.
    pub fn create_overwrite(
        path: impl AsRef<Path>,
        password: &str,
        kdf: KdfParams,
    ) -> Result<Self, VaultError> {
        if password.is_empty() {
            return Err(VaultError::InvalidEntry(
                "master password must not be empty".into(),
            ));
        }
        let path = path.as_ref().to_path_buf();
        let salt = random_array::<SALT_LEN>();
        kdf.validate()?;
        let key = derive_key(password, &salt, kdf)?;
        let vault = Self {
            path,
            key,
            salt,
            kdf,
            entries: Vec::new(),
        };
        vault.save()?;
        Ok(vault)
    }

    /// Unlock an existing vault by deriving the key and authenticating/decrypting.
    pub fn unlock(path: impl AsRef<Path>, password: &str) -> Result<Self, VaultError> {
        let path = path.as_ref().to_path_buf();
        let blob = fs::read(&path)?;
        let (plaintext, kdf, salt, key) = decrypt_payload(&blob, password)?;
        let payload: VaultPayload = serde_json::from_slice(&plaintext)?;
        if payload.version != VAULT_VERSION {
            return Err(VaultError::Corrupt(format!(
                "unsupported payload version {}",
                payload.version
            )));
        }
        Ok(Self {
            path,
            key,
            salt,
            kdf,
            entries: payload.entries,
        })
    }

    pub fn path(&self) -> &Path {
        &self.path
    }

    pub fn entries(&self) -> &[VaultEntry] {
        &self.entries
    }

    pub fn entry(&self, id: &str) -> Option<&VaultEntry> {
        self.entries.iter().find(|e| e.id == id)
    }

    pub fn entries_in(&self, category: EntryCategory) -> impl Iterator<Item = &VaultEntry> {
        self.entries.iter().filter(move |e| e.category == category)
    }

    /// Add an entry (assigning a fresh ID if empty) and persist immediately.
    pub fn add_entry(&mut self, mut entry: VaultEntry) -> Result<String, VaultError> {
        validate_entry(&entry)?;
        if entry.id.is_empty() {
            entry.id = new_id();
        } else if self.entries.iter().any(|e| e.id == entry.id) {
            return Err(VaultError::InvalidEntry("duplicate entry id".into()));
        }
        let now = chrono::Utc::now().timestamp();
        if entry.created_at == 0 {
            entry.created_at = now;
        }
        entry.updated_at = now;
        let id = entry.id.clone();
        self.entries.push(entry);
        self.save()?;
        Ok(id)
    }

    /// Replace an existing entry and persist immediately.
    pub fn update_entry(&mut self, mut entry: VaultEntry) -> Result<(), VaultError> {
        validate_entry(&entry)?;
        let slot = self
            .entries
            .iter_mut()
            .find(|e| e.id == entry.id)
            .ok_or_else(|| VaultError::InvalidEntry("entry not found".into()))?;
        entry.created_at = slot.created_at;
        entry.updated_at = chrono::Utc::now().timestamp();
        *slot = entry;
        self.save()
    }

    /// Remove an entry and persist immediately. Returns whether it existed.
    pub fn remove_entry(&mut self, id: &str) -> Result<bool, VaultError> {
        let before = self.entries.len();
        self.entries.retain(|e| e.id != id);
        if self.entries.len() == before {
            return Ok(false);
        }
        self.save()?;
        Ok(true)
    }

    /// Serialize, encrypt with a fresh 192-bit nonce, and atomically write to disk.
    pub fn save(&self) -> Result<(), VaultError> {
        let payload = VaultPayload {
            version: VAULT_VERSION,
            entries: self.entries.clone(),
        };
        let plaintext = Zeroizing::new(serde_json::to_vec(&payload)?);
        let blob = encrypt_payload(&plaintext, &self.key, self.kdf, &self.salt)?;
        write_vault_file(&self.path, &blob)
    }

    /// Explicitly drop decrypted entries (also happens on `Drop`).
    pub fn lock(&mut self) {
        self.entries.clear();
        self.entries.shrink_to_fit();
    }

    /// Re-encrypt with a new master password and fresh salt.
    pub fn change_password(&mut self, new_password: &str) -> Result<(), VaultError> {
        if new_password.is_empty() {
            return Err(VaultError::InvalidEntry(
                "master password must not be empty".into(),
            ));
        }
        let new_salt = random_array::<SALT_LEN>();
        let new_key = derive_key(new_password, &new_salt, self.kdf)?;
        self.salt = new_salt;
        self.key = new_key;
        self.save()
    }
}

fn validate_entry(entry: &VaultEntry) -> Result<(), VaultError> {
    if entry.title.trim().is_empty() {
        return Err(VaultError::InvalidEntry("title is required".into()));
    }
    if entry.secret.is_empty() {
        return Err(VaultError::InvalidEntry("secret value is required".into()));
    }
    if entry.title.len() > 512 || entry.secret.len() > 64 * 1024 {
        return Err(VaultError::InvalidEntry("entry field too large".into()));
    }
    Ok(())
}

fn write_vault_file(path: &Path, blob: &[u8]) -> Result<(), VaultError> {
    write_atomic(path, blob, WriteOptions::PRIVATE_OVERWRITE)?;
    Ok(())
}

/// Inspect a vault file's KDF parameters without decrypting (for diagnostics).
pub fn read_header(path: impl AsRef<Path>) -> Result<(KdfParams, u64), VaultError> {
    let blob = fs::read(path)?;
    let header = parse_header(&blob)?;
    Ok((header.kdf, blob.len() as u64))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn create_add_lock_unlock_roundtrip() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("vault.aegis");
        let mut vault = Vault::create(&path, "hunter2-master", KdfParams::test_fast()).unwrap();
        let id = vault
            .add_entry(
                VaultEntry::new(
                    EntryCategory::LoginPassword,
                    "GitHub",
                    "rohit",
                    "s3cret-token",
                )
                .with_url("https://github.com"),
            )
            .unwrap();
        vault
            .add_entry(
                VaultEntry::new(
                    EntryCategory::SshPassphrase,
                    "id_ed25519",
                    "rohit",
                    "key-pass",
                )
                .with_totp("JBSWY3DPEHPK3PXP"),
            )
            .unwrap();
        drop(vault);

        // Raw file must not contain plaintext secrets.
        let raw = fs::read(&path).unwrap();
        assert!(raw.starts_with(VAULT_MAGIC));
        assert!(!raw.windows(12).any(|w| w == b"s3cret-token"));

        let mut vault = Vault::unlock(&path, "hunter2-master").unwrap();
        assert_eq!(vault.entries().len(), 2);
        assert_eq!(vault.entry(&id).unwrap().secret, "s3cret-token");
        assert_eq!(vault.entries_in(EntryCategory::SshPassphrase).count(), 1);

        let mut updated = vault.entry(&id).unwrap().clone();
        updated.secret = "rotated-secret".into();
        vault.update_entry(updated).unwrap();
        assert_eq!(vault.entry(&id).unwrap().secret, "rotated-secret");

        assert!(vault.remove_entry(&id).unwrap());
        assert!(!vault.remove_entry(&id).unwrap());
        vault.lock();
        assert!(vault.entries().is_empty());
        drop(vault);

        let vault = Vault::unlock(&path, "hunter2-master").unwrap();
        assert_eq!(vault.entries().len(), 1);
        assert_eq!(vault.entries()[0].title, "id_ed25519");
    }

    #[test]
    fn wrong_password_fails_authentication() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("vault.aegis");
        Vault::create(&path, "right-password", KdfParams::test_fast()).unwrap();
        assert!(matches!(
            Vault::unlock(&path, "wrong-password"),
            Err(VaultError::InvalidPassword)
        ));
    }

    #[test]
    fn vault_entry_debug_redacts_secret_material() {
        let entry = VaultEntry::new(
            EntryCategory::ApiToken,
            "Service",
            "account",
            "super-secret-token",
        )
        .with_totp("JBSWY3DPEHPK3PXP")
        .with_url("https://example.com/private")
        .with_notes("recovery secret");
        let formatted = format!("{entry:?}");

        assert!(!formatted.contains("Service"));
        assert!(!formatted.contains("account"));
        assert!(!formatted.contains("super-secret-token"));
        assert!(!formatted.contains("JBSWY3DPEHPK3PXP"));
        assert!(!formatted.contains("recovery secret"));
        assert!(!formatted.contains("https://example.com/private"));
        assert!(formatted.contains("[REDACTED]"));
    }

    #[test]
    fn tampered_ciphertext_is_rejected() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("vault.aegis");
        Vault::create(&path, "pw", KdfParams::test_fast()).unwrap();
        let mut raw = fs::read(&path).unwrap();
        let last = raw.len() - 1;
        raw[last] ^= 0x01;
        fs::write(&path, &raw).unwrap();
        assert!(matches!(
            Vault::unlock(&path, "pw"),
            Err(VaultError::InvalidPassword)
        ));
    }

    #[test]
    fn tampered_header_is_rejected_by_aad() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("vault.aegis");
        Vault::create(&path, "pw", KdfParams::test_fast()).unwrap();
        let mut raw = fs::read(&path).unwrap();
        // Flip an iteration count byte in the KDF header (offset 13).
        raw[13] ^= 0x01;
        fs::write(&path, &raw).unwrap();
        let result = Vault::unlock(&path, "pw");
        assert!(result.is_err());
    }

    #[test]
    fn corrupt_and_truncated_files_are_reported() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("vault.aegis");
        fs::write(&path, b"not a vault").unwrap();
        assert!(matches!(
            Vault::unlock(&path, "pw"),
            Err(VaultError::Corrupt(_))
        ));
        let mut bad_magic = vec![0u8; 200];
        bad_magic[..8].copy_from_slice(b"BADMAGIC");
        fs::write(&path, &bad_magic).unwrap();
        assert!(matches!(
            Vault::unlock(&path, "pw"),
            Err(VaultError::Corrupt(_))
        ));
    }

    #[test]
    fn reencrypts_with_fresh_nonce_each_save() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("vault.aegis");
        let mut vault = Vault::create(&path, "pw", KdfParams::test_fast()).unwrap();
        vault
            .add_entry(VaultEntry::new(
                EntryCategory::ApiToken,
                "Stripe",
                "",
                "sk_live_123",
            ))
            .unwrap();
        let first = fs::read(&path).unwrap();
        vault.save().unwrap();
        let second = fs::read(&path).unwrap();
        assert_ne!(first, second, "each save must use a fresh nonce");
        assert!(Vault::unlock(&path, "pw").is_ok());
    }

    #[test]
    fn change_password_reencrypts() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("vault.aegis");
        let mut vault = Vault::create(&path, "old-pw", KdfParams::test_fast()).unwrap();
        vault
            .add_entry(VaultEntry::new(
                EntryCategory::RecoveryCode,
                "Backup",
                "",
                "ABCD-1234",
            ))
            .unwrap();
        vault.change_password("new-pw").unwrap();
        assert!(Vault::unlock(&path, "old-pw").is_err());
        let reopened = Vault::unlock(&path, "new-pw").unwrap();
        assert_eq!(reopened.entries()[0].secret, "ABCD-1234");
    }

    #[test]
    fn validates_entries() {
        let dir = tempfile::tempdir().unwrap();
        let mut vault =
            Vault::create(dir.path().join("v.aegis"), "pw", KdfParams::test_fast()).unwrap();
        assert!(matches!(
            vault.add_entry(VaultEntry::new(EntryCategory::ApiToken, "  ", "", "x")),
            Err(VaultError::InvalidEntry(_))
        ));
        assert!(matches!(
            vault.add_entry(VaultEntry::new(EntryCategory::ApiToken, "t", "", "")),
            Err(VaultError::InvalidEntry(_))
        ));
        assert!(vault.entries().is_empty());
    }

    #[test]
    fn create_refuses_existing_file() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("v.aegis");
        Vault::create(&path, "pw", KdfParams::test_fast()).unwrap();
        assert!(matches!(
            Vault::create(&path, "pw", KdfParams::test_fast()),
            Err(VaultError::Io(_))
        ));
    }
}
