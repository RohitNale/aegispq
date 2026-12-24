//! Safe parser and atomic, backup-before-write mutator for `~/.ssh/config`.
//!
//! Formatting, comments, unknown directives, and untouched host blocks are
//! preserved byte-for-byte. Mutations only rewrite `IdentityFile` lines inside
//! the explicitly selected host blocks.
#![forbid(unsafe_code)]

use std::fs;
use std::io;
use std::net::{TcpStream, ToSocketAddrs};
use std::path::{Path, PathBuf};
use std::time::{Duration, Instant};

use aegispq_fs::{WriteOptions, write_atomic};
use serde::{Deserialize, Serialize};
use thiserror::Error;

#[derive(Debug, Error)]
pub enum ConfigError {
    #[error("I/O error: {0}")]
    Io(#[from] std::io::Error),
    #[error("no host block matches the selection")]
    NoHostSelected,
    #[error("invalid identity file path: must not be empty or contain control characters")]
    InvalidIdentityPath,
}

/// A parsed `Host` block from the SSH config.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct HostEntry {
    /// Patterns on the `Host` line (aliases).
    pub patterns: Vec<String>,
    pub hostname: Option<String>,
    pub user: Option<String>,
    pub port: Option<u16>,
    pub identity_files: Vec<String>,
    pub proxy_jump: Option<String>,
    /// 0-based line index of the `Host` directive.
    pub start_line: usize,
    /// Exclusive 0-based end line index of the block.
    pub end_line: usize,
    /// True when every pattern contains a wildcard (`*`, `?`, `!`).
    pub is_wildcard: bool,
}

impl HostEntry {
    /// Primary alias for display (first non-wildcard pattern, else `*`).
    pub fn alias(&self) -> String {
        self.patterns
            .iter()
            .find(|p| !p.contains('*') && !p.contains('?') && !p.starts_with('!'))
            .cloned()
            .or_else(|| self.patterns.first().cloned())
            .unwrap_or_else(|| "(unnamed)".to_owned())
    }

    /// Name used for network connection: `HostName` or first concrete alias.
    pub fn connect_host(&self) -> String {
        self.hostname.clone().unwrap_or_else(|| self.alias())
    }

    pub fn connect_port(&self) -> u16 {
        self.port.unwrap_or(22)
    }

    /// Identity files resolved to absolute-ish paths (`~` expanded).
    pub fn resolved_identity_files(&self) -> Vec<PathBuf> {
        self.identity_files
            .iter()
            .map(|p| expand_tilde(p))
            .collect()
    }
}

/// Parsed SSH config document.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SshConfig {
    lines: Vec<String>,
    hosts: Vec<HostEntry>,
    trailing_newline: bool,
}

impl SshConfig {
    /// Parse an SSH config document (LF or CRLF).
    pub fn parse(text: &str) -> Self {
        let trailing_newline = text.ends_with('\n');
        let mut lines: Vec<String> = if text.is_empty() {
            Vec::new()
        } else {
            text.split('\n')
                .map(|l| l.strip_suffix('\r').unwrap_or(l).to_owned())
                .collect()
        };
        // A trailing newline produces a final empty element; drop it.
        if trailing_newline {
            lines.pop();
        }
        let hosts = parse_hosts(&lines);
        Self {
            lines,
            hosts,
            trailing_newline,
        }
    }

    /// Load from disk. Returns an empty config when the file does not exist.
    pub fn load(path: &Path) -> Result<Self, ConfigError> {
        if !path.exists() {
            return Ok(Self::parse(""));
        }
        let text = fs::read_to_string(path)?;
        Ok(Self::parse(&text))
    }

    pub fn hosts(&self) -> &[HostEntry] {
        &self.hosts
    }

    /// Concrete (non-wildcard) host aliases.
    pub fn concrete_hosts(&self) -> impl Iterator<Item = &HostEntry> {
        self.hosts.iter().filter(|h| !h.is_wildcard)
    }

    pub fn render(&self) -> String {
        let mut out = self.lines.join("\n");
        if self.trailing_newline || !self.lines.is_empty() {
            out.push('\n');
        }
        out
    }

