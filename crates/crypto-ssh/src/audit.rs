//! SSH key inventory and cryptographic risk classification.
//!
//! Classification follows current post-quantum migration guidance:
//! * **Post-Quantum Hybrid** — ML-DSA composite signatures such as
//!   `ssh-mldsa44-ed25519` / `ssh-mldsa87-p384`.
//! * **Approved Interim** — RSA ≥ 3072-bit or ECDSA P-384/P-521.
//! * **At Risk** — Ed25519, ECDSA P-256, RSA < 3072-bit, DSA, and security-key
//!   variants built on 256-bit classical curves.

use std::collections::HashMap;
use std::fs;
use std::path::{Path, PathBuf};
use std::time::{SystemTime, UNIX_EPOCH};

use serde::{Deserialize, Serialize};
use ssh_key::public::KeyData;
use ssh_key::{Algorithm, EcdsaCurve, HashAlg, PrivateKey, PublicKey};

/// Migration posture of a key.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord, Serialize, Deserialize)]
pub enum RiskClass {
    /// 256-bit classical curves, short RSA, or DSA.
    AtRisk,
    /// Approved stop-gap: RSA ≥ 3072 or ECDSA P-384/P-521.
    ApprovedInterim,
    /// Hybrid ML-DSA composite signature.
    PostQuantumHybrid,
}

impl RiskClass {
    pub const ALL: [RiskClass; 3] = [
        RiskClass::PostQuantumHybrid,
        RiskClass::ApprovedInterim,
        RiskClass::AtRisk,
    ];

    /// Short badge label shown in the UI.
    pub const fn badge(self) -> &'static str {
        match self {
            Self::PostQuantumHybrid => "Hybrid PQC Safe",
            Self::ApprovedInterim => "Interim Stop-Gap",
            Self::AtRisk => "256-Bit Curve Warning",
        }
    }

    /// One-line explanation for tooltips and detail panes.
    pub const fn summary(self) -> &'static str {
        match self {
            Self::PostQuantumHybrid => {
                "Composite ML-DSA + classical signature. Resistant to quantum forgery."
            }
            Self::ApprovedInterim => {
                "Approved stop-gap. Not quantum-resistant; plan migration to hybrid PQC."
            }
            Self::AtRisk => "Vulnerable to quantum-enabled key recovery. Rotate to hybrid PQC.",
        }
    }

    pub const fn action(self) -> &'static str {
        match self {
            Self::PostQuantumHybrid => "No action needed",
            Self::ApprovedInterim => "Schedule PQC migration",
            Self::AtRisk => "Migrate to hybrid PQC now",
        }
    }
}

/// Where a key record was discovered.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum KeySource {
    PrivateKeyFile,
    PublicKeyFile,
    AuthorizedKeys,
}

impl KeySource {
    pub const fn label(self) -> &'static str {
        match self {
            Self::PrivateKeyFile => "Private key",
            Self::PublicKeyFile => "Public key",
            Self::AuthorizedKeys => "authorized_keys",
        }
    }

    fn rank(self) -> u8 {
        match self {
            Self::PrivateKeyFile => 3,
            Self::PublicKeyFile => 2,
            Self::AuthorizedKeys => 1,
        }
    }
}

/// A single audited key.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct KeyRecord {
    pub path: PathBuf,
    pub source: KeySource,
    /// SSH wire algorithm, e.g. `ssh-mldsa44-ed25519`.
    pub algorithm: String,
    /// Human-readable algorithm, e.g. `ML-DSA-44 + Ed25519`.
    pub algorithm_label: String,
    /// Classical key size in bits (RSA modulus, curve size). `None` for composites.
    pub bits: Option<u32>,
    pub fingerprint: String,
    pub comment: String,
    pub risk: RiskClass,
    pub encrypted: bool,
    pub public_key_openssh: String,
}

impl KeyRecord {
    pub fn file_name(&self) -> String {
        self.path
            .file_name()
            .map(|n| n.to_string_lossy().into_owned())
            .unwrap_or_else(|| "authorized_keys".to_owned())
    }

