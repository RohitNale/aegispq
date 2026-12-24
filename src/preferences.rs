//! Persistent user preferences and validated local file paths.
//!
//! All disk operations take an explicit path at the seam so tests can run
//! against a temporary directory without touching the user's profile.

use std::fs;
use std::io;
use std::path::{Path, PathBuf};

use aegispq_fs::{WriteOptions, write_atomic};
use aegispq_ssh_config::{default_config_path, expand_tilde};

use crate::theme::Appearance;

const DEFAULT_ZOOM_PERCENT: u16 = 100;

/// User preferences persisted to `preferences.json`.
#[derive(Debug, Clone, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub struct Preferences {
    #[serde(default = "default_zoom_percent")]
    pub zoom_percent: u16,
    #[serde(default)]
    pub appearance: Appearance,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub config_path: Option<PathBuf>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub vault_path: Option<PathBuf>,
}

fn default_zoom_percent() -> u16 {
    DEFAULT_ZOOM_PERCENT
}

impl Default for Preferences {
    fn default() -> Self {
        Self {
            zoom_percent: DEFAULT_ZOOM_PERCENT,
            appearance: Appearance::default(),
            config_path: None,
            vault_path: None,
        }
    }
}

/// Default per-user vault location.
pub fn default_vault_path() -> PathBuf {
    #[cfg(target_os = "windows")]
    if let Some(appdata) = std::env::var_os("APPDATA")
        && !appdata.is_empty()
    {
        return PathBuf::from(appdata).join("AegisPQ").join("vault.aegis");
    }
    #[cfg(target_os = "macos")]
    if let Some(home) = std::env::var_os("HOME") {
        return PathBuf::from(home)
            .join("Library")
            .join("Application Support")
            .join("AegisPQ")
            .join("vault.aegis");
    }
    #[cfg(all(unix, not(target_os = "macos")))]
    if let Some(xdg) = std::env::var_os("XDG_DATA_HOME") {
        if !xdg.is_empty() {
            return PathBuf::from(xdg).join("aegispq").join("vault.aegis");
        }
    }
    let home = std::env::var_os("HOME")
        .or_else(|| std::env::var_os("USERPROFILE"))
        .map(PathBuf::from)
        .unwrap_or_else(|| PathBuf::from("."));
    home.join(".aegispq").join("vault.aegis")
}

/// Default location for the saved preferences file (`~/.aegispq/preferences.json`).
pub fn preferences_path() -> PathBuf {
    default_vault_path().with_file_name("preferences.json")
}

/// Load preferences from `path`. Missing or empty files yield defaults; a
/// legacy bare-integer file is interpreted as `zoom_percent`.
pub fn load(path: &Path) -> Result<Preferences, String> {
    match fs::read_to_string(path) {
        Ok(contents) => {
            let trimmed = contents.trim();
            if trimmed.is_empty() {
                return Ok(Preferences::default());
            }
            if let Ok(zoom) = trimmed.parse::<u16>() {
                return Ok(Preferences {
                    zoom_percent: zoom,
                    ..Preferences::default()
                });
            }
            serde_json::from_str::<Preferences>(trimmed)
                .map_err(|error| format!("Could not read saved preferences: {error}"))
        }
        Err(error) if error.kind() == io::ErrorKind::NotFound => Ok(Preferences::default()),
        Err(error) => Err(format!("Could not read saved preferences: {error}")),
    }
}

/// Atomically persist `prefs` to `path` with owner-only permissions.
pub fn save(path: &Path, prefs: &Preferences) -> io::Result<()> {
    let mut body = serde_json::to_string_pretty(prefs)
        .map_err(|error| io::Error::new(io::ErrorKind::InvalidData, error))?;
    body.push('\n');
    write_atomic(path, body.as_bytes(), WriteOptions::PRIVATE_OVERWRITE)
}

/// Validate a user-supplied file path, optionally creating missing parent dirs.
pub fn validate_file_path(raw: &str, label: &str, create_parent: bool) -> Result<PathBuf, String> {
    let trimmed = raw.trim();
    if trimmed.is_empty() {
        return Err(format!("{label} path cannot be empty."));
    }
    let path = expand_tilde(trimmed);
    if path.is_dir() {
        return Err(format!("{label} path must be a file, not a directory."));
    }
    if path.file_name().is_none() {
        return Err(format!("{label} path must include a file name."));
    }
    if let Some(parent) = path.parent()
        && !parent.as_os_str().is_empty()
    {
        if parent.exists() {
            if !parent.is_dir() {
                return Err(format!(
                    "Parent path for {label} is not a directory: {}",
                    parent.display()
                ));
            }
        } else if create_parent {
            fs::create_dir_all(parent).map_err(|error| {
                format!("Could not create directory {}: {error}", parent.display())
            })?;
        } else {
            return Err(format!(
                "Parent directory does not exist: {}",
                parent.display()
            ));
        }
    }
    Ok(path)
}

/// True when `input` differs from the currently active `active` path string.
pub fn is_dirty_path(input: &str, active: &Path) -> bool {
    input.trim() != active.display().to_string()
}

/// Build a [`Preferences`] snapshot storing only non-default path overrides.
pub fn snapshot(
    zoom_percent: u16,
    appearance: Appearance,
    config_path: &Path,
    vault_path: &Path,
) -> Preferences {
    Preferences {
        zoom_percent,
        appearance,
        config_path: (config_path != default_config_path()).then(|| config_path.to_path_buf()),
        vault_path: (vault_path != default_vault_path()).then(|| vault_path.to_path_buf()),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn load_missing_returns_default() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("missing.json");
        assert_eq!(load(&path).unwrap(), Preferences::default());
    }

    #[test]
    fn save_and_load_round_trip() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("nested").join("preferences.json");
        let prefs = Preferences {
            zoom_percent: 120,
            appearance: Appearance::Light,
            config_path: Some(dir.path().join("ssh_config")),
            vault_path: Some(dir.path().join("custom.aegis")),
        };
        save(&path, &prefs).unwrap();
        assert_eq!(load(&path).unwrap(), prefs);
    }

    #[test]
    fn load_legacy_integer_zoom_file() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("preferences.json");
        fs::write(&path, "130\n").unwrap();
        let loaded = load(&path).unwrap();
        assert_eq!(loaded.zoom_percent, 130);
        assert_eq!(loaded.appearance, Appearance::default());
    }

    #[test]
    fn load_corrupt_json_returns_error() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("preferences.json");
        fs::write(&path, "{not json").unwrap();
        assert!(load(&path).is_err());
    }

    #[test]
    fn validate_file_path_rejects_empty_and_directories() {
        let dir = tempfile::tempdir().unwrap();
        assert!(validate_file_path("   ", "Vault", false).is_err());
        assert!(validate_file_path(&dir.path().display().to_string(), "Vault", false).is_err());
    }

    #[test]
    fn validate_file_path_creates_parent_only_when_requested() {
        let dir = tempfile::tempdir().unwrap();
        let nested = dir.path().join("new_sub").join("vault.aegis");
        let raw = nested.display().to_string();
        assert!(validate_file_path(&raw, "Vault", false).is_err());
        assert_eq!(validate_file_path(&raw, "Vault", true).unwrap(), nested);
        assert!(nested.parent().unwrap().is_dir());
    }

    #[test]
    fn is_dirty_path_trims_whitespace() {
        let active = Path::new("/tmp/config");
        assert!(!is_dirty_path("  /tmp/config  ", active));
        assert!(is_dirty_path("/tmp/other", active));
    }
}
