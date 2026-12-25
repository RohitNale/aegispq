<p align="center"><img src="assets/logo.svg" width="96" alt="AegisPQ logo"></p>

<h1 align="center">AegisPQ</h1>

<p align="center"><b>Offline post-quantum SSH defense — audit, migrate, generate, and store secrets.</b><br>
GPU-rendered in 100% Rust with GPUI. No Electron, no WebView, no OpenSSL, no telemetry.</p>

<p align="center">
  <a href="https://github.com/RohitNale/aegispq/releases"><img src="https://img.shields.io/github/v/release/RohitNale/aegispq?label=version&color=0ea5e9" alt="Latest release"></a>
  <a href="https://github.com/RohitNale/aegispq/stargazers"><img src="https://img.shields.io/github/stars/RohitNale/aegispq?style=flat&label=stars&color=0ea5e9" alt="GitHub stars"></a>
  <a href="Cargo.toml"><img src="https://img.shields.io/badge/Rust-2024%20Edition-ea580c" alt="Rust 2024 Edition"></a>
  <a href="docs/01-getting-started/installation.md"><img src="https://img.shields.io/badge/Platform-Windows%20%7C%20macOS%20%7C%20Linux-475569" alt="Windows, macOS, and Linux"></a>
  <a href="LICENSE"><img src="https://img.shields.io/badge/License-MIT-0ea5e9" alt="MIT License"></a>
  <a href="https://github.com/sponsors/RohitNale"><img src="https://img.shields.io/badge/Sponsor-%40RohitNale-ea4aaa?logo=githubsponsors&logoColor=white" alt="Sponsor @RohitNale"></a>
</p>

<p align="center">
  <img src=".github/assets/audit.png" alt="AegisPQ Security Audit screen showing posture score, key inventory, risk distribution, and 1-click hybrid post-quantum migration (personal paths, emails, and fingerprints redacted)">
</p>

<div align="center">

### Download

| Platform | Target | Release Assets |
| --- | --- | --- |
| **Windows (x64)** | `x86_64-pc-windows-msvc` | `aegispq-<version>-x86_64-setup.exe` (installer) · `aegispq-<version>-x86_64.exe` (portable) |
| **Windows (ARM64)** | `aarch64-pc-windows-msvc` | `aegispq-<version>-arm64-setup.exe` (installer) · `aegispq-<version>-arm64.exe` (portable) |
| **macOS (Apple Silicon)** | `aarch64-apple-darwin` | `aegispq-<version>-aarch64-apple-darwin.tar.gz` |
| **macOS (Intel)** | `x86_64-apple-darwin` | `aegispq-<version>-x86_64-apple-darwin.tar.gz` |
| **Linux (x64)** | `x86_64-unknown-linux-gnu` | `aegispq-<version>-x86_64-unknown-linux-gnu.tar.gz` |

