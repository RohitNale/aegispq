//! SSH key generation: CSPRNG hybrid PQC keys and BIP-39 deterministic recovery keys.

use std::fs::{self, OpenOptions};
use std::io::Write;
use std::path::{Path, PathBuf};

use bip39::{Language, Mnemonic, WordCount};
use rand_chacha::ChaCha20Rng;
use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};
use ssh_key::private::{KeypairData, RsaKeypair};
use ssh_key::rand_core::{CryptoRng, SeedableRng, UnwrapErr};
use ssh_key::{Algorithm, EcdsaCurve, LineEnding, PrivateKey};
use zeroize::{Zeroize, Zeroizing};

use crate::KeyError;

/// Domain separator for BIP-39 → SSH key derivation.
const DERIVE_DOMAIN: &[u8] = b"AegisPQ/ssh-key-derivation/v1";

/// Algorithms offered by the key generator.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum KeyAlgorithm {
    /// Hybrid ML-DSA-44 + Ed25519 composite signature (`ssh-mldsa44-ed25519`).
    MlDsa44Ed25519,
    /// Hybrid ML-DSA-87 + ECDSA P-384 composite signature (`ssh-mldsa87-p384`).
    MlDsa87P384,
    /// Classical Ed25519 (flagged at risk by the auditor).
    Ed25519,
    /// ECDSA over NIST P-384 (NSA-approved interim stop-gap).
    EcdsaP384,
    /// RSA 3072-bit (approved interim stop-gap).
    Rsa3072,
    /// RSA 4096-bit (approved interim stop-gap).
    Rsa4096,
}

impl KeyAlgorithm {
    /// Ordered selector list, recommended algorithm first.
    pub const ALL: [KeyAlgorithm; 6] = [
        KeyAlgorithm::MlDsa44Ed25519,
        KeyAlgorithm::MlDsa87P384,
        KeyAlgorithm::Rsa4096,
        KeyAlgorithm::EcdsaP384,
        KeyAlgorithm::Rsa3072,
        KeyAlgorithm::Ed25519,
    ];

    pub const fn ssh_name(self) -> &'static str {
        match self {
            Self::MlDsa44Ed25519 => "ssh-mldsa44-ed25519",
            Self::MlDsa87P384 => "ssh-mldsa87-p384",
            Self::Ed25519 => "ssh-ed25519",
            Self::EcdsaP384 => "ecdsa-sha2-nistp384",
            Self::Rsa3072 | Self::Rsa4096 => "ssh-rsa",
        }
    }

    pub const fn display_name(self) -> &'static str {
        match self {
            Self::MlDsa44Ed25519 => "ML-DSA-44 + Ed25519 (Hybrid PQC)",
            Self::MlDsa87P384 => "ML-DSA-87 + P-384 (Hybrid PQC)",
            Self::Ed25519 => "Ed25519 (Classical)",
            Self::EcdsaP384 => "ECDSA P-384 (Interim)",
            Self::Rsa3072 => "RSA 3072 (Interim)",
            Self::Rsa4096 => "RSA 4096 (Interim)",
        }
    }

    pub const fn short_name(self) -> &'static str {
        match self {
            Self::MlDsa44Ed25519 => "ML-DSA-44+Ed25519",
            Self::MlDsa87P384 => "ML-DSA-87+P-384",
            Self::Ed25519 => "Ed25519",
            Self::EcdsaP384 => "ECDSA P-384",
            Self::Rsa3072 => "RSA-3072",
            Self::Rsa4096 => "RSA-4096",
        }
    }

    pub const fn posture(self) -> crate::RiskClass {
        match self {
            Self::MlDsa44Ed25519 | Self::MlDsa87P384 => crate::RiskClass::PostQuantumHybrid,
            Self::Ed25519 => crate::RiskClass::AtRisk,
            Self::EcdsaP384 | Self::Rsa3072 | Self::Rsa4096 => crate::RiskClass::ApprovedInterim,
        }
    }

    pub const fn is_pqc(self) -> bool {
        matches!(self, Self::MlDsa44Ed25519 | Self::MlDsa87P384)
    }

    pub const fn rsa_bits(self) -> Option<usize> {
        match self {
            Self::Rsa3072 => Some(3072),
            Self::Rsa4096 => Some(4096),
            _ => None,
        }
    }

    pub fn from_ssh_name(name: &str) -> Option<Self> {
        match name {
            "ssh-mldsa44-ed25519" => Some(Self::MlDsa44Ed25519),
            "ssh-mldsa87-p384" => Some(Self::MlDsa87P384),
            "ssh-ed25519" => Some(Self::Ed25519),
            "ecdsa-sha2-nistp384" => Some(Self::EcdsaP384),
            "ssh-rsa" | "rsa-sha2-256" | "rsa-sha2-512" => Some(Self::Rsa4096),
            _ => None,
        }
    }

    fn ssh_algorithm(self) -> Algorithm {
        match self {
            Self::MlDsa44Ed25519 => Algorithm::MlDsa44Ed25519,
            Self::MlDsa87P384 => Algorithm::MlDsa87P384,
            Self::Ed25519 => Algorithm::Ed25519,
            Self::EcdsaP384 => Algorithm::Ecdsa {
                curve: EcdsaCurve::NistP384,
            },
            Self::Rsa3072 | Self::Rsa4096 => Algorithm::Rsa { hash: None },
        }
    }
}