    pub fn is_private(&self) -> bool {
        self.source == KeySource::PrivateKeyFile
    }
}

/// Result of scanning a directory for SSH keys.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct AuditReport {
    pub scanned_dir: PathBuf,
    pub scanned_at_unix: u64,
    pub keys: Vec<KeyRecord>,
    pub errors: Vec<String>,
}

impl AuditReport {
    pub fn count(&self, risk: RiskClass) -> usize {
        self.keys.iter().filter(|k| k.risk == risk).count()
    }

    pub fn total(&self) -> usize {
        self.keys.len()
    }

    pub fn at_risk_keys(&self) -> impl Iterator<Item = &KeyRecord> {
        self.keys.iter().filter(|k| k.risk == RiskClass::AtRisk)
    }

    /// Percentage (0–100) of keys that are quantum-safe hybrid keys.
    pub fn pqc_coverage_percent(&self) -> u8 {
        if self.keys.is_empty() {
            return 0;
        }
        ((self.count(RiskClass::PostQuantumHybrid) * 100) / self.keys.len()) as u8
    }

    /// Weighted posture score 0–100. Hybrid = 100, interim = 55, at-risk = 0.
    pub fn posture_score(&self) -> u8 {
        if self.keys.is_empty() {
            return 100;
        }
        let total: usize = self
            .keys
            .iter()
            .map(|k| match k.risk {
                RiskClass::PostQuantumHybrid => 100,
                RiskClass::ApprovedInterim => 55,
                RiskClass::AtRisk => 0,
            })
            .sum();
        (total / self.keys.len()) as u8
    }
}

pub struct Classification {
    label: String,
    bits: Option<u32>,
    risk: RiskClass,
}

fn classify_algorithm_name(alg: &str) -> RiskClass {
    let lower = alg.to_ascii_lowercase();
    if lower.contains("mldsa")
        || lower.contains("ml-dsa")
        || lower.contains("mlkem")
        || lower.contains("ml-kem")
    {
        RiskClass::PostQuantumHybrid
    } else if lower.contains("nistp384")
        || lower.contains("nistp521")
        || lower.contains("p384")
        || lower.contains("p521")
    {
        RiskClass::ApprovedInterim
    } else {
        RiskClass::AtRisk
    }
}

pub(crate) fn classify_key_data(data: &KeyData) -> Classification {
    match data {
        KeyData::MlDsa44Ed25519(_) => Classification {
            label: "ML-DSA-44 + Ed25519".to_owned(),
            bits: None,
            risk: RiskClass::PostQuantumHybrid,
        },
        KeyData::MlDsa87P384(_) => Classification {
            label: "ML-DSA-87 + P-384".to_owned(),
            bits: None,
            risk: RiskClass::PostQuantumHybrid,
        },
        KeyData::Rsa(k) => {
            let bits = k.key_size();
            Classification {
                label: format!("RSA {bits}"),
                bits: Some(bits),
                risk: if bits >= 3072 {
                    RiskClass::ApprovedInterim
                } else {
                    RiskClass::AtRisk
                },
            }
        }
        KeyData::Ecdsa(k) => {
            let (bits, label, risk) = match k.curve() {
                EcdsaCurve::NistP256 => (256, "ECDSA P-256", RiskClass::AtRisk),
                EcdsaCurve::NistP384 => (384, "ECDSA P-384", RiskClass::ApprovedInterim),
                EcdsaCurve::NistP521 => (521, "ECDSA P-521", RiskClass::ApprovedInterim),
            };
            Classification {
                label: label.to_owned(),
                bits: Some(bits),
                risk,
            }
        }
        KeyData::Ed25519(_) => Classification {
            label: "Ed25519".to_owned(),
            bits: Some(256),
            risk: RiskClass::AtRisk,
        },
        KeyData::Dsa(_) => Classification {
            label: "DSA".to_owned(),
            bits: None,
            risk: RiskClass::AtRisk,
        },
        KeyData::SkEd25519(_) => Classification {
            label: "FIDO sk-ssh-ed25519".to_owned(),
            bits: Some(256),
            risk: RiskClass::AtRisk,
        },
        KeyData::SkEcdsaSha2NistP256(_) => Classification {
            label: "FIDO sk-ecdsa P-256".to_owned(),
            bits: Some(256),
            risk: RiskClass::AtRisk,
        },
        KeyData::Certificate(_) => Classification {
            label: "SSH certificate".to_owned(),
            bits: None,
            risk: RiskClass::AtRisk,
        },
        KeyData::Other(k) => {
            let alg = k.algorithm.as_str().to_owned();
            let risk = classify_algorithm_name(&alg);
            let label = match risk {
                RiskClass::PostQuantumHybrid => alg.clone(),
                _ => alg.clone(),
            };
            Classification {
                label,
                bits: None,
                risk,
            }
        }
        _ => Classification {
            label: "Unknown algorithm".to_owned(),
            bits: None,
            risk: RiskClass::AtRisk,
        },
    }
}