    /// Find host indices whose patterns include `alias`.
    pub fn find_hosts(&self, alias: &str) -> Vec<usize> {
        self.hosts
            .iter()
            .enumerate()
            .filter(|(_, h)| h.patterns.iter().any(|p| p == alias))
            .map(|(i, _)| i)
            .collect()
    }

    /// Replace or insert `IdentityFile <identity>` for the given host indices.
    ///
    /// Returns the number of host blocks modified. The document is re-parsed so
    /// `hosts()` and line indices stay consistent.
    pub fn set_identity_file(
        &mut self,
        host_indices: &[usize],
        identity: &str,
    ) -> Result<usize, ConfigError> {
        if identity.trim().is_empty() || identity.chars().any(|c| c.is_control()) {
            return Err(ConfigError::InvalidIdentityPath);
        }
        let value = format_identity_value(identity);
        let mut indices: Vec<usize> = host_indices
            .iter()
            .copied()
            .filter(|i| *i < self.hosts.len())
            .collect();
        if indices.is_empty() {
            return Err(ConfigError::NoHostSelected);
        }
        indices.sort_unstable();
        indices.dedup();
        // Apply from the bottom up so earlier line indices remain valid.
        indices.reverse();
        for idx in &indices {
            let host = &self.hosts[*idx];
            let start = host.start_line;
            let end = host.end_line.min(self.lines.len());
            // Locate existing IdentityFile directives in this block.
            let mut existing: Vec<usize> = Vec::new();
            for (line_no, line) in self.lines.iter().enumerate().take(end).skip(start + 1) {
                if let Some((key, _)) = split_directive(line)
                    && key.eq_ignore_ascii_case("IdentityFile")
                {
                    existing.push(line_no);
                }
            }
            let host_indent: String = self.lines[start]
                .chars()
                .take_while(|c| c.is_whitespace())
                .collect();
            let directive_indent = self.lines[start + 1..end]
                .iter()
                .find(|l| !l.trim().is_empty())
                .map(|l| {
                    l.chars()
                        .take_while(|c| c.is_whitespace())
                        .collect::<String>()
                });
            let indent = match directive_indent {
                Some(i) if !i.is_empty() => i,
                _ if !host_indent.is_empty() => host_indent,
                _ => "    ".to_owned(),
            };
            if let Some(&first) = existing.first() {
                // Replace the first occurrence, remove any additional ones.
                let line_indent = self.lines[first]
                    .chars()
                    .take_while(|c| c.is_whitespace())
                    .collect::<String>();
                self.lines[first] = format!("{line_indent}IdentityFile {value}");
                for &extra in existing.iter().skip(1).rev() {
                    self.lines.remove(extra);
                }
            } else {
                // Insert after the last non-empty line of the block so trailing
                // blank separator lines stay between blocks.
                let mut insert_at = end;
                while insert_at > start + 1 && self.lines[insert_at - 1].trim().is_empty() {
                    insert_at -= 1;
                }
                self.lines
                    .insert(insert_at, format!("{indent}IdentityFile {value}"));
            }
        }
        self.hosts = parse_hosts(&self.lines);
        Ok(indices.len())
    }

    /// Remove every `IdentityFile` directive from the selected hosts.
    pub fn clear_identity_files(&mut self, host_indices: &[usize]) -> Result<usize, ConfigError> {
        let mut indices: Vec<usize> = host_indices
            .iter()
            .copied()
            .filter(|i| *i < self.hosts.len())
            .collect();
        if indices.is_empty() {
            return Err(ConfigError::NoHostSelected);
        }
        indices.sort_unstable();
        indices.dedup();
        indices.reverse();
        for idx in &indices {
            let host = &self.hosts[*idx];
            let start = host.start_line;
            let end = host.end_line.min(self.lines.len());
            for line_no in (start + 1..end).rev() {
                if let Some((key, _)) = split_directive(&self.lines[line_no])
                    && key.eq_ignore_ascii_case("IdentityFile")
                {
                    self.lines.remove(line_no);
                }
            }
        }
        self.hosts = parse_hosts(&self.lines);
        Ok(indices.len())
    }