/// Freshly generated key material. Private bytes and mnemonic are wiped on drop.
pub struct GeneratedKey {
    pub algorithm: KeyAlgorithm,
    pub private_key_openssh: Zeroizing<String>,
    pub public_key_openssh: String,
    pub fingerprint: String,
    pub comment: String,
    /// Present only for BIP-39 deterministic generation.
    pub mnemonic: Option<Zeroizing<String>>,
    pub deterministic: bool,
}

impl std::fmt::Debug for GeneratedKey {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("GeneratedKey")
            .field("algorithm", &self.algorithm)
            .field("fingerprint", &self.fingerprint)
            .field("comment", &self.comment)
            .field("deterministic", &self.deterministic)
            .field(
                "encrypted_private",
                &self.private_key_openssh.contains("ENCRYPTED"),
            )
            .finish()
    }
}

impl Drop for GeneratedKey {
    fn drop(&mut self) {
        self.private_key_openssh.zeroize();
        if let Some(mnemonic) = self.mnemonic.as_mut() {
            mnemonic.zeroize();
        }
    }
}

/// Paths written by [`write_key_pair`].
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct KeyPaths {
    pub private: PathBuf,
    pub public: PathBuf,
}

/// Generate a cryptographically random 24-word BIP-39 mnemonic (256-bit entropy).
pub fn generate_mnemonic() -> Result<Mnemonic, KeyError> {
    Mnemonic::generate_in(Language::English, WordCount::Words24)
        .map_err(|e| KeyError::Generation(format!("BIP-39 generation failed: {e}")))
}

/// Validate a BIP-39 English mnemonic including its checksum.
pub fn validate_mnemonic(phrase: &str) -> Result<Mnemonic, KeyError> {
    Mnemonic::parse_in_normalized(Language::English, phrase.trim())
        .map_err(|e| KeyError::InvalidMnemonic(e.to_string()))
}

/// Derive the 64-byte BIP-39 seed (PBKDF2-HMAC-SHA512, 2048 rounds).
pub fn mnemonic_to_seed(phrase: &str, passphrase: &str) -> Result<Zeroizing<[u8; 64]>, KeyError> {
    let mnemonic = validate_mnemonic(phrase)?;
    Ok(Zeroizing::new(mnemonic.to_seed(passphrase)))
}

fn generate_private_key(
    algorithm: KeyAlgorithm,
    comment: &str,
    rng: &mut dyn CryptoRng,
) -> Result<PrivateKey, KeyError> {
    let key = if let Some(bits) = algorithm.rsa_bits() {
        let pair = RsaKeypair::random(rng, bits)?;
        PrivateKey::new(KeypairData::from(pair), comment)?
    } else {
        let mut key = PrivateKey::random(rng, algorithm.ssh_algorithm())?;
        key.set_comment(comment);
        key
    };
    Ok(key)
}