fn record_from_public(
    path: &Path,
    source: KeySource,
    public: &PublicKey,
    encrypted: bool,
) -> KeyRecord {
    let data = public.key_data();
    let info = classify_key_data(data);
    KeyRecord {
        path: path.to_path_buf(),
        source,
        algorithm: public.algorithm().as_str().to_owned(),
        algorithm_label: info.label,
        bits: info.bits,
        fingerprint: public.fingerprint(HashAlg::Sha256).to_string(),
        comment: public.comment().as_str_lossy().to_owned(),
        risk: info.risk,
        encrypted,
        public_key_openssh: public.to_openssh().unwrap_or_default(),
    }
}

/// Parse a single `authorized_keys` line, skipping options and comments.
pub fn parse_authorized_keys_line(line: &str) -> Option<PublicKey> {
    let trimmed = line.trim();
    if trimmed.is_empty() || trimmed.starts_with('#') {
        return None;
    }
    let tokens: Vec<&str> = trimmed.split_whitespace().collect();
    let start = tokens.iter().position(|t| {
        t.starts_with("ssh-")
            || t.starts_with("ecdsa-")
            || t.starts_with("sk-")
            || t.starts_with("rsa-")
    })?;
    let candidate = tokens[start..].join(" ");
    PublicKey::from_openssh(&candidate).ok()
}

fn scan_authorized_keys(path: &Path, out: &mut Vec<KeyRecord>, errors: &mut Vec<String>) {
    match fs::read_to_string(path) {
        Ok(contents) => {
            for (idx, line) in contents.lines().enumerate() {
                let trimmed = line.trim();
                if trimmed.is_empty() || trimmed.starts_with('#') {
                    continue;
                }
                match parse_authorized_keys_line(trimmed) {
                    Some(public) => {
                        out.push(record_from_public(
                            path,
                            KeySource::AuthorizedKeys,
                            &public,
                            false,
                        ));
                    }
                    None => errors.push(format!(
                        "{}:{}: could not parse authorized_keys entry",
                        path.display(),
                        idx + 1
                    )),
                }
            }
        }
        Err(e) => errors.push(format!("{}: {e}", path.display())),
    }
}