    /// Atomically write the config. If a file already exists, first copy it to
    /// `<name>.aegispq-backup-<UTC timestamp>` (or `-1`, `-2`, … on collision).
    /// Returns the backup path when one was created.
    pub fn save_with_backup(&self, path: &Path) -> Result<Option<PathBuf>, ConfigError> {
        let backup = if path.exists() {
            Some(create_backup(path)?)
        } else {
            None
        };
        write_atomic(
            path,
            self.render().as_bytes(),
            WriteOptions::PRIVATE_OVERWRITE,
        )?;
        Ok(backup)
    }
}

fn create_backup(path: &Path) -> Result<PathBuf, ConfigError> {
    let file_name = path
        .file_name()
        .map(|n| n.to_string_lossy().into_owned())
        .unwrap_or_else(|| "config".to_owned());
    let stamp = chrono::Utc::now().format("%Y%m%d-%H%M%S").to_string();
    let dir = path.parent().unwrap_or_else(|| Path::new("."));
    let mut counter = 0u32;
    let mut source = fs::File::open(path)?;
    loop {
        let suffix = if counter == 0 {
            String::new()
        } else {
            format!("-{counter}")
        };
        let candidate = dir.join(format!("{file_name}.aegispq-backup-{stamp}{suffix}"));
        let mut options = fs::OpenOptions::new();
        options.write(true).create_new(true);
        #[cfg(unix)]
        {
            use std::os::unix::fs::OpenOptionsExt;
            options.mode(0o600);
        }
        let mut backup = match options.open(&candidate) {
            Ok(file) => file,
            Err(error) if error.kind() == io::ErrorKind::AlreadyExists => {
                counter = counter.saturating_add(1);
                continue;
            }
            Err(error) => return Err(error.into()),
        };
        let result = (|| {
            io::copy(&mut source, &mut backup)?;
            backup.sync_all()?;
            Ok::<_, io::Error>(())
        })();
        if let Err(error) = result {
            let _ = fs::remove_file(&candidate);
            return Err(error.into());
        }
        return Ok(candidate);
    }
}

pub fn assert_no_control(value: &str) -> bool {
    !value.chars().any(|c| c.is_control())
}

/// Format an IdentityFile value, quoting when it contains whitespace or quotes.
fn format_identity_value(identity: &str) -> String {
    let trimmed = identity.trim();
    if trimmed.contains(char::is_whitespace) || trimmed.contains('"') {
        let escaped = trimmed.replace('\\', "\\\\").replace('"', "\\\"");
        format!("\"{escaped}\"")
    } else {
        trimmed.to_owned()
    }
}

/// Split a config line into directive keyword and value (whitespace or `=` separated).
fn split_directive(line: &str) -> Option<(&str, &str)> {
    let trimmed = line.trim();
    if trimmed.is_empty() || trimmed.starts_with('#') {
        return None;
    }
    let mut split_at = None;
    for (i, ch) in trimmed.char_indices() {
        if ch.is_whitespace() || ch == '=' {
            split_at = Some(i);
            break;
        }
    }
    let idx = split_at?;
    let key = &trimmed[..idx];
    let value = trimmed[idx..].trim_start_matches([' ', '\t', '=']).trim();
    if value.is_empty() {
        None
    } else {
        Some((key, value))
    }
}

fn unquote(value: &str) -> String {
    let v = value.trim();
    if v.len() >= 2 && v.starts_with('"') && v.ends_with('"') {
        let inner = &v[1..v.len() - 1];
        inner.replace("\\\"", "\"").replace("\\\\", "\\")
    } else {
        v.to_owned()
    }
}

