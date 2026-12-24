# System Overview

AegisPQ is structured as a small Rust workspace with a single GPUI desktop binary and four focused library crates. Every cryptographic primitive is pure Rust—there is no OpenSSL, no Electron, and no embedded WebView.

## Workspace Architecture

```text
aegispq (binary crate — src/)
  ├── aegispq-crypto-ssh  (crates/crypto-ssh)  — key scanning, classification, generation, BIP-39
  ├── aegispq-vault       (crates/vault)       — AEGPQV1 vault, Argon2id, XChaCha20-Poly1305, TOTP, generator
  ├── aegispq-ssh-config  (crates/ssh-config)  — formatting-preserving ~/.ssh/config parser, backups, TCP probe
  └── aegispq-fs          (crates/fs)          — cross-platform atomic file writer (0600 / Windows DACL)
```

| Crate | Path | Responsibility |
| --- | --- | --- |
| `aegispq` | `src/` | GPUI UI, `AegisApp` state coordinator, keyboard routing, preferences, update check, clipboard guard, migration orchestration |
| `aegispq-crypto-ssh` | `crates/crypto-ssh` | OpenSSH private/public key & `authorized_keys` parsing, risk classification, posture scoring, random & BIP-39 deterministic key generation |
| `aegispq-vault` | `crates/vault` | `AEGPQV1` encrypted vault format, Argon2id KDF, XChaCha20-Poly1305 AEAD, password/passphrase generator (EFF wordlist), RFC 6238 TOTP, optional OS keyring wrapper |
| `aegispq-ssh-config` | `crates/ssh-config` | Byte-preserving OpenSSH config parser/writer, `IdentityFile` rotation with timestamped backups, TCP reachability test |
| `aegispq-fs` | `crates/fs` | Atomic temp-file write + `sync_all` + replace with creation-time private permissions (`0o600` on Unix, owner-only protected DACL on Windows) |

## Application Data Flow

```text
main.rs
  ├─ initialize daily rolling file logging + panic hook
  ├─ load bundled fonts (Source Sans 3, JetBrains Mono) + gpui_kit::init(cx)
  └─ open window → AegisApp (single root entity)
       ├─ load preferences.json (appearance, zoom, custom paths)
       ├─ scan default SSH directory (~/.ssh) → AuditReport
       ├─ load ~/.ssh/config → SshConfig
       ├─ check vault existence (vault.aegis)
       └─ 1-second background tick loop (TOTP refresh, clipboard auto-clear, vault auto-lock)
```

All screens (`Audit`, `Keys`, `Vault`, `Hosts`, `Settings`) render directly from `AegisApp` state via `src/views/`. Blocking or network tasks (key generation, TCP probes, GitHub release check) run on GPUI's background executor and update state back on the UI thread.

## Core Cryptographic Stack

All cryptographic operations use pure-Rust crates:

| Purpose | Crate | Version |
| --- | --- | --- |
| SSH key parsing & generation (ML-DSA hybrid, Ed25519, ECDSA, RSA) | `ssh-key` | 0.7.1 |
| BIP-39 24-word mnemonic generation & validation | `bip39` | 3.0 |
| Deterministic derivation RNG | `rand_chacha` + `sha2` | 0.10 / 0.11 |
| Vault key derivation (Argon2id) | `argon2` | 0.6 |
| Vault authenticated encryption (XChaCha20-Poly1305) | `chacha20poly1305` | 0.11 |
| TOTP (RFC 6238) | `totp-rs` | 6.0 |
| Secret buffer wiping | `zeroize` | 1.9 |
| OS credential store integration | `keyring` | 3.6 |

## Safety & Atomic Persistence

- `#![forbid(unsafe_code)]` is enforced in the root crate, `aegispq-crypto-ssh`, `aegispq-vault`, and `aegispq-ssh-config`.
- Targeted Windows `unsafe` code for protected DACLs and write-through replacement lives exclusively in `crates/fs/src/windows_private_file.rs`.
- Sensitive files (private keys, vaults, preferences, SSH config backups) are written via `aegispq_fs::write_atomic` using sibling temp files, `sync_all`, private creation-time permissions, and atomic replacement or no-clobber hard-linking.

## Further Reading

- [Security Model and Limitations](security-model.md)
- [Dependency and API Research](dependency-research.md)
- [Settings Design Research](settings-design-research.md)
