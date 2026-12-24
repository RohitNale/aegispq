# Security Model and Limitations

This document describes the current design intent of AegisPQ. It is not a certification, guarantee, or substitute for review of the source code and your environment.

## Data and Network Boundaries

- SSH scanning and key/configuration management operate on local files. Private key contents are parsed locally and are not uploaded.
- The application has no account, synchronization service, telemetry, or startup/background network activity.
- Network use is limited to TCP reachability checks explicitly started by you and the explicit **Check for updates** GitHub Releases check. The update check retrieves release metadata over TLS; it does not download or install an update.
- Host migration and identity rotation modify local files only. Installing a new public key on a remote server remains a manual action.

## Key and Vault Handling

- Generated private keys are written only when you explicitly save them; existing key files are never overwritten.
- Private files (keys, `vault.aegis`, `preferences.json`, and SSH config backups) are written atomically with owner-only permissions (`0600` on Unix, owner-only protected DACL on Windows).
- Sensitive application buffers (`EntryDraft`, passphrases, mnemonics, derived vault keys) are zeroized on drop where ownership and platform behavior allow. This does not guarantee that every copy in process memory is erased.
- The vault uses **Argon2id** (64 MiB memory, 3 passes, 1 lane) and **XChaCha20-Poly1305** with the vault header bound as AEAD associated data. The master password is not recoverable; losing it means losing access to the vault.
- Vault auto-lock triggers after 5 minutes (300 seconds) of inactivity. Clipboard clearing after 30 seconds is best-effort and only clears the clipboard if its contents still match the copied secret's hash; it cannot erase copies already read by another application or clipboard manager.
- OS keyring storage is optional and **off by default**.

## Cryptographic Compatibility

Hybrid ML-DSA SSH keys require compatible **OpenSSH 10.6+** clients and servers. Older systems may reject these keys; you may need an approved interim key (RSA-3072/4096 or ECDSA P-384/P-521) during migration.

The key audit classifies keys according to the algorithms and thresholds documented in the [Security Audit guide](../02-user-guides/security-audit.md). A classification is a migration aid, not a complete assessment of an organization's cryptographic risk.

## Out of Scope and Known Limitations

- AegisPQ has not undergone a formal independent security audit.
- The application cannot protect a compromised operating system, malware running as the user, or data copied outside the application.
- Clipboard managers may retain copied secrets after AegisPQ clears the clipboard.
- The vault has no password recovery mechanism.
- Update checks do not download, install, or cryptographically verify release archives. Always verify published checksums and obtain releases from the official repository.
- Network probe results measure TCP reachability only; they do not establish that a host is secure or trustworthy.

Report suspected vulnerabilities through the private process in [SECURITY.md](../../SECURITY.md), not in a public issue.