fn parse_hosts(lines: &[String]) -> Vec<HostEntry> {
    let mut hosts: Vec<HostEntry> = Vec::new();
    let mut current: Option<HostEntry> = None;

    let finalize = |entry: Option<HostEntry>, line_count: usize, hosts: &mut Vec<HostEntry>| {
        if let Some(mut e) = entry {
            e.end_line = line_count;
            hosts.push(e);
        }
    };

    for (idx, line) in lines.iter().enumerate() {
        let Some((key, value)) = split_directive(line) else {
            continue;
        };
        if key.eq_ignore_ascii_case("Host") {
            finalize(current.take(), idx, &mut hosts);
            let patterns: Vec<String> = value.split_whitespace().map(unquote).collect();
            let is_wildcard = !patterns.is_empty()
                && patterns
                    .iter()
                    .all(|p| p.contains('*') || p.contains('?') || p.starts_with('!'));
            current = Some(HostEntry {
                patterns,
                hostname: None,
                user: None,
                port: None,
                identity_files: Vec::new(),
                proxy_jump: None,
                start_line: idx,
                end_line: idx,
                is_wildcard,
            });
            continue;
        }
        let Some(entry) = current.as_mut() else {
            continue; // directives before the first Host line are global defaults
        };
        if key.eq_ignore_ascii_case("HostName") {
            entry.hostname = Some(unquote(value));
        } else if key.eq_ignore_ascii_case("User") {
            entry.user = Some(unquote(value));
        } else if key.eq_ignore_ascii_case("Port") {
            entry.port = value.trim().parse::<u16>().ok();
        } else if key.eq_ignore_ascii_case("IdentityFile") {
            entry.identity_files.push(unquote(value));
        } else if key.eq_ignore_ascii_case("ProxyJump") {
            entry.proxy_jump = Some(unquote(value));
        }
    }
    finalize(current, lines.len(), &mut hosts);
    hosts
}

/// Expand a leading `~/` (or `~\`) to the user's home directory.
pub fn expand_tilde(path: &str) -> PathBuf {
    if let Some(rest) = path.strip_prefix("~/").or_else(|| path.strip_prefix("~\\")) {
        let home = std::env::var_os("HOME")
            .or_else(|| std::env::var_os("USERPROFILE"))
            .map(PathBuf::from)
            .unwrap_or_else(|| PathBuf::from("."));
        home.join(rest)
    } else {
        PathBuf::from(path)
    }
}

/// Resolve `~/.ssh/config`.
pub fn default_config_path() -> PathBuf {
    let home = std::env::var_os("HOME")
        .or_else(|| std::env::var_os("USERPROFILE"))
        .map(PathBuf::from)
        .unwrap_or_else(|| PathBuf::from("."));
    home.join(".ssh").join("config")
}

/// Outcome of an SSH endpoint reachability probe.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ConnectionTest {
    pub reachable: bool,
    pub latency_ms: u64,
    pub detail: String,
}

