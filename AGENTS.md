# AegisPQ — AGENTS.md

Self-improving instruction set for coding agents working in this repository.

---

## Project Overview

AegisPQ is a **100% Rust desktop application** built with GPUI. It provides:

- **Post-quantum SSH key audit** — scans `~/.ssh`, classifies keys by quantum risk
- **SSH key generator** — hybrid ML-DSA + Ed25519, BIP-39 deterministic derivation
- **SSH host manager** — parses/edits `~/.ssh/config`, TCP reachability, identity rotation
- **Encrypted secret vault** — Argon2id + XChaCha20-Poly1305, TOTP, password generator

Offline-first. No telemetry. Network limited to user-initiated TCP probes and GitHub release check.

---

## Repository Structure

```
aegispq/
├── AGENTS.md                  ← this file
├── Cargo.toml                 ← workspace + root package
├── Cargo.lock
├── build.rs                   ← Windows resource embedding (winresource)
├── DESIGN.md                  ← design tokens (colors, typography, spacing)
├── PRODUCT.md                 ← product requirements
├── README.md                  ← feature docs, security model
├── CHANGELOG.md               ← release history (English)
├── CONTRIBUTING.md            ← contributor guide (English)
├── SECURITY.md                ← vulnerability reporting policy
├── TRADEMARK.md               ← project branding policy
├── THIRD_PARTY_NOTICES.md     ← bundled asset attribution
├── LICENSE                    ← project license (MIT)
├── LICENSES/                  ← bundled third-party license texts
│
├── assets/
│   ├── fonts/                 ← Source Sans 3, JetBrains Mono (bundled TTFs)
│   ├── favicon.ico            ← Windows icon
│   ├── logo.png               ← Window icon (decoded at runtime)
│   └── logo.svg
│
├── src/                       ← root binary crate `aegispq`
│   ├── main.rs                ← entry point: font loading, window creation, gpui_kit::init
│   ├── app.rs                 ← AegisApp coordinator, keyboard dispatch, feature actions
│   ├── clipboard.rs           ← ClipboardGuard timed ownership tracking for auto-clear
│   ├── input.rs               ← InputTarget enum, Tab traversal, printable key helper
│   ├── migration.rs           ← SSH key migration workflow (naming, keygen, host rebind)
│   ├── preferences.rs         ← Preferences load/save with explicit path seam, path validation
│   ├── theme.rs               ← Appearance, tokens, zoom scaling (`px`), StatusMessage
│   ├── ui.rs                  ← shared UI helpers (depends one-way on `theme`)
│   ├── updates.rs             ← GitHub release check (reqwest + semver)
│   ├── assets.rs              ← include_bytes! for logo
│   └── views/                 ← per-screen render modules
│       ├── mod.rs             ← render_app: root div, key routing, overlay dispatch
│       ├── settings.rs        ← preferences and project information
│       ├── audit.rs           ← Security Audit screen
│       ├── keys.rs            ← SSH Keys screen (generator + mnemonic flow)
│       ├── vault.rs           ← Password & Secret Vault screen
│       ├── hosts.rs           ← SSH Hosts screen
│       ├── chrome.rs          ← sidebar, topbar, status bar
│       └── overlay.rs         ← palette, migrate modal, update dialog, about
│
├── crates/                    ← workspace library crates
│   ├── fs/                    ← `aegispq-fs`
│   │   ├── Cargo.toml         ← windows-sys (Windows DACL / atomic replace)
│   │   └── src/
│   │       ├── lib.rs         ← write_atomic(path, bytes, WriteOptions)
│   │       └── windows_private_file.rs ← Windows DACL & write-through replace
│   │
│   ├── crypto-ssh/            ← `aegispq-crypto-ssh`
│   │   ├── Cargo.toml         ← ssh-key, bip39, rand_chacha, aegispq-fs
│   │   └── src/
│   │       ├── lib.rs         ← public API: scan, generate, derive, write
│   │       ├── audit.rs       ← key scanning, classification, AuditReport
│   │       └── keygen.rs      ← key generation, validate_key_name, write_key_pair
│   │
│   ├── vault/                 ← `aegispq-vault`
│   │   ├── Cargo.toml         ← argon2, chacha20poly1305, totp-rs, keyring (per-OS)
│   │   ├── data/              ← test fixtures / sample data
│   │   └── src/
│   │       ├── lib.rs         ← Vault struct, create/unlock, VaultEntry, encryption
│   │       ├── generator.rs   ← password/passphrase generation, entropy calc
│   │       ├── keyring_store.rs ← OS keyring integration (Windows/macOS/Linux)
│   │       └── totp.rs        ← RFC 6238 TOTP
│   │
│   └── ssh-config/            ← `aegispq-ssh-config`
│       ├── Cargo.toml
│       └── src/
│           └── lib.rs         ← SshConfig parser, HostEntry, atomic backup writer
│
├── docs/
│   ├── README.md              ← documentation index
│   ├── SECURITY_MODEL.md      ← security design and limitations
│   ├── RESEARCH.md            ← dependency/API research notes
│   └── SETTINGS_RESEARCH.md   ← settings design research
│
├── rustyard/
│   └── aegispq.toml           ← rustyard config
│
├── .github/
│   └── workflows/             ← CI (GitHub Actions)
│
├── .impeccable/
│   └── config.json            ← impeccable tool config
│
├── .vscode/                   ← editor settings and MCP example
├── .opencode/
│   └── skills/                ← OpenCode project skills (gpui, gpui-kit, gpui-kit-design-guides)
├── target/                    ← build artifacts (gitignored)
└── .gitignore
```