[All releases](https://github.com/RohitNale/aegispq/releases) · [Checksum verification & install guide](docs/01-getting-started/installation.md) · [Quickstart](docs/01-getting-started/quickstart.md)

</div>

> [!IMPORTANT]
> Download AegisPQ only from [GitHub Releases](https://github.com/RohitNale/aegispq/releases), install via [Rustyard](docs/01-getting-started/installation.md#option-2-install-with-rustyard) once listed, or build it from source. Every release includes a `SHA256SUMS.txt` file—verify the checksum before extracting. AegisPQ's built-in **Check for updates** command checks release metadata only; it never downloads, installs, or executes updates automatically.

### Package Managers

GitHub Releases are the only currently available installation channel. Package manifests for WinGet, Scoop, Chocolatey, Homebrew Cask, Flathub, AUR, Nix, and Rustyard are **generated and validated** from v0.1.0 release metadata, but they are **not yet submitted or published**; crates.io is planned and disabled. Commands, automation, secrets, and status definitions are documented in [Package Distribution](docs/04-reference/package-distribution.md).

<table align="center">
  <tr>
    <td align="center" width="25%"><h3>0</h3>telemetry, accounts<br>or cloud sync<br><sub>offline by design</sub></td>
    <td align="center" width="25%"><h3>ML-DSA</h3>hybrid SSH keys<br><sub>+ Ed25519 / P-384</sub></td>
    <td align="center" width="25%"><h3>Argon2id</h3>XChaCha20-Poly1305<br><sub>64 MiB · 3 passes</sub></td>
    <td align="center" width="25%"><h3>0600</h3>owner-only writes<br><sub>Unix perms &amp; Windows DACL</sub></td>
  </tr>
</table>

## Why AegisPQ

- **Audit before you migrate.** Scans `~/.ssh` locally for private keys, public keys, and `authorized_keys`, scores your post-quantum posture (0–100), and flags classical keys that need upgrading.
- **Safe with your existing setup.** Never overwrites existing SSH keys. Updates to `~/.ssh/config` preserve comments and formatting, write atomically, and keep timestamped backups.
- **Hybrid post-quantum ready.** Generates `ML-DSA-44 + Ed25519` and `ML-DSA-87 + P-384` keys for OpenSSH 10.6+, plus interim stop-gap keys (`RSA-4096`, `ECDSA P-384`, `RSA-3072`, `Ed25519`) for older servers.
- **One local encrypted vault.** Store SSH passphrases, logins, API tokens, and TOTP codes under a single master password, with 5-minute auto-lock and 30-second best-effort clipboard clearing.
- **Native and fast.** Built in pure Rust with GPUI—no browser engine, no runtime bloat, and instant keyboard navigation.

If AegisPQ helps protect your SSH workflow, a ⭐ on GitHub helps others find it.

## Features

<table>
  <tr>
    <td width="50%" valign="top"><img src=".github/assets/keys.png" alt="AegisPQ SSH key generator showing ML-DSA-44+Ed25519 selected, optional passphrase, and BIP-39 recovery phrase toggle"><br><b>SSH Key Generator</b><br>Create hybrid post-quantum keys, interim stop-gaps, or deterministic keys reproducible from a 24-word BIP-39 recovery phrase. Nothing touches disk until you save.</td>
    <td width="50%" valign="top"><img src=".github/assets/vault.png" alt="AegisPQ encrypted secret vault initialization screen showing Argon2id and XChaCha20-Poly1305 settings"><br><b>Encrypted Secret Vault</b><br>Argon2id + XChaCha20-Poly1305 vault (<code>vault.aegis</code>) with EFF-wordlist password/passphrase generation, live RFC 6238 TOTP codes, and optional OS keyring unlock (off by default).</td>
  </tr>
  <tr>
    <td width="50%" valign="top"><img src=".github/assets/hosts.png" alt="AegisPQ SSH Hosts manager listing configured hosts with filter bar, reachability tests, and IdentityFile rotation (personal hosts and IPs replaced with RFC 5737 examples)"><br><b>SSH Host Manager</b><br>Filter <code>~/.ssh/config</code> hosts, run on-demand TCP reachability checks, and rotate <code>IdentityFile</code> entries atomically across selected hosts with timestamped backups.</td>
    <td width="50%" valign="top"><img src=".github/assets/palette.png" alt="AegisPQ Command Palette overlay opened with Ctrl+K"><br><b>Command Palette &amp; Settings</b><br>Jump anywhere with <code>Ctrl/Cmd + K</code>, switch between Light, Dark, and System themes, scale the UI from 80% to 160%, collapse the sidebar, and check for releases manually.</td>
  </tr>
</table>

<p align="center">
  <img src=".github/assets/settings.png" alt="AegisPQ Settings screen showing About and updates section with manual Check for updates button" width="85%">
  <br><sub>Settings › About &amp; updates — manual release checks only, no background network traffic.</sub>
</p>

> **Note:** Screenshots above have personal paths, emails, key fingerprints, and host entries redacted or replaced with RFC 5737 documentation addresses (`192.0.2.x`, `198.51.100.x`, `203.0.113.x`).

### Documentation

- **Getting Started:** [Installation](docs/01-getting-started/installation.md) · [Quickstart](docs/01-getting-started/quickstart.md) · [Configuration](docs/01-getting-started/configuration.md)
- **User Guides:** [Security Audit](docs/02-user-guides/security-audit.md) · [SSH Key Generator](docs/02-user-guides/ssh-key-generator.md) · [SSH Host Manager](docs/02-user-guides/ssh-host-manager.md) · [Secret Vault](docs/02-user-guides/secret-vault.md) · [Updates & Settings](docs/02-user-guides/updates-and-settings.md)
- **Architecture & Security:** [System Overview](docs/03-architecture-and-concepts/system-overview.md) · [Security Model](docs/03-architecture-and-concepts/security-model.md) · [Security Policy](SECURITY.md)
- **Reference:** [Keyboard Shortcuts](docs/04-reference/keyboard-shortcuts.md) · [Configuration Reference](docs/04-reference/configuration-reference.md) · [Release & Packaging](docs/04-reference/release-and-packaging.md) · [Package Distribution](docs/04-reference/package-distribution.md)
- **Troubleshooting:** [FAQ & Common Issues](docs/05-troubleshooting/faq.md)

[All documentation](docs/index.md) · [Changelog](CHANGELOG.md)

## FAQ

<details>
<summary><b>Why does my SSH server reject my new hybrid key?</b></summary>

Hybrid `ssh-mldsa44-ed25519` and `ssh-mldsa87-p384` keys require **OpenSSH 10.6+** on **both** the client and the remote server. For older servers, generate an interim stop-gap key (`RSA-4096` or `ECDSA P-384`) until the server is upgraded. See the [FAQ](docs/05-troubleshooting/faq.md#why-does-my-ssh-server-reject-my-new-hybrid-key) for details.

</details>

<details>
<summary><b>I forgot my vault master password. Can I recover it?</b></summary>

No. AegisPQ intentionally has no password recovery mechanism and no cloud backup. If you enabled **Remember in OS keyring**, you may still be able to unlock the vault on the same OS user account; otherwise, you must move or delete `vault.aegis` to create a new vault.

</details>

<details>
<summary><b>Will AegisPQ overwrite my existing SSH keys?</b></summary>

No. By design, AegisPQ refuses to overwrite existing private or public key files. During 1-click migration, if `<name>_pqc` already exists, it automatically chooses `<name>_pqc_2`, `<name>_pqc_3`, and so on.

</details>

<details>
<summary><b>Does AegisPQ send my keys or vault data over the internet?</b></summary>

No. AegisPQ performs network requests **only** when you explicitly click a host's TCP reachability **Test** button or trigger **Check for updates**.

</details>

<details>
<summary><b>Has AegisPQ undergone an independent security audit?</b></summary>

Not yet. Review the [Security Model and Limitations](docs/03-architecture-and-concepts/security-model.md) to understand the current design boundaries and trade-offs.

</details>

## Feedback

Found a bug, rough edge, or have an idea for improving AegisPQ? Open an issue on [GitHub Issues](https://github.com/RohitNale/aegispq/issues) with your OS, AegisPQ version, and steps to reproduce.

If the app fails to start or crashes, daily rolling logs (up to 7 files) and `aegispq-panic.log` are saved here:

| OS | Log Directory |
| --- | --- |
| **Windows** | `%LOCALAPPDATA%\AegisPQ\logs\` |
| **macOS** | `~/Library/Logs/AegisPQ/` |
| **Linux** | `$XDG_STATE_HOME/aegispq/logs/` *(fallback `~/.local/state/aegispq/logs/`)* |

> **Privacy reminder:** Always inspect logs and screenshots before attaching them to a public issue so you do not accidentally share local usernames, paths, or hostnames.

For **security vulnerabilities**, please do **not** open a public issue—report them privately following [SECURITY.md](SECURITY.md).

## Supporting AegisPQ

AegisPQ is free and open source, with no paid tier, no ads, and every feature available to everyone.

If AegisPQ saves you time or helps protect your SSH workflow, consider supporting ongoing development through [GitHub Sponsors](https://github.com/sponsors/RohitNale). Supporting is completely optional—using the app, filing clear bug reports, and sharing it with others help just as much.

## Building from source

AegisPQ requires a Rust toolchain supporting **edition 2024** (Rust 1.85+) and native platform build tools:

- **Windows:** Microsoft C++ Build Tools (MSVC) and the `x86_64-pc-windows-msvc` target.
- **macOS:** Xcode Command Line Tools (`xcode-select --install`).
- **Linux (Debian/Ubuntu):** X11, Wayland, font, and Vulkan development libraries—see the exact `apt-get` command in [Installation › Platform Prerequisites](docs/01-getting-started/installation.md#platform-prerequisites).

```bash
git clone https://github.com/RohitNale/aegispq.git
cd aegispq

cargo run --release            # build and launch the release binary
cargo test --workspace         # run all workspace tests
cargo clippy --workspace --all-targets -- -D warnings
cargo fmt --check
```

> **Note:** On Windows, debug builds (`cargo run`) attach a console window for logs, while release builds (`cargo run --release`) launch as a native GUI without a console.

See [CONTRIBUTING.md](CONTRIBUTING.md) for contributor guidelines and [System Overview](docs/03-architecture-and-concepts/system-overview.md) for how the workspace crates are organized.

## Privacy

AegisPQ does not collect telemetry, require an account, or sync data to any server. Private key contents are parsed locally and never uploaded or logged. Sensitive files (keys, `vault.aegis`, `preferences.json`, and SSH config backups) are written atomically with owner-only permissions (`0600` on Unix, owner-only protected DACL on Windows).

The only outbound network activity is:

1. User-initiated TCP reachability probes in **SSH Hosts**, and
2. User-initiated **Check for updates** requests to the GitHub Releases API (`https://api.github.com/repos/RohitNale/aegispq/releases/latest`).

## Acknowledgements

AegisPQ is built with [GPUI](https://github.com/zed-industries/zed/tree/main/crates/gpui) and [gpui-kit](https://gpui-kit.com/docs/), using Rust cryptographic crates including `ssh-key`, `bip39`, `argon2`, `chacha20poly1305`, `totp-rs`, and `keyring`.

## License

AegisPQ is licensed under the [MIT License](LICENSE). Bundled assets retain their respective licenses; see [THIRD_PARTY_NOTICES.md](THIRD_PARTY_NOTICES.md) and [TRADEMARK.md](TRADEMARK.md).
