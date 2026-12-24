//! Cross-platform atomic file writer with creation-time private permissions.
//!
//! Writes data to a sibling temporary file with `0o600` (Unix) or an
//! owner-only protected DACL (Windows) when [`WriteOptions::private`] is set,
//! calls `sync_all`, and then atomically replaces the destination (or fails
//! without clobbering when [`WriteOptions::overwrite`] is `false`).
#![deny(unsafe_code)]

use std::fs::{self, OpenOptions};
use std::io::{self, Write};
use std::path::Path;
use std::sync::atomic::{AtomicU64, Ordering};

#[cfg(windows)]
mod windows_private_file;

static TEMP_FILE_COUNTER: AtomicU64 = AtomicU64::new(0);

/// Options controlling permissions and replacement behavior for [`write_atomic`].
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct WriteOptions {
    /// Restrict file access to the current owner (`0o600` on Unix, owner-only
    /// protected DACL on Windows). When `false`, uses `0o644` on Unix and
    /// default inherited permissions on Windows.
    pub private: bool,
    /// Replace an existing destination file. When `false`, fails with
    /// [`io::ErrorKind::AlreadyExists`] instead of clobbering.
    pub overwrite: bool,
}

impl Default for WriteOptions {
    fn default() -> Self {
        Self::PRIVATE_OVERWRITE
    }
}

impl WriteOptions {
    /// Owner-only permissions, replacing any existing file.
    pub const PRIVATE_OVERWRITE: Self = Self {
        private: true,
        overwrite: true,
    };

    /// Owner-only permissions, refusing to overwrite an existing file.
    pub const PRIVATE_CREATE: Self = Self {
        private: true,
        overwrite: false,
    };

    /// Readable permissions (`0o644` on Unix), replacing any existing file.
    pub const PUBLIC_OVERWRITE: Self = Self {
        private: false,
        overwrite: true,
    };

    /// Readable permissions (`0o644` on Unix), refusing to overwrite.
    pub const PUBLIC_CREATE: Self = Self {
        private: false,
        overwrite: false,
    };
}

/// Atomically write `bytes` to `path` according to `options`.
///
/// Missing non-empty parent directories are created automatically. Temporary
/// files are cleaned up on any write, sync, permission, or replace error.
pub fn write_atomic(path: &Path, bytes: &[u8], options: WriteOptions) -> io::Result<()> {
    if let Some(parent) = path.parent()
        && !parent.as_os_str().is_empty()
    {
        fs::create_dir_all(parent)?;
    }

    let (tmp, mut file) = loop {
        let counter = TEMP_FILE_COUNTER.fetch_add(1, Ordering::Relaxed);
        let tmp = path.with_extension(format!("aegispq-tmp-{}-{counter}", std::process::id()));
        match open_temp(&tmp, options.private) {
            Ok(file) => break (tmp, file),
            Err(error) if error.kind() == io::ErrorKind::AlreadyExists => continue,
            Err(error) => return Err(error),
        }
    };

    let result = (|| {
        file.write_all(bytes)?;
        file.sync_all()?;
        drop(file);
        #[cfg(unix)]
        {
            use std::os::unix::fs::PermissionsExt;
            fs::set_permissions(
                &tmp,
                fs::Permissions::from_mode(if options.private { 0o600 } else { 0o644 }),
            )?;
        }
        if options.overwrite {
            replace_file(&tmp, path)
        } else {
            fs::hard_link(&tmp, path)?;
            fs::remove_file(&tmp)
        }
    })();

    if result.is_err() {
        let _ = fs::remove_file(&tmp);
    }
    result
}

#[cfg(unix)]
fn open_temp(path: &Path, private: bool) -> io::Result<fs::File> {
    use std::os::unix::fs::OpenOptionsExt;
    OpenOptions::new()
        .write(true)
        .create_new(true)
        .mode(if private { 0o600 } else { 0o644 })
        .open(path)
}

#[cfg(windows)]
fn open_temp(path: &Path, private: bool) -> io::Result<fs::File> {
    if !private {
        return OpenOptions::new().write(true).create_new(true).open(path);
    }
    windows_private_file::open_private_temp(path)
}

#[cfg(windows)]
fn replace_file(source: &Path, destination: &Path) -> io::Result<()> {
    windows_private_file::replace_file(source, destination)
}

#[cfg(not(windows))]
fn replace_file(source: &Path, destination: &Path) -> io::Result<()> {
    fs::rename(source, destination)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn creates_missing_parent_and_writes_bytes() {
        let dir = tempfile::tempdir().unwrap();
        let target = dir.path().join("nested").join("deep").join("secret.bin");
        write_atomic(&target, b"hello", WriteOptions::PRIVATE_OVERWRITE).unwrap();
        assert_eq!(fs::read(&target).unwrap(), b"hello");
    }

    #[test]
    fn overwrite_replaces_existing_file() {
        let dir = tempfile::tempdir().unwrap();
        let target = dir.path().join("config");
        write_atomic(&target, b"v1", WriteOptions::PRIVATE_OVERWRITE).unwrap();
        write_atomic(&target, b"v2-longer", WriteOptions::PRIVATE_OVERWRITE).unwrap();
        assert_eq!(fs::read(&target).unwrap(), b"v2-longer");
    }

    #[test]
    fn no_clobber_refuses_to_overwrite_and_cleans_temp() {
        let dir = tempfile::tempdir().unwrap();
        let target = dir.path().join("id_test");
        write_atomic(&target, b"first", WriteOptions::PRIVATE_CREATE).unwrap();

        let err = write_atomic(&target, b"second", WriteOptions::PRIVATE_CREATE).unwrap_err();
        assert_eq!(err.kind(), io::ErrorKind::AlreadyExists);
        assert_eq!(fs::read(&target).unwrap(), b"first");

        let leftovers: Vec<_> = fs::read_dir(dir.path())
            .unwrap()
            .filter_map(|e| e.ok())
            .filter(|e| e.file_name().to_string_lossy().contains("aegispq-tmp-"))
            .collect();
        assert!(leftovers.is_empty(), "temp file leaked: {leftovers:?}");
    }

    #[test]
    fn public_write_works_for_overwrite_and_create() {
        let dir = tempfile::tempdir().unwrap();
        let target = dir.path().join("id_test.pub");
        write_atomic(&target, b"ssh-ed25519 AAAA\n", WriteOptions::PUBLIC_CREATE).unwrap();
        assert_eq!(fs::read(&target).unwrap(), b"ssh-ed25519 AAAA\n");
        write_atomic(
            &target,
            b"ssh-ed25519 BBBB\n",
            WriteOptions::PUBLIC_OVERWRITE,
        )
        .unwrap();
        assert_eq!(fs::read(&target).unwrap(), b"ssh-ed25519 BBBB\n");
    }

    #[cfg(unix)]
    #[test]
    fn unix_modes_match_privacy_option() {
        use std::os::unix::fs::PermissionsExt;
        let dir = tempfile::tempdir().unwrap();
        let private_path = dir.path().join("priv");
        let public_path = dir.path().join("pub");
        write_atomic(&private_path, b"s", WriteOptions::PRIVATE_CREATE).unwrap();
        write_atomic(&public_path, b"p", WriteOptions::PUBLIC_CREATE).unwrap();

        assert_eq!(
            fs::metadata(&private_path).unwrap().permissions().mode() & 0o777,
            0o600
        );
        assert_eq!(
            fs::metadata(&public_path).unwrap().permissions().mode() & 0o777,
            0o644
        );
    }
}