The local `.vscode/mcp.json` is intentionally ignored; contributors can copy `.vscode/mcp.example.json` and provide their own credentials locally.

---

## Build & Run

```bash
# Build (debug)
cargo build

# Build (release, LTO + strip + panic=abort)
cargo build --release

# Run
cargo run

# Run specific binary
cargo run --bin aegispq

# Test all crates
cargo test

# Lint
cargo clippy --all-targets -- -D warnings

# Format check
cargo fmt --check
```

**Prerequisites:** Rust edition 2024 (Rust 1.85+), Windows/macOS/Linux. GPUI 0.3.x compiles natively (no WebView/Electron).

---

## Architecture

### Data flow

```
main.rs
  └─ load_fonts() + gpui_kit::init(cx)
  └─ cx.open_window()
       └─ cx.new(app::AegisApp::new)     ← single root entity
            ├─ scan_directory(~/.ssh)     ← initial audit
            ├─ SshConfig::load(~/.ssh/config)
            ├─ Vault::unlock (if exists)
            └─ cx.spawn(on_tick loop)     ← 1s housekeeping (TOTP, clipboard, auto-lock)

views::render_app()
  ├─ chrome::sidebar / topbar / status_bar
  ├─ match app.view → audit | keys | vault | hosts
  └─ overlays: palette | migrate | update | about
```

### Key patterns

- **Single `AegisApp` entity** holds all state. Views read via `app: &mut AegisApp`.
- **Settings navigation** is a first-class view with a secondary category rail; the primary sidebar collapses to a 64px icon/abbreviation rail.
- **Keyboard routing** in `app.rs::on_key_down` — root handler, not per-field listeners.
- **InputTarget enum** routes typed characters to active text field (`input_mut`).
- **Background work** via `cx.spawn` + `background_executor()` → `this.update(cx, ...)` for state mutation.
- **Zeroize on drop** for secrets: `EntryDraft`, passphrase fields, mnemonic phrases.
- **Atomic file writes** with backup rotation (`ssh-config` crate).
- **Status messages** via `theme::StatusMessage` (info/success/warning/danger).

### Security invariants

- `#![forbid(unsafe_code)]` in root crate, `crypto-ssh`, `vault`, and `ssh-config` (targeted Windows `unsafe` lives solely in `crates/fs/src/windows_private_file.rs`)
- Private keys never leave disk unless user explicitly saves
- Vault secrets wiped on auto-lock (300s idle) and on exit (`prepare_for_exit`)
- Clipboard auto-clears after 30s (only if hash still matches)
- No network on startup; update check only on user action

---

## External References

### GPUI-Kit (UI component library)

| Resource | URL |
|----------|-----|
| Official docs | https://gpui-kit.com/docs/ |
| Rust API reference | https://docs.rs/gpui-kit/latest/gpui_kit/ |
| Crates.io | https://crates.io/crates/gpui-kit |

