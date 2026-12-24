# AegisPQ

[![License: MIT](https://img.shields.io/badge/License-MIT-blue.svg)](LICENSE)
[![Rust: 2024 Edition](https://img.shields.io/badge/Rust-2024%20Edition-orange.svg)](Cargo.toml)
[![Platform](https://img.shields.io/badge/Platform-Windows%20%7C%20macOS%20%7C%20Linux-lightgrey.svg)](docs/01-getting-started/installation.md)
[![Sponsor](https://img.shields.io/badge/Sponsor-%40RohitNale-ea4aaa?logo=githubsponsors&logoColor=white)](https://github.com/sponsors/RohitNale)

**Offline post-quantum SSH defense — audit, migrate, generate, and store secrets.**
AegisPQ is a 100% Rust desktop app (GPUI) with no Electron, no WebView, no OpenSSL, and no telemetry. It scans your local SSH keys for quantum risk, generates hybrid ML-DSA + classical keys, safely rotates `~/.ssh/config` hosts, and protects secrets in an encrypted local vault.

## Key Features

- **Post-quantum readiness audit** — Scans `~/.ssh` for private keys, public keys, and `authorized_keys`, scores your posture (0–100), and offers 1-click migration to hybrid `ML-DSA-44 + Ed25519` keys.
- **Hybrid SSH key generator** — Generates `ML-DSA-44 + Ed25519`, `ML-DSA-87 + P-384`, `RSA-4096`, `ECDSA P-384`, `RSA-3072`, and `Ed25519` keys, with optional OpenSSH encryption and BIP-39 24-word deterministic derivation.
- **SSH host manager** — Parses `~/.ssh/config` while preserving comments and formatting, tests TCP reachability on demand, and rotates `IdentityFile` entries atomically with timestamped backups.
- **Encrypted secret vault** — Argon2id + XChaCha20-Poly1305 vault (`vault.aegis`) with EFF-wordlist password/passphrase generation, live RFC 6238 TOTP codes, 5-minute auto-lock, 30-second clipboard clearing, and optional OS keyring unlock.
- **Local-first UX** — Light/Dark/System themes, persistent 80–160% zoom, collapsible sidebar, command palette (`Ctrl/Cmd + K`), and strictly manual GitHub release checks.

## Quickstart

Requires a Rust toolchain supporting **edition 2024** (Rust 1.85+), or download a prebuilt archive from [GitHub Releases](https://github.com/RohitNale/aegispq/releases).

```bash
git clone https://github.com/RohitNale/aegispq.git
cd aegispq
cargo run --release
```

For platform build prerequisites and checksum verification, see the [Installation guide](docs/01-getting-started/installation.md).

## Documentation

Browse the full [Documentation Hub](docs/index.md):

- **Getting Started:** [Installation](docs/01-getting-started/installation.md) · [Quickstart](docs/01-getting-started/quickstart.md) · [Configuration](docs/01-getting-started/configuration.md)
- **User Guides:** [Security Audit](docs/02-user-guides/security-audit.md) · [SSH Key Generator](docs/02-user-guides/ssh-key-generator.md) · [SSH Host Manager](docs/02-user-guides/ssh-host-manager.md) · [Secret Vault](docs/02-user-guides/secret-vault.md) · [Updates & Settings](docs/02-user-guides/updates-and-settings.md)
- **Architecture & Security:** [System Overview](docs/03-architecture-and-concepts/system-overview.md) · [Security Model](docs/03-architecture-and-concepts/security-model.md) · [Security Policy](SECURITY.md)
- **Reference:** [Keyboard Shortcuts](docs/04-reference/keyboard-shortcuts.md) · [Configuration Reference](docs/04-reference/configuration-reference.md) · [Release & Packaging](docs/04-reference/release-and-packaging.md)
- **Troubleshooting:** [FAQ & Common Issues](docs/05-troubleshooting/faq.md)

## Contributing

Contributions are welcome. Read [CONTRIBUTING.md](CONTRIBUTING.md) before opening a pull request, and check [CHANGELOG.md](CHANGELOG.md) and [TRADEMARK.md](TRADEMARK.md) for project policies. To report a security vulnerability privately, follow [SECURITY.md](SECURITY.md).

## Support

AegisPQ is free and open-source. If it helps protect your SSH workflow, consider supporting ongoing development through [GitHub Sponsors](https://github.com/sponsors/RohitNale).

## License

AegisPQ is licensed under the MIT License; see [LICENSE](LICENSE). Bundled assets retain their respective licenses; see [THIRD_PARTY_NOTICES.md](THIRD_PARTY_NOTICES.md).