/// Test TCP reachability for a host:port. This performs the transport-level
/// pre-flight that precedes an SSH handshake and never sends credentials.
pub fn test_tcp_connection(host: &str, port: u16, timeout: Duration) -> ConnectionTest {
    let started = Instant::now();
    let addrs = match (host, port).to_socket_addrs() {
        Ok(addrs) => addrs.collect::<Vec<_>>(),
        Err(e) => {
            return ConnectionTest {
                reachable: false,
                latency_ms: started.elapsed().as_millis() as u64,
                detail: format!("DNS resolution failed for {host}: {e}"),
            };
        }
    };
    if addrs.is_empty() {
        return ConnectionTest {
            reachable: false,
            latency_ms: started.elapsed().as_millis() as u64,
            detail: format!("No addresses resolved for {host}"),
        };
    }
    let mut last_err = String::new();
    for addr in addrs {
        match TcpStream::connect_timeout(&addr, timeout) {
            Ok(stream) => {
                let _ = stream.set_nodelay(true);
                return ConnectionTest {
                    reachable: true,
                    latency_ms: started.elapsed().as_millis() as u64,
                    detail: format!("TCP connected to {addr}"),
                };
            }
            Err(e) => last_err = e.to_string(),
        }
    }
    ConnectionTest {
        reachable: false,
        latency_ms: started.elapsed().as_millis() as u64,
        detail: format!("TCP connect failed: {last_err}"),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const SAMPLE: &str = "\
# global defaults
ServerAliveInterval 60
Include config.d/*

Host prod
    HostName prod.example.com
    User deploy
    Port 2222
    IdentityFile ~/.ssh/id_ed25519

Host staging bastion
    HostName 10.0.0.5
    User ubuntu
    # staging uses the agent
    ProxyJump bastion

Host *.internal
    User ops

Host db
    HostName=db.example.com
    IdentityFile ~/.ssh/id_rsa
    IdentityFile /tmp/other key
";

    #[test]
    fn parses_hosts_and_preserves_wildcards() {
        let cfg = SshConfig::parse(SAMPLE);
        let hosts = cfg.hosts();
        assert_eq!(hosts.len(), 4);
        assert_eq!(hosts[0].alias(), "prod");
        assert_eq!(hosts[0].hostname.as_deref(), Some("prod.example.com"));
        assert_eq!(hosts[0].user.as_deref(), Some("deploy"));
        assert_eq!(hosts[0].port, Some(2222));
        assert_eq!(hosts[0].identity_files, vec!["~/.ssh/id_ed25519"]);
        assert!(!hosts[0].is_wildcard);

        assert_eq!(hosts[1].alias(), "staging");
        assert_eq!(hosts[1].patterns, vec!["staging", "bastion"]);
        assert_eq!(hosts[1].proxy_jump.as_deref(), Some("bastion"));
        assert_eq!(hosts[1].connect_port(), 22);

        assert!(hosts[2].is_wildcard);
        assert_eq!(cfg.concrete_hosts().count(), 3);

        assert_eq!(hosts[3].alias(), "db");
        assert_eq!(hosts[3].hostname.as_deref(), Some("db.example.com"));
        assert_eq!(hosts[3].identity_files.len(), 2);
        assert_eq!(hosts[3].identity_files[1], "/tmp/other key");
        assert_eq!(hosts[3].end_line, 23);
    }

    #[test]
    fn parses_crlf_and_empty() {
        let cfg = SshConfig::parse("Host a\r\n  HostName a.example\r\n");
        assert_eq!(cfg.hosts()[0].hostname.as_deref(), Some("a.example"));
        assert_eq!(cfg.render(), "Host a\n  HostName a.example\n");
        assert_eq!(SshConfig::parse("").render(), "");
        assert_eq!(SshConfig::parse("Host x").render(), "Host x\n");
    }

    #[test]
    fn set_identity_replaces_and_inserts_only_selected_hosts() {
        let mut cfg = SshConfig::parse(SAMPLE);
        // prod (index 0) has one IdentityFile; staging (index 1) has none; db (index 3) has two.
        let changed = cfg
            .set_identity_file(&[0, 1, 3], "~/.ssh/id_mldsa44_ed25519")
            .unwrap();
        assert_eq!(changed, 3);
        let hosts = cfg.hosts();
        assert_eq!(hosts[0].identity_files, vec!["~/.ssh/id_mldsa44_ed25519"]);
        assert_eq!(hosts[1].identity_files, vec!["~/.ssh/id_mldsa44_ed25519"]);
        assert_eq!(hosts[2].identity_files, Vec::<String>::new());
        assert_eq!(hosts[3].identity_files, vec!["~/.ssh/id_mldsa44_ed25519"]);

        let rendered = cfg.render();
        // Comments and unknown/global directives untouched.
        assert!(rendered.contains("# global defaults"));
        assert!(rendered.contains("Include config.d/*"));
        assert!(rendered.contains("# staging uses the agent"));
        assert!(rendered.contains("ProxyJump bastion"));
        assert!(rendered.contains("ServerAliveInterval 60"));
        // Staging insertion is indented like its Host line and placed before the blank separator.
        assert!(rendered.contains(
            "    ProxyJump bastion\n    IdentityFile ~/.ssh/id_mldsa44_ed25519\n\nHost *.internal"
        ));
        // Old identity files inside selected blocks are gone.
        assert!(!rendered.contains("id_ed25519"));
        assert!(!rendered.contains("id_rsa"));
        assert!(!rendered.contains("/tmp/other key"));
    }

    #[test]
    fn quotes_identity_paths_with_spaces() {
        let mut cfg = SshConfig::parse("Host a\n  HostName x\n");
        cfg.set_identity_file(&[0], "/home/me/my keys/id pqc")
            .unwrap();
        assert_eq!(
            cfg.hosts()[0].identity_files,
            vec!["/home/me/my keys/id pqc"]
        );
        assert!(
            cfg.render()
                .contains("IdentityFile \"/home/me/my keys/id pqc\"")
        );
        // Round-trips through the parser.
        let reparsed = SshConfig::parse(&cfg.render());
        assert_eq!(
            reparsed.hosts()[0].identity_files[0],
            "/home/me/my keys/id pqc"
        );
    }

    #[test]
    fn rejects_bad_selection_and_bad_identity() {
        let mut cfg = SshConfig::parse(SAMPLE);
        assert!(matches!(
            cfg.set_identity_file(&[], "/tmp/k"),
            Err(ConfigError::NoHostSelected)
        ));
        assert!(matches!(
            cfg.set_identity_file(&[99], "/tmp/k"),
            Err(ConfigError::NoHostSelected)
        ));
        assert!(matches!(
            cfg.set_identity_file(&[0], "  "),
            Err(ConfigError::InvalidIdentityPath)
        ));
        assert!(matches!(
            cfg.set_identity_file(&[0], "/tmp/bad\npath"),
            Err(ConfigError::InvalidIdentityPath)
        ));
        // Document untouched after failed calls.
        assert_eq!(cfg.render(), SshConfig::parse(SAMPLE).render());
    }

    #[test]
    fn clear_identity_files_removes_all_in_block() {
        let mut cfg = SshConfig::parse(SAMPLE);
        assert_eq!(cfg.clear_identity_files(&[3]).unwrap(), 1);
        assert!(cfg.hosts()[3].identity_files.is_empty());
        assert_eq!(cfg.hosts()[0].identity_files, vec!["~/.ssh/id_ed25519"]);
    }

    #[test]
    fn save_creates_timestamped_backup_and_atomic_file() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("config");
        fs::write(&path, SAMPLE).unwrap();
        let mut cfg = SshConfig::load(&path).unwrap();
        cfg.set_identity_file(&[0], "~/.ssh/id_pqc").unwrap();
        let backup = cfg.save_with_backup(&path).unwrap().expect("backup path");
        assert!(backup.exists());
        let backup_name = backup.file_name().unwrap().to_string_lossy().into_owned();
        assert!(
            backup_name.starts_with("config.aegispq-backup-"),
            "{backup_name}"
        );
        assert_eq!(fs::read_to_string(&backup).unwrap(), SAMPLE);
        let written = fs::read_to_string(&path).unwrap();
        assert!(written.contains("IdentityFile ~/.ssh/id_pqc"));
        assert!(!written.contains("id_ed25519"));
        // Reload round-trip.
        let reloaded = SshConfig::load(&path).unwrap();
        assert_eq!(reloaded.hosts()[0].identity_files, vec!["~/.ssh/id_pqc"]);
        // Second save creates a second, distinct backup and leaves no temp files.
        let backup2 = cfg.save_with_backup(&path).unwrap().unwrap();
        assert_ne!(backup, backup2);
        let names: Vec<String> = fs::read_dir(dir.path())
            .unwrap()
            .map(|e| e.unwrap().file_name().to_string_lossy().into_owned())
            .collect();
        assert!(
            !names.iter().any(|n| n.contains("aegispq-tmp")),
            "{names:?}"
        );
    }

    #[test]
    fn save_new_file_has_no_backup() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("ssh").join("config");
        let cfg = SshConfig::parse("Host a\n  HostName a.example\n");
        let backup = cfg.save_with_backup(&path).unwrap();
        assert!(backup.is_none());
        assert!(path.exists());
    }

    #[test]
    fn load_missing_returns_empty() {
        let dir = tempfile::tempdir().unwrap();
        let cfg = SshConfig::load(&dir.path().join("nope")).unwrap();
        assert!(cfg.hosts().is_empty());
        assert_eq!(cfg.render(), "");
    }

    #[test]
    fn tcp_connection_test_handles_listener_and_failure() {
        let listener = std::net::TcpListener::bind("127.0.0.1:0").unwrap();
        let port = listener.local_addr().unwrap().port();
        let ok = test_tcp_connection("127.0.0.1", port, Duration::from_secs(2));
        assert!(ok.reachable, "{}", ok.detail);
        drop(listener);
        // Bound-then-closed port should refuse quickly.
        let bad = test_tcp_connection("127.0.0.1", port, Duration::from_millis(300));
        assert!(!bad.reachable);
        assert!(!bad.detail.is_empty());
    }
}
