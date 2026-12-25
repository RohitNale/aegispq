# AegisPQ Documentation

Welcome to the AegisPQ documentation hub. AegisPQ is an offline-first, 100% Rust desktop application for auditing SSH keys against post-quantum risk, generating hybrid ML-DSA + classical keys, managing `~/.ssh/config` hosts, and storing secrets in an encrypted local vault.

> **Note:** AegisPQ has no accounts, no cloud sync, and no telemetry. All key material, host configurations, and vault entries remain on your device unless you explicitly run a TCP reachability probe or check GitHub for updates.

## 01 — Getting Started

- [Installation](01-getting-started/installation.md) — Download prebuilt releases, verify checksums, or build from source on Windows, macOS, and Linux.
- [Quickstart](01-getting-started/quickstart.md) — Run your first SSH key audit, generate a hybrid post-quantum key, and create your local vault in minutes.
- [Configuration](01-getting-started/configuration.md) — Default file locations, `preferences.json` options, appearance, zoom, and custom SSH/vault paths.

## 02 — User Guides

- [Security Audit](02-user-guides/security-audit.md) — Scan `~/.ssh`, understand risk classifications and posture scores, and run 1-click key migration.
- [SSH Key Generator](02-user-guides/ssh-key-generator.md) — Generate hybrid ML-DSA and classical keys, encrypt private keys, and derive deterministic keys with BIP-39.
- [SSH Host Manager](02-user-guides/ssh-host-manager.md) — Filter `~/.ssh/config` hosts, test TCP reachability, and safely rotate `IdentityFile` entries with automatic backups.
- [Secret Vault](02-user-guides/secret-vault.md) — Set up your encrypted vault, manage secrets, generate passwords/passphrases, use TOTP codes, and configure auto-lock.
- [Updates and Settings](02-user-guides/updates-and-settings.md) — Customize theme and UI scale, navigate Settings, check for new releases manually, and review logs.

## 03 — Architecture and Concepts

- [System Overview](03-architecture-and-concepts/system-overview.md) — Workspace architecture, data flow, cryptographic stack, and atomic file storage.
- [Security Model and Limitations](03-architecture-and-concepts/security-model.md) — Data boundaries, key/vault handling, OpenSSH compatibility, and honest limitations.
- [Dependency and API Research](03-architecture-and-concepts/dependency-research.md) — Historical research notes on crate selection and OpenSSH hybrid wire formats.
- [Settings Design Research](03-architecture-and-concepts/settings-design-research.md) — Historical design notes behind the Settings screen and preferences schema.

## 04 — Reference

- [Keyboard Shortcuts](04-reference/keyboard-shortcuts.md) — Global shortcuts, command palette actions, and application menu reference.
- [Configuration Reference](04-reference/configuration-reference.md) — Complete `preferences.json` schema, vault file format, and OS-specific data/log paths.
- [Release and Packaging](04-reference/release-and-packaging.md) - Automated release matrix, archive naming, checksums, build provenance, and Rustyard listing manifest.
- [Package Distribution](04-reference/package-distribution.md) - Package-manager manifest generation, status reporting, optional publish automation, secrets, validation commands, limitations, and install tests for WinGet, Scoop, Chocolatey, Homebrew, Flathub, AUR, Nix, Rustyard, and crates.io feasibility.
- [Rustyard Listing Research](04-reference/rustyard-listing-research.md) — Rustyard manifest schema, release asset rules, PR submission process, and install behavior.

## 05 — Troubleshooting

- [FAQ and Common Issues](05-troubleshooting/faq.md) — Answers for OpenSSH 10.6+ compatibility, build errors, forgotten vault passwords, clipboard clearing, and log locations.

## Project Policies and History

- [Project Overview](../README.md)
- [Contributing](../CONTRIBUTING.md)
- [Security Vulnerability Reporting](../SECURITY.md)
- [Changelog](../CHANGELOG.md)
- [Trademark Policy](../TRADEMARK.md)
- [Third-Party Notices](../THIRD_PARTY_NOTICES.md)
- [License](../LICENSE)
