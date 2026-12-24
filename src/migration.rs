//! SSH key migration workflow: collision-free naming, hybrid PQC key
//! generation, affected-host matching, and backup-protected config rebinding.

use std::path::{Path, PathBuf};

use aegispq_crypto_ssh::{KeyAlgorithm, KeyError, KeyRecord, generate_random_key, write_key_pair};
use aegispq_ssh_config::{ConfigError, SshConfig, expand_tilde};

/// Outcome of generating a hybrid PQC replacement key for a legacy SSH key.
#[derive(Debug, Clone)]
pub struct MigrateResult {
    pub new_private_path: PathBuf,
    pub new_public_path: PathBuf,
    pub new_fingerprint: String,
    pub new_public_key: String,
    pub affected_hosts: Vec<usize>,
}

/// UI state for the active migration modal.
#[derive(Debug, Clone)]
pub struct MigrateState {
    pub record: KeyRecord,
    pub result: Option<MigrateResult>,
    pub error: Option<String>,
    pub bound_message: Option<String>,
    pub bound: bool,
}

/// Choose a collision-free `<sanitized>_pqc[_N]` name inside `target_dir`.
pub fn next_pqc_key_name(record_path: &Path, target_dir: &Path) -> String {
    let stem_source = if record_path.extension().and_then(|e| e.to_str()) == Some("pub") {
        record_path.file_stem()
    } else {
        record_path.file_name()
    }
    .map(|s| s.to_string_lossy().into_owned())
    .unwrap_or_else(|| "id_key".to_owned());

    let mut clean: String = stem_source
        .chars()
        .map(|c| {
            if c.is_ascii_alphanumeric() || matches!(c, '_' | '-' | '.') {
                c
            } else {
                '_'
            }
        })
        .collect();
    if clean.is_empty() || clean.starts_with('.') {
        clean = format!("id_{clean}");
    }

    let mut name = format!("{clean}_pqc");
    let mut counter = 2;
    while target_dir.join(&name).exists() || target_dir.join(format!("{name}.pub")).exists() {
        name = format!("{clean}_pqc_{counter}");
        counter += 1;
    }
    name
}

/// Return indices of host blocks in `ssh_config` that reference `record_path`.
pub fn affected_host_indices(
    record_path: &Path,
    target_dir: &Path,
    ssh_config: &SshConfig,
) -> Vec<usize> {
    let mut old_private = record_path.to_path_buf();
    if old_private.extension().and_then(|e| e.to_str()) == Some("pub") {
        old_private.set_extension("");
    }
    ssh_config
        .hosts()
        .iter()
        .enumerate()
        .filter(|(_, host)| {
            host.identity_files.iter().any(|id| {
                let expanded = expand_tilde(id);
                expanded == old_private
                    || expanded == record_path
                    || (old_private.parent() == Some(target_dir)
                        && expanded.parent() == Some(target_dir)
                        && expanded.file_name() == old_private.file_name())
            })
        })
        .map(|(i, _)| i)
        .collect()
}

/// Generate and write a hybrid ML-DSA-44 + Ed25519 replacement key in
/// `target_dir`, returning its paths, fingerprint, and affected SSH hosts.
pub fn generate_replacement(
    record: &KeyRecord,
    target_dir: &Path,
    ssh_config: &SshConfig,
) -> Result<MigrateResult, KeyError> {
    let name = next_pqc_key_name(&record.path, target_dir);
    let comment = if record.comment.trim().is_empty() {
        "aegispq-pqc"
    } else {
        record.comment.trim()
    };
    let key = generate_random_key(KeyAlgorithm::MlDsa44Ed25519, comment, None)?;
    let paths = write_key_pair(target_dir, &name, &key, false)?;
    let affected_hosts = affected_host_indices(&record.path, target_dir, ssh_config);
    Ok(MigrateResult {
        new_private_path: paths.private,
        new_public_path: paths.public,
        new_fingerprint: key.fingerprint.clone(),
        new_public_key: key.public_key_openssh.clone(),
        affected_hosts,
    })
}

/// Rebind `indices` in `ssh_config` to `new_private_path` and persist with backup.
pub fn bind_hosts(
    ssh_config: &mut SshConfig,
    config_path: &Path,
    indices: &[usize],
    new_private_path: &Path,
) -> Result<Option<PathBuf>, ConfigError> {
    let identity = new_private_path.display().to_string();
    ssh_config.set_identity_file(indices, &identity)?;
    ssh_config.save_with_backup(config_path)
}

#[cfg(test)]
mod tests {
    use super::*;
    use aegispq_crypto_ssh::{KeySource, RiskClass};
    use std::fs;

    fn sample_record(path: PathBuf) -> KeyRecord {
        KeyRecord {
            path,
            source: KeySource::PublicKeyFile,
            algorithm: "ssh-rsa".to_owned(),
            algorithm_label: "RSA-2048".to_owned(),
            bits: Some(2048),
            fingerprint: "SHA256:test".to_owned(),
            comment: "user@host".to_owned(),
            risk: RiskClass::AtRisk,
            encrypted: false,
            public_key_openssh: String::new(),
        }
    }

    #[test]
    fn next_pqc_key_name_sanitizes_and_avoids_collisions() {
        let dir = tempfile::tempdir().unwrap();
        let src = dir.path().join("my key!.pub");
        let first = next_pqc_key_name(&src, dir.path());
        assert_eq!(first, "my_key__pqc");
        fs::write(dir.path().join(&first), b"x").unwrap();
        assert_eq!(next_pqc_key_name(&src, dir.path()), "my_key__pqc_2");
    }

    #[test]
    fn affected_host_indices_matches_private_and_pub_paths() {
        let dir = tempfile::tempdir().unwrap();
        let priv_path = dir.path().join("id_rsa");
        let pub_path = dir.path().join("id_rsa.pub");
        let cfg_text = format!(
            "Host alpha\n  IdentityFile {}\nHost beta\n  IdentityFile ~/.ssh/other\nHost gamma\n  IdentityFile {}\n",
            priv_path.display(),
            pub_path.display()
        );
        let cfg = SshConfig::parse(&cfg_text);
        assert_eq!(
            affected_host_indices(&pub_path, dir.path(), &cfg),
            vec![0, 2]
        );
    }

    #[test]
    fn generate_replacement_and_bind_hosts_round_trip() {
        let dir = tempfile::tempdir().unwrap();
        let old_key = dir.path().join("id_ed25519");
        let cfg_path = dir.path().join("config");
        let cfg_text = format!("Host prod\n  IdentityFile {}\n", old_key.display());
        fs::write(&cfg_path, &cfg_text).unwrap();
        let mut cfg = SshConfig::load(&cfg_path).unwrap();

        let result = generate_replacement(&sample_record(old_key), dir.path(), &cfg).unwrap();
        assert!(result.new_private_path.exists());
        assert!(result.new_public_path.exists());
        assert_eq!(result.affected_hosts, vec![0]);

        let backup = bind_hosts(
            &mut cfg,
            &cfg_path,
            &result.affected_hosts,
            &result.new_private_path,
        )
        .unwrap();
        assert!(backup.is_some());
        let saved = fs::read_to_string(&cfg_path).unwrap();
        assert!(saved.contains(&result.new_private_path.display().to_string()));
    }
}
