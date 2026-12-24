# AegisPQ

**Offline post-quantum SSH defense — audit, migrate, generate, and store secrets.**
A 100% Rust desktop app (GPUI) with no Electron, no WebView, no OpenSSL, no telemetry, and no network calls.

AegisPQ answers one question a developer can act on today: *which of my SSH keys will a cryptographically relevant quantum computer break, and what do I replace them with?* It scans key material on disk, scores your posture, generates hybrid ML-DSA + classical keys, rotates `~/.ssh/config` hosts, and keeps passphrases/tokens in an encrypted local vault.

## Features

### Post-quantum readiness audit
- Scans a directory (defaults to `~/.ssh`) for OpenSSH private keys, public keys, and `authorized_keys`.
- Classifies every key:
  - **Hybrid PQC Safe** — ML-DSA-44 + Ed25519, ML-DSA-87 + P-384 (hybrid composite signatures).
  - **Interim Stop-Gap** — RSA ≥ 3072, ECDSA P-384 / P-521.
  - **At Risk** — Ed25519, ECDSA P-256, RSA < 3072, DSA.
- Dashboard shows posture score (0–100), keys scanned, hybrid PQC coverage, migration queue, a risk distribution bar, and a per-key inventory with fingerprints.
- **1-click migration** — generates a fresh `ML-DSA-44 + Ed25519` key into `<name>_pqc` (never overwriting an existing file), then offers to bind any hosts whose `IdentityFile` referenced the old key.

### SSH key generator
- Algorithms: `ML-DSA-44 + Ed25519`, `ML-DSA-87 + P-384`, `RSA-4096`, `ECDSA P-384`, `RSA-3072`, `Ed25519`.
- Optional passphrase encryption (OpenSSH private key format).
- Copy public key, save key pair into `~/.ssh` (or chosen directory); existing files are never overwritten.
- **BIP-39 deterministic derivation** — 24-word recovery phrase, confirmation of two requested words, then the same phrase + algorithm + index 0 derives the same key on any machine.
  - `SHA-256("AegisPQ/ssh-key-derivation/v1" || seed || algorithm || index)` seeds a ChaCha20 RNG that drives `ssh-key`'s generator.
- Generated keys require **OpenSSH 10.6+** for hybrid `ssh-mldsa44-ed25519` / `ssh-mldsa87-p384` key types.

### SSH host manager
- Parses and edits `~/.ssh/config` while preserving comments, formatting, wildcard blocks, and unrelated directives.
- Filter hosts by alias, hostname, or user.
- TCP reachability test per host with measured latency.
- Rotate `IdentityFile` across selected hosts with an atomic write; the previous config is backed up to `config.aegispq-backup-<UTC timestamp>` before any change.
- Wildcard / global `Host` blocks are never modified.