fn finish_key(
    algorithm: KeyAlgorithm,
    comment: &str,
    private: PrivateKey,
    maybe_passphrase: Option<&str>,
    mnemonic: Option<Zeroizing<String>>,
) -> Result<GeneratedKey, KeyError> {
    let fingerprint = private
        .public_key()
        .fingerprint(ssh_key::HashAlg::Sha256)
        .to_string();
    let public_key_openssh = private.public_key().to_openssh()?;
    let encrypted = match maybe_passphrase {
        Some(pass) if !pass.is_empty() => {
            let mut rng = ssh_key::getrandom::SysRng;
            private.encrypt(&mut rng, pass)?
        }
        _ => private,
    };
    let private_key_openssh = encrypted.to_openssh(LineEnding::LF)?;
    Ok(GeneratedKey {
        algorithm,
        private_key_openssh,
        public_key_openssh,
        fingerprint,
        comment: comment.to_owned(),
        mnemonic,
        deterministic: false,
    })
}

/// Generate a random key using the OS CSPRNG. Optionally encrypt the private key
/// with an OpenSSH passphrase (AES-256-CTR + bcrypt KDF).
pub fn generate_random_key(
    algorithm: KeyAlgorithm,
    comment: &str,
    passphrase: Option<&str>,
) -> Result<GeneratedKey, KeyError> {
    let mut rng = UnwrapErr(ssh_key::getrandom::SysRng);
    let private = generate_private_key(algorithm, comment, &mut rng)?;
    finish_key(algorithm, comment, private, passphrase, None)
}

/// Deterministically derive a key from a BIP-39 mnemonic.
///
/// The mnemonic seed (with optional BIP-39 passphrase) is bound to the algorithm
/// and derivation index through SHA-256, then used to seed ChaCha20. The same
/// inputs always reproduce the same key pair.
pub fn derive_deterministic_key(
    phrase: &str,
    bip39_passphrase: &str,
    algorithm: KeyAlgorithm,
    index: u32,
    comment: &str,
    key_passphrase: Option<&str>,
) -> Result<GeneratedKey, KeyError> {
    let mnemonic = validate_mnemonic(phrase)?;
    let seed = Zeroizing::new(mnemonic.to_seed(bip39_passphrase));

    let mut hasher = Sha256::new();
    hasher.update(DERIVE_DOMAIN);
    hasher.update(*seed);
    hasher.update((algorithm.ssh_name().len() as u32).to_le_bytes());
    hasher.update(algorithm.ssh_name().as_bytes());
    hasher.update(index.to_le_bytes());
    let derived: [u8; 32] = hasher.finalize().into();

    let mut rng = ChaCha20Rng::from_seed(derived);
    let private = generate_private_key(algorithm, comment, &mut rng)?;
    let mut key = finish_key(
        algorithm,
        comment,
        private,
        key_passphrase,
        Some(Zeroizing::new(phrase.trim().to_owned())),
    )?;
    key.deterministic = true;
    Ok(key)
}

/// Validate a file stem for a generated key (no path separators or traversal).
pub fn validate_key_name(name: &str) -> Result<(), KeyError> {
    let valid = !name.is_empty()
        && name.len() <= 128
        && !name.starts_with('.')
        && name
            .chars()
            .all(|c| c.is_ascii_alphanumeric() || matches!(c, '_' | '-' | '.'));
    if valid {
        Ok(())
    } else {
        Err(KeyError::InvalidName(name.to_owned()))
    }
}