**Version in use:** `gpui-kit = "1.1.0"` with features `["gpui-pre", "component"]`

**Key types used:** `TitleBar`, `gpui_kit::init(cx)`, `gpui_kit::component::*`

### GPUI (rendering framework)

| Resource | URL |
|----------|-----|
| GitHub | https://github.com/zed-industries/zed/tree/main/crates/gpui |
| API reference | https://docs.rs/gpui/latest/gpui/ |

**Version in use:** `gpui = "0.3.0"`, `gpui_platform = "0.3.0"`

**Key types:** `App`, `Context<T>`, `Window`, `FocusHandle`, `div()`, `IntoElement`, `KeyDownEvent`

### Core crypto dependencies

| Crate | Purpose | Version |
|-------|---------|---------|
| `ssh-key` | Key parsing/generation (ML-DSA, Ed25519, RSA, ECDSA) | 0.7.1 |
| `bip39` | Mnemonic generation/validation | 3.0 |
| `argon2` | Vault KDF | 0.6 |
| `chacha20poly1305` | Vault AEAD | 0.11 |
| `totp-rs` | TOTP codes | 6.0 |
| `keyring` | OS credential store | 3.6 |
| `windows-sys` | Windows file DACL | 0.61.2 |

---

## Code Conventions

- **Edition 2024** — let-else chains, `if let` guards, `std::io::IsTerminal`, async fn in traits
- **Error handling** — `thiserror` in library crates, `Result<T, E>` propagated to UI
- **Naming** — snake_case for functions/vars, PascalCase for types, `SCREAMING_SNAKE_CASE` for constants
- **Module docs** — `//!` doc comments at top of every file
- **Testing** — unit tests in each crate, `tempfile` for filesystem fixtures
- **Windows DACL** — private key files get restrictive ACLs via `windows_private_file.rs`

---

## Self-Improving Instructions

### When to update this file

1. **New crate added** → add to `Repository Structure` tree and `External References` if it has external docs
2. **New view/screen** → add to `src/views/` tree and update `Architecture → Data flow`
3. **New dependency with public docs** → add URL to `External References`
4. **Build command changes** → update `Build & Run` section
5. **New security invariant** → add to `Security invariants`
6. **Architecture pattern change** → update `Key patterns`

### Self-healing checklist (run periodically or on suspicion of staleness)

```
[ ] Verify folder tree matches actual directory listing (run: ls or tree)
[ ] Verify Cargo.toml dependency versions match this file's tables
[ ] Verify all external URLs are reachable (HEAD request)
[ ] Verify build commands still work (cargo build, cargo test, cargo clippy)
[ ] Verify architecture description matches current main.rs / app.rs / views/mod.rs
[ ] Remove any references to deleted files or crates
[ ] Add any new files/directories not yet listed
```

### How to regenerate the folder tree

```bash
# From repo root — produces the tree section
git ls-files | sed 's|[^/]*/|  |g' | sed 's|^|  |'
```

Or manually: list each directory's immediate children recursively, skip `target/`, `.git/`, and hidden dirs not in `.github/`, `.impeccable/`, `.vscode/`.

### Conflict resolution

If this file contradicts:
- **Cargo.toml** → Cargo.toml wins (source of truth for deps)
- **Actual source code** → source wins (update this file)
- **DESIGN.md** → DESIGN.md wins for visual tokens
- **README.md** → README.md wins for user-facing feature descriptions

---

## Common Tasks

| Task | Where to start |
|------|----------------|
| Add new UI screen | `src/views/mod.rs` (dispatch) + new `src/views/<name>.rs` + `View` enum in `src/app.rs` |
| Add keyboard shortcut | `src/app.rs::on_key_down` (global) or `views/mod.rs` root handler |
| Add palette command | `PALETTE_ITEMS` + `PaletteAction` enum in `src/app.rs` |
| Modify vault crypto | `crates/vault/src/lib.rs` |
| Modify key generation | `crates/crypto-ssh/src/keygen.rs` |
| Modify SSH config parsing | `crates/ssh-config/src/lib.rs` |
| Add new color/theme token | `src/theme.rs` + `DESIGN.md` |
| Add test fixture | `crates/<crate>/data/` or use `tempfile` |
| Update CI | `.github/workflows/` |