### Encrypted secret vault
- One master password protects the vault file (`vault.aegis`, stored at `%APPDATA%\AegisPQ\` on Windows, equivalent app-data paths on macOS/Linux).
- **Argon2id** (64 MiB memory, 3 passes, 1 lane) derives the 256-bit key from a random salt.
- **XChaCha20-Poly1305** encrypts all entries; the header (magic, KDF params, salt, nonce) is bound as AEAD associated data.
- Categories: SSH Passphrases, Logins & Passwords, API Tokens & Env Secrets, Recovery Codes.
- Built-in generator: random passwords with optional symbols, or EFF-wordlist passphrases; live entropy bits and offline crack-time estimates.
- TOTP (RFC 6238) secrets with live code preview and countdown.
- **Auto-lock after 5 minutes** of inactivity; manual **Lock now** (`Ctrl+L`).
- **Clipboard auto-clear after 30 seconds** for secrets copied from the vault.
- Optional "remember in OS keyring" stores the master password in Windows Credential Manager / macOS Keychain / Linux Secret Service. Off by default.

## Security model and honest limitations

- **Offline by design.** No account, no sync, no telemetry, no network requests from the app itself (the only sockets opened are user-initiated TCP reachability probes to SSH hosts).
- **Local-only scanning.** Private keys are parsed in memory to classify them; key content is never uploaded, logged, or written anywhere except where you explicitly save a new key.
- **Zeroization.** Sensitive buffers (vault secrets, passphrase fields, recovery phrase, generated private key string) are wiped on change/drop where ownership allows; clipboard secrets are overwritten after 30 s.
- **Clipboard caveat.** Clipboard managers or other apps may retain copied values; the 30-second clear is best-effort and cannot revoke copies already consumed.
- **No remote changes.** Migration and host rotation edit local files only. It does not log into servers or edit `authorized_keys` remotely — install the new public key on each server yourself.
- **Vault recovery.** There is no password recovery; losing the master password loses the vault. The file format is versioned (`AEGPQV1`), with bounded KDF parameters to avoid unbounded allocation on malformed input.
- **Hybrid keys** are for OpenSSH 10.6+ clients/servers. Older servers may reject them — keep an approved interim key where required.
- **Not audited.** This is a source-available 0.1.0 project, not a formally audited cryptographic product. Review the code and threat model for your environment.

## Run and build

Requires a Rust toolchain supporting edition 2024 (developed with Rust 1.100.1).

```powershell
cargo run --release
```

Platform prerequisites for building:

- **Windows** — MSVC build tools and the Rust `x86_64-pc-windows-msvc` target.
- **macOS** — Xcode Command Line Tools.
- **Linux** — X11/Wayland and graphics headers, for example on Debian/Ubuntu:

  ```bash
  sudo apt-get install -y \
    build-essential pkg-config clang libclang-dev \
    libxkbcommon-dev libxkbcommon-x11-dev libwayland-dev wayland-protocols \
    libxcb1-dev libxcb-randr0-dev libxcb-xfixes0-dev libxcb-shape0-dev \
    libxcb-keysyms1-dev libxcb-icccm4-dev libxcb-xkb-dev libx11-xcb-dev \
    libfontconfig1-dev libasound2-dev libvulkan-dev
  ```

Verification:

```bash
cargo test --workspace
cargo clippy --workspace --all-targets -- -D warnings
cargo build --release
```

## Keyboard shortcuts

| Shortcut | Action |
| --- | --- |
| `Ctrl/Cmd + K` | Open or close the command palette |
| `Ctrl/Cmd + 1` | Security Audit |
| `Ctrl/Cmd + 2` | SSH Keys |
| `Ctrl/Cmd + 3` | Secret Vault |
| `Ctrl/Cmd + 4` | SSH Hosts |
| `Ctrl/Cmd + R` | Rescan keys (Audit) / reload `~/.ssh/config` (Hosts) |
| `Ctrl/Cmd + L` | Lock the vault |
| `Tab` | Next input field |
| `Enter` | Submit current field / run palette selection |
| `Esc` | Close palette or migration modal, clear selection/input |

The command palette also runs: generate a new SSH key, rescan keys, reload SSH config, lock vault, quit.

## Project layout

| Path | Purpose |
| --- | --- |
| `src/` | GPUI desktop app: `main.rs`, `theme.rs` (design tokens/widgets), `ui.rs` (shared layout helpers), `app.rs` (state machine, audit/key/vault/host orchestration, palette), `views/` (`chrome`, `audit`, `keys`, `vault`, `hosts`, `overlay`) |
| `crates/crypto-ssh` | Pure-Rust key generation, OpenSSH key parsing/classification, BIP-39 deterministic derivation, directory audit and posture scoring |
| `crates/vault` | Vault file format (`AEGPQV1`), Argon2id + XChaCha20-Poly1305, password/passphrase generator, TOTP, OS keyring wrapper |
| `crates/ssh-config` | Formatting-preserving OpenSSH config parser/writer, IdentityFile rotation with backups, TCP reachability test |
| `assets/fonts/` | Bundled Source Sans 3 and JetBrains Mono fonts (embedded into the binary) |
| `docs/RESEARCH.md` | Dependency/API research notes and version matrix behind the implementation |
| `PRODUCT.md` / `DESIGN.md` | Durable product truth and the visual design system |
| `rustyard/aegispq.toml` | Rustyard registry manifest ready for submission |
| `.impeccable/config.json` | Design-quality tooling configuration |

All cryptographic primitives are pure-Rust crates: `ssh-key` 0.7, `bip39` 3.0, `argon2` 0.6, `chacha20poly1305` 0.11, `sha2` 0.11, `rand` / `rand_chacha`, `zeroize`, `totp-rs` 6.0.

## Release

Pushing a `v*` tag triggers `.github/workflows/release.yml`, which builds:

- `x86_64-unknown-linux-gnu`
- `aarch64-apple-darwin`
- `x86_64-apple-darwin`
- `x86_64-pc-windows-msvc`

and publishes `.tar.gz` (Unix) / `.zip` (Windows) archives plus a `SHA256SUMS` file to the GitHub Release. Assets are named `aegispq-<tag>-<target>.<ext>`.

## Rustyard listing

`rustyard/aegispq.toml` is the registry manifest for [Rustyard](https://rustyard.store). Once this repository is public and a `v*` release has been published, copy it to `registry/apps/aegispq.toml` in a pull request to `rustyardorg/rustyard`. It uses only documented manifest fields (`name`, `id`, `description`, `repository`, `category`, `gui`, `binaries`, `keywords`) and a category that exists in the registry (`system`).

## License

MIT — see [LICENSE](LICENSE).