fn scan_file(path: &Path, out: &mut Vec<KeyRecord>, errors: &mut Vec<String>) {
    let name = path
        .file_name()
        .map(|n| n.to_string_lossy().to_ascii_lowercase())
        .unwrap_or_default();
    let meta = match fs::metadata(path) {
        Ok(m) => m,
        Err(e) => {
            errors.push(format!("{}: {e}", path.display()));
            return;
        }
    };
    if !meta.is_file() || meta.len() > 1024 * 1024 {
        return;
    }
    if name == "config"
        || name.starts_with("known_hosts")
        || name.ends_with(".bak")
        || name.contains("aegispq-backup")
    {
        return;
    }
    if name == "authorized_keys" || name == "authorized_keys2" || name.ends_with(".authorized_keys")
    {
        scan_authorized_keys(path, out, errors);
        return;
    }
    let bytes = match fs::read(path) {
        Ok(b) => b,
        Err(e) => {
            errors.push(format!("{}: {e}", path.display()));
            return;
        }
    };
    let text = String::from_utf8_lossy(&bytes);

    if name.ends_with(".pub") {
        match PublicKey::from_openssh(text.trim()) {
            Ok(public) => out.push(record_from_public(
                path,
                KeySource::PublicKeyFile,
                &public,
                false,
            )),
            Err(e) => errors.push(format!("{}: invalid public key ({e})", path.display())),
        }
        return;
    }

    if text.contains("-----BEGIN OPENSSH PRIVATE KEY-----") {
        match PrivateKey::from_openssh(bytes.as_slice()) {
            Ok(private) => {
                let record = record_from_public(
                    path,
                    KeySource::PrivateKeyFile,
                    private.public_key(),
                    private.is_encrypted(),
                );
                out.push(record);
            }
            Err(e) => errors.push(format!(
                "{}: invalid OpenSSH private key ({e})",
                path.display()
            )),
        }
    } else if text.contains("PRIVATE KEY-----") {
        errors.push(format!(
            "{}: unsupported legacy private key format (PEM/DSA); convert with ssh-keygen",
            path.display()
        ));
    }
}

fn is_skipped_dir(path: &Path) -> bool {
    let Some(name) = path.file_name().and_then(|n| n.to_str()) else {
        return true;
    };
    name.starts_with('.') || matches!(name, "node_modules" | "target" | ".git")
}

fn walk(dir: &Path, depth: u8, out: &mut Vec<KeyRecord>, errors: &mut Vec<String>) {
    let entries = match fs::read_dir(dir) {
        Ok(e) => e,
        Err(e) => {
            errors.push(format!("{}: {e}", dir.display()));
            return;
        }
    };
    for entry in entries.flatten() {
        let path = entry.path();
        let Ok(file_type) = entry.file_type() else {
            continue;
        };
        if file_type.is_dir() {
            if depth < 2 && !is_skipped_dir(&path) {
                walk(&path, depth + 1, out, errors);
            }
        } else if file_type.is_file() {
            scan_file(&path, out, errors);
        }
    }
}

/// Scan a directory (recursively up to two levels) for SSH keys and classify them.
pub fn scan_directory(dir: &Path) -> AuditReport {
    let mut keys = Vec::new();
    let mut errors = Vec::new();
    if dir.exists() {
        walk(dir, 0, &mut keys, &mut errors);
    } else {
        errors.push(format!("directory does not exist: {}", dir.display()));
    }
    // Deduplicate by fingerprint, preferring private key files > .pub > authorized_keys.
    let mut by_fp: HashMap<String, usize> = HashMap::new();
    let mut deduped: Vec<KeyRecord> = Vec::with_capacity(keys.len());
    for record in keys {
        if let Some(&idx) = by_fp.get(&record.fingerprint) {
            let existing = &mut deduped[idx];
            if record.source.rank() > existing.source.rank() {
                let encrypted = existing.encrypted || record.encrypted;
                *existing = record;
                existing.encrypted = encrypted;
            } else {
                existing.encrypted = existing.encrypted || record.encrypted;
            }
        } else {
            by_fp.insert(record.fingerprint.clone(), deduped.len());
            deduped.push(record);
        }
    }
    deduped.sort_by(|a, b| {
        a.risk
            .cmp(&b.risk)
            .then_with(|| b.source.rank().cmp(&a.source.rank()))
            .then_with(|| a.path.cmp(&b.path))
    });
    AuditReport {
        scanned_dir: dir.to_path_buf(),
        scanned_at_unix: SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .map(|d| d.as_secs())
            .unwrap_or(0),
        keys: deduped,
        errors,
    }
}

