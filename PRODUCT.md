# Product

<!-- impeccable:product-schema 1 -->

## Platform

adaptive

## Stack

100% Rust native desktop app. GPUI 0.3.0 (`gpui` + `gpui_platform`) on Rust edition 2024; no Electron, no WebView, no C/OpenSSL dynamic linking. Pure-Rust cryptography: `ssh-key` 0.7 (OpenSSH key formats, ML-DSA hybrids, BIP-39 seed path via `bip39` 3.0), `argon2` 0.6, `chacha20poly1305` 0.11, `sha2` 0.11, `totp-rs` 6.0, `zeroize` 1.9. Workspace crates: `crates/crypto-ssh`, `crates/vault`, `crates/ssh-config`. Windows is the primary tested host; macOS and Linux are release targets.

## Users

Security-conscious developers, sysadmins, and platform/DevSecOps engineers who manage SSH keys and `~/.ssh/config` on their own workstation and need to understand and reduce post-quantum exposure without uploading key material anywhere.

Secondary audience: team leads standardizing SSH hygiene across developer machines, who want an offline tool that produces a clear inventory and migration path.

## Product Purpose

Audit local SSH key material against post-quantum risk, migrate keys to hybrid ML-DSA + classical algorithms, generate deterministic or random replacement keys, manage `~/.ssh/config` hosts with safe IdentityFile rotation, and keep SSH passphrases/tokens in an encrypted local vault.

Success means a user can go from "which of my keys are quantum-vulnerable?" to "all my hosts use hybrid PQC keys, and my adjacent secrets are encrypted at rest" in one offline session — without any key material leaving the machine.

## Positioning

An offline, native, 100% Rust desktop defense console that connects post-quantum SSH risk assessment to action: scan → classify → generate a hybrid replacement → bind hosts → store the passphrase. No cloud dashboard, no key upload, no browser shell, and no vendor account. The classification vocabulary is explicit and honest: **Hybrid PQC Safe**, **Interim Stop-Gap**, **At Risk**.

## Operating Context

- Runs on Windows, macOS, and Linux workstations, including air-gapped environments.
- Operates on local `~/.ssh` (private keys, `.pub` files, `authorized_keys`, `config`) and an encrypted vault file under the user's app-data directory.
- Sits alongside OpenSSH 10.6+ (required for hybrid `ssh-mldsa44-ed25519` and `ssh-mldsa87-p384` keys); older clients/servers may need an interim key.
- Does not connect to remote servers except for a user-initiated TCP reachability probe; installing a new public key on servers remains a manual user step.
- Used in short, focused desktop sessions: audit, generate/rotate, lock vault.

## Capabilities and Constraints

Confirmed capabilities:

- Directory audit of OpenSSH private keys, public keys, and `authorized_keys`; per-key classification, fingerprint, encryption status, posture score (0–100), hybrid coverage percentage, risk distribution, and migration queue.
- 1-click migration from an at-risk/interim key to a new `ML-DSA-44 + Ed25519` key stored as `<name>_pqc` (never overwrites existing files), with an optional bind of matching hosts in `~/.ssh/config`.
- Key generation for ML-DSA-44 + Ed25519, ML-DSA-87 + P-384, RSA-4096, ECDSA P-384, RSA-3072, Ed25519; optional passphrase encryption; public-key copy; save to `~/.ssh` without overwriting.
- BIP-39 deterministic derivation from a 24-word phrase with typed confirmation of two requested words; same phrase + algorithm + index 0 reproduces the key.
- Vault categories: SSH Passphrases, Logins & Passwords, API Tokens & Env Secrets, Recovery Codes; per-entry TOTP code with countdown; password/passphrase generator with entropy and crack-time estimates.
- SSH host manager: parse and filter `~/.ssh/config`, TCP reachability test with latency, rotate `IdentityFile` across selected hosts after backing up `config` to `config.aegispq-backup-<UTC timestamp>`. Wildcard/global blocks are preserved verbatim.
- Vault: Argon2id (64 MiB, 3 passes, 1 lane), XChaCha20-Poly1305 with header as AEAD associated data; auto-lock after 5 minutes idle; manual lock; clipboard secrets cleared after 30 seconds; optional OS keyring storage (off by default).
- Command palette (`Ctrl/Cmd+K`) and keyboard shortcuts for views (`Ctrl/Cmd+1..4`), rescan/reload (`Ctrl/Cmd+R`), lock vault (`Ctrl/Cmd+L`).

Durable constraints:

- Offline-first by design: no account, sync, telemetry, or background network calls. Network access is limited to user-initiated host TCP probes and the explicit GitHub Releases update check; no key, host-config, or vault data is sent.
- Private key material is never uploaded, logged, or persisted except when the user explicitly saves a newly generated key.
- No recovery mechanism for the vault master password.
- Clipboard auto-clear is best-effort; clipboard managers may retain copies.
- Not formally security-audited (0.1.0).
- Update checks are manual only, use HTTPS to the official GitHub Releases API, and link users to published release checksums; the application does not download, install, or cryptographically verify release archives.
- Release targets: `x86_64-unknown-linux-gnu`, `aarch64-apple-darwin`, `x86_64-apple-darwin`, `x86_64-pc-windows-msvc`.

Undecided / not yet established:

- Official package-manager channels (winget, Homebrew, crates.io), code-signing/notarization, auto-update, and cross-platform automated UI testing.

## Brand Commitments

- Name: **AegisPQ** — tagline **"Post-Quantum SSH Defense"**.
- Voice: precise, calm, technical, zero hype; state limitations plainly and never invent certainty.
- Visual identity is recorded in `DESIGN.md` (dark slate, cyan accent, typography, and forbidden stylistic devices).

## Evidence on Hand

- Running desktop application verified visually on Windows (Audit, Keys, Vault setup, Hosts, Command palette, key generation result, deterministic phrase panel).
- Bundled brand typography under `assets/fonts/` (Source Sans 3 Regular/Semibold/Bold, JetBrains Mono Regular/Medium/Bold).
- Dependency/API research in `docs/03-architecture-and-concepts/dependency-research.md`.
- No external testimonials, benchmarks, press coverage, or user studies exist; none should be fabricated.

## Product Principles

1. **Key material stays local.** All key, host-config, and vault workflows stay on-device; only explicitly requested update checks and SSH reachability probes use the network.
2. **Findings must end in an action.** Every risky finding offers a concrete migration; every write is preceded by a backup or collision check.
3. **Tell the truth about limits.** Distinguish hybrid PQC from stop-gaps, warn about OpenSSH version requirements, and disclose what the tool cannot protect.
4. **Safe defaults, explicit choices.** Encryption and auto-lock are defaults; secrets are masked; destructive actions require confirmation; keyring persistence is opt-in.
5. **100% Rust native.** One fast, self-contained binary with embedded fonts and no WebView or external runtime.

## Accessibility & Inclusion

- Keyboard-first operation: every field is reachable with `Tab`, `Enter` submits, `Esc` cancels, and all primary views/commands have keyboard shortcuts.
- Risk is never conveyed by color alone: text badges (`Hybrid PQC Safe`, `Interim Stop-Gap`, `256-Bit Curve Warning`) accompany semantic colors, and fingerprints/key material use monospace.
- Text contrast is tuned for a dark UI (primary text `#E8EEF4` on `#0B0F14`).
- Known gap: native screen-reader (UIA/NSAcessibility) semantics are not yet implemented in GPUI 0.3.0; treat this as a tracked accessibility gap for a future release.