/// Write a generated key pair to `dir/name` and `dir/name.pub` atomically with
/// restrictive permissions (0600 private key, 0700 directory on Unix).
pub fn write_key_pair(
    dir: &Path,
    name: &str,
    key: &GeneratedKey,
    overwrite: bool,
) -> Result<KeyPaths, KeyError> {
    validate_key_name(name)?;
    fs::create_dir_all(dir)?;
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        fs::set_permissions(dir, fs::Permissions::from_mode(0o700))?;
    }
    let private_path = dir.join(name);
    let public_path = dir.join(format!("{name}.pub"));
    if !overwrite {
        if private_path.exists() {
            return Err(KeyError::AlreadyExists(private_path.display().to_string()));
        }
        if public_path.exists() {
            return Err(KeyError::AlreadyExists(public_path.display().to_string()));
        }
    }

    write_atomic(&private_path, key.private_key_openssh.as_bytes(), true)?;
    let mut public_line = key.public_key_openssh.clone();
    if !public_line.ends_with('\n') {
        public_line.push('\n');
    }
    if let Err(err) = write_atomic(&public_path, public_line.as_bytes(), false) {
        let _ = fs::remove_file(&private_path);
        return Err(err.into());
    }
    Ok(KeyPaths {
        private: private_path,
        public: public_path,
    })
}

fn write_atomic(path: &Path, bytes: &[u8], private: bool) -> std::io::Result<()> {
    let tmp = path.with_extension(format!("aegispq-tmp-{}", std::process::id()));
    let mut options = OpenOptions::new();
    options.write(true).create(true).truncate(true);
    #[cfg(unix)]
    {
        use std::os::unix::fs::OpenOptionsExt;
        options.mode(if private { 0o600 } else { 0o644 });
    }
    let mut file = options.open(&tmp)?;
    file.write_all(bytes)?;
    file.sync_all()?;
    drop(file);
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        fs::set_permissions(
            &tmp,
            fs::Permissions::from_mode(if private { 0o600 } else { 0o644 }),
        )?;
    }
    #[cfg(windows)]
    let _ = private;
    match fs::rename(&tmp, path) {
        Ok(()) => Ok(()),
        Err(err) => {
            let _ = fs::remove_file(&tmp);
            Err(err)
        }
    }
}

/// Best-effort zeroization of a plain string buffer.
pub fn wipe_string(value: &mut String) {
    value.zeroize();
}

#[cfg(test)]
mod tests {
    use super::*;
    use ssh_key::{HashAlg, PrivateKey, PublicKey};

    #[test]
    fn generates_hybrid_pqc_key() {
        let key = generate_random_key(KeyAlgorithm::MlDsa44Ed25519, "aegis@test", None).unwrap();
        assert!(
            key.private_key_openssh
                .contains("BEGIN OPENSSH PRIVATE KEY")
        );
        assert!(key.public_key_openssh.starts_with("ssh-mldsa44-ed25519 "));
        assert!(key.fingerprint.starts_with("SHA256:"));
        let parsed = PrivateKey::from_openssh(key.private_key_openssh.as_bytes()).unwrap();
        assert_eq!(
            parsed.public_key().fingerprint(HashAlg::Sha256).to_string(),
            key.fingerprint
        );
        assert!(!parsed.is_encrypted());
        assert_eq!(parsed.public_key().comment().as_str_lossy(), "aegis@test");
    }

    #[test]
    fn generates_all_classical_algorithms() {
        let ed = generate_random_key(KeyAlgorithm::Ed25519, "", None).unwrap();
        assert!(ed.public_key_openssh.starts_with("ssh-ed25519 "));
        let p384 = generate_random_key(KeyAlgorithm::EcdsaP384, "", None).unwrap();
        assert!(p384.public_key_openssh.starts_with("ecdsa-sha2-nistp384 "));
        let rsa = generate_random_key(KeyAlgorithm::Rsa3072, "", None).unwrap();
        assert!(rsa.public_key_openssh.starts_with("ssh-rsa "));
        let pubkey = PublicKey::from_openssh(&rsa.public_key_openssh).unwrap();
        match pubkey.key_data() {
            ssh_key::public::KeyData::Rsa(k) => assert_eq!(k.key_size(), 3072),
            other => panic!("unexpected key data: {other:?}"),
        }
    }