/// Resolve `~/.ssh`.
pub fn ssh_dir() -> PathBuf {
    home_dir().join(".ssh")
}

/// Resolve the user's home directory without external crates.
pub fn home_dir() -> PathBuf {
    if let Some(home) = std::env::var_os("HOME")
        && !home.is_empty()
    {
        return PathBuf::from(home);
    }
    if let Some(profile) = std::env::var_os("USERPROFILE")
        && !profile.is_empty()
    {
        return PathBuf::from(profile);
    }
    PathBuf::from(".")
}

/// Scan `~/.ssh` on launch.
pub fn scan_ssh_dir() -> AuditReport {
    scan_directory(&ssh_dir())
}

/// Map an SSH algorithm string to a risk class (used for UI previews).
pub fn classify_algorithm_str(algorithm: &str) -> RiskClass {
    match algorithm {
        "ssh-mldsa44-ed25519"
        | "ssh-mldsa87-p384"
        | "ssh-mldsa-44"
        | "ssh-mldsa-65"
        | "ssh-mldsa-87" => RiskClass::PostQuantumHybrid,
        "ecdsa-sha2-nistp384" | "ecdsa-sha2-nistp521" => RiskClass::ApprovedInterim,
        other if other.starts_with("ssh-rsa") => RiskClass::ApprovedInterim,
        _ => RiskClass::AtRisk,
    }
}