    #[test]
    fn encrypts_private_key_with_passphrase() {
        let key = generate_random_key(KeyAlgorithm::Ed25519, "enc", Some("correct horse")).unwrap();
        let parsed = PrivateKey::from_openssh(key.private_key_openssh.as_bytes()).unwrap();
        assert!(parsed.is_encrypted());
        assert!(parsed.decrypt("wrong").is_err());
        let decrypted = parsed.decrypt("correct horse").unwrap();
        assert!(!decrypted.is_encrypted());
    }

    #[test]
    fn mnemonic_is_24_words_and_validates() {
        let m = generate_mnemonic().unwrap();
        let phrase = m.to_string();
        assert_eq!(phrase.split_whitespace().count(), 24);
        assert!(validate_mnemonic(&phrase).is_ok());
        let mut words: Vec<&str> = phrase.split_whitespace().collect();
        words[0] = "abandon";
        words[1] = "abandon";
        let invalid = words.join(" ");
        // Either wrong checksum or valid by chance; a truncated phrase must fail.
        assert!(validate_mnemonic(&words[..23].join(" ")).is_err());
        let _ = invalid;
    }

    #[test]
    fn deterministic_derivation_is_stable_and_indexed() {
        let phrase = generate_mnemonic().unwrap().to_string();
        let a1 = derive_deterministic_key(&phrase, "", KeyAlgorithm::MlDsa44Ed25519, 0, "a", None)
            .unwrap();
        let a2 = derive_deterministic_key(&phrase, "", KeyAlgorithm::MlDsa44Ed25519, 0, "a", None)
            .unwrap();
        let b = derive_deterministic_key(&phrase, "", KeyAlgorithm::MlDsa44Ed25519, 1, "a", None)
            .unwrap();
        let c = derive_deterministic_key(&phrase, "", KeyAlgorithm::Ed25519, 0, "a", None).unwrap();
        assert_eq!(a1.public_key_openssh, a2.public_key_openssh);
        assert_eq!(a1.fingerprint, a2.fingerprint);
        assert_ne!(a1.fingerprint, b.fingerprint);
        assert_ne!(a1.fingerprint, c.fingerprint);
        assert!(a1.deterministic);
        assert_eq!(
            a1.mnemonic.as_deref().map(String::as_str),
            Some(phrase.as_str())
        );
    }

    #[test]
    fn rejects_invalid_mnemonic() {
        let err = derive_deterministic_key(
            "not a real mnemonic",
            "",
            KeyAlgorithm::Ed25519,
            0,
            "",
            None,
        );
        assert!(matches!(err, Err(KeyError::InvalidMnemonic(_))));
    }

    #[test]
    fn writes_key_pair_with_expected_files() {
        let dir = tempfile::tempdir().unwrap();
        let key = generate_random_key(KeyAlgorithm::Ed25519, "file@test", None).unwrap();
        let paths = write_key_pair(dir.path(), "id_aegis_test", &key, false).unwrap();
        assert!(paths.private.exists());
        assert!(paths.public.exists());
        let public = fs::read_to_string(&paths.public).unwrap();
        assert!(public.starts_with("ssh-ed25519 "));
        assert!(public.trim_end().ends_with("file@test"));
        // No stray temp files remain.
        let count = fs::read_dir(dir.path()).unwrap().count();
        assert_eq!(count, 2);
        // Refuses overwrite unless requested.
        assert!(matches!(
            write_key_pair(dir.path(), "id_aegis_test", &key, false),
            Err(KeyError::AlreadyExists(_))
        ));
        assert!(write_key_pair(dir.path(), "id_aegis_test", &key, true).is_ok());
        #[cfg(unix)]
        {
            use std::os::unix::fs::PermissionsExt;
            let mode = fs::metadata(&paths.private).unwrap().permissions().mode() & 0o777;
            assert_eq!(mode, 0o600);
        }
    }

    #[test]
    fn rejects_traversal_names() {
        for bad in ["", "../evil", "a/b", ".hidden", "..", "with space"] {
            assert!(validate_key_name(bad).is_err(), "should reject {bad:?}");
        }
        assert!(validate_key_name("id_ed25519-aegis.pub").is_ok());
    }
}