/// Best-effort algorithm label for a key algorithm enum.
pub fn algorithm_display(algorithm: &Algorithm) -> String {
    match algorithm {
        Algorithm::Ed25519 => "Ed25519".to_owned(),
        Algorithm::Rsa { .. } => "RSA".to_owned(),
        Algorithm::MlDsa44Ed25519 => "ML-DSA-44 + Ed25519".to_owned(),
        Algorithm::MlDsa87P384 => "ML-DSA-87 + P-384".to_owned(),
        other => other.as_str().to_owned(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::keygen::{KeyAlgorithm, generate_random_key, write_key_pair};

    #[test]
    fn classifies_generated_algorithms() {
        let hybrid = generate_random_key(KeyAlgorithm::MlDsa44Ed25519, "pqc", None).unwrap();
        let public = PublicKey::from_openssh(&hybrid.public_key_openssh).unwrap();
        assert_eq!(
            classify_key_data(public.key_data()).risk,
            RiskClass::PostQuantumHybrid
        );

        let p384 = generate_random_key(KeyAlgorithm::EcdsaP384, "", None).unwrap();
        let public = PublicKey::from_openssh(&p384.public_key_openssh).unwrap();
        assert_eq!(
            classify_key_data(public.key_data()).risk,
            RiskClass::ApprovedInterim
        );

        let ed = generate_random_key(KeyAlgorithm::Ed25519, "", None).unwrap();
        let public = PublicKey::from_openssh(&ed.public_key_openssh).unwrap();
        assert_eq!(classify_key_data(public.key_data()).risk, RiskClass::AtRisk);
    }

    #[test]
    fn scans_directory_and_dedups_private_with_pub() {
        let dir = tempfile::tempdir().unwrap();
        let hybrid =
            generate_random_key(KeyAlgorithm::MlDsa44Ed25519, "hybrid@host", None).unwrap();
        write_key_pair(dir.path(), "id_hybrid", &hybrid, false).unwrap();
        let ed = generate_random_key(KeyAlgorithm::Ed25519, "ed@host", None).unwrap();
        write_key_pair(dir.path(), "id_ed25519", &ed, false).unwrap();
        let p384 = generate_random_key(KeyAlgorithm::EcdsaP384, "p384@host", None).unwrap();
        write_key_pair(dir.path(), "id_p384", &p384, false).unwrap();

        let report = scan_directory(dir.path());
        assert_eq!(
            report.total(),
            3,
            "private + .pub duplicates must collapse; errors: {:?}",
            report.errors
        );
        assert_eq!(report.count(RiskClass::PostQuantumHybrid), 1);
        assert_eq!(report.count(RiskClass::ApprovedInterim), 1);
        assert_eq!(report.count(RiskClass::AtRisk), 1);
        // The retained record for id_hybrid is the private key.
        let hybrid_record = report
            .keys
            .iter()
            .find(|k| k.fingerprint == hybrid.fingerprint)
            .unwrap();
        assert_eq!(hybrid_record.source, KeySource::PrivateKeyFile);
        assert_eq!(hybrid_record.comment, "hybrid@host");
        assert_eq!(hybrid_record.algorithm, "ssh-mldsa44-ed25519");
        assert_eq!(hybrid_record.risk, RiskClass::PostQuantumHybrid);
        assert_eq!(report.pqc_coverage_percent(), 33);
        assert_eq!(report.posture_score(), 51);
    }

    #[test]
    fn scans_encrypted_key_and_authorized_keys() {
        let dir = tempfile::tempdir().unwrap();
        let enc =
            generate_random_key(KeyAlgorithm::Rsa3072, "rsa@host", Some("passphrase")).unwrap();
        write_key_pair(dir.path(), "id_rsa", &enc, false).unwrap();
        let ed = generate_random_key(KeyAlgorithm::Ed25519, "deploy@ci", None).unwrap();
        let auth = format!(
            "# managed\nauthority=command=\"echo hi\" {}\n{}",
            ed.public_key_openssh,
            generate_random_key(KeyAlgorithm::Ed25519, "other", None)
                .unwrap()
                .public_key_openssh
        );
        fs::write(dir.path().join("authorized_keys"), auth).unwrap();
        // Config and known_hosts are ignored.
        fs::write(dir.path().join("config"), "Host *\n  User me\n").unwrap();
        fs::write(
            dir.path().join("known_hosts"),
            "example.com ssh-ed25519 AAAA\n",
        )
        .unwrap();

        let report = scan_directory(dir.path());
        assert_eq!(report.total(), 3, "errors: {:?}", report.errors);
        let rsa = report
            .keys
            .iter()
            .find(|k| k.algorithm == "ssh-rsa")
            .unwrap();
        assert!(rsa.encrypted);
        assert_eq!(rsa.risk, RiskClass::ApprovedInterim);
        assert_eq!(rsa.bits, Some(3072));
        assert_eq!(report.count(RiskClass::AtRisk), 2);
        assert_eq!(report.count(RiskClass::PostQuantumHybrid), 0);
    }

    #[test]
    fn missing_directory_is_reported_not_panicked() {
        let dir = tempfile::tempdir().unwrap();
        let report = scan_directory(&dir.path().join("does-not-exist"));
        assert_eq!(report.total(), 0);
        assert_eq!(report.errors.len(), 1);
        assert_eq!(report.posture_score(), 100);
    }

    #[test]
    fn parses_authorized_keys_with_options_and_quotes() {
        let ed = generate_random_key(KeyAlgorithm::Ed25519, "c", None).unwrap();
        let line = format!("restrict,command=\"echo hi\" {}", ed.public_key_openssh);
        let parsed = parse_authorized_keys_line(&line).unwrap();
        assert_eq!(parsed.algorithm(), Algorithm::Ed25519);
        assert!(parse_authorized_keys_line("# comment").is_none());
        assert!(parse_authorized_keys_line("garbage").is_none());
    }

    #[test]
    fn legacy_pem_is_flagged_in_errors() {
        let dir = tempfile::tempdir().unwrap();
        fs::write(
            dir.path().join("id_legacy"),
            "-----BEGIN RSA PRIVATE KEY-----\nAAAA\n-----END RSA PRIVATE KEY-----\n",
        )
        .unwrap();
        let report = scan_directory(dir.path());
        assert_eq!(report.total(), 0);
        assert_eq!(report.errors.len(), 1);
        assert!(report.errors[0].contains("legacy"));
    }
}
