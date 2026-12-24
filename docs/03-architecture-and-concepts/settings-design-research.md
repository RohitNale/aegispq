# AegisPQ — Settings page research

Date: 2026-12-24. App version: `0.1.0` (Rust edition 2024, `gpui 0.3.0`, `gpui-kit 1.1.0`).

Evidence base:
- Repository files (paths below are repository-relative).
- Installed crate source for `gpui-component 1.1.0` under
  `$CARGO_HOME/registry/src/index.crates.io-*/gpui-component-1.1.0/`.
- Primary external design guidelines and desktop app docs (URLs cited inline).

---

## 1. Current repo state (what already exists)

AegisPQ already has several implicit or hardcoded preferences scattered across the root crate and library crates:

| Existing capability | Current location | Current state |
|---|---|---|
| UI zoom (`80%–160%`) | `src/ui.rs:12-24`, `src/app.rs:2174-2214` | Persisted as a **bare integer** in `preferences.json` next to `vault.aegis` (not valid JSON object yet; atomic temp-file + `sync_all` + `0o600` + `rename` already implemented) |
| Vault auto-lock timeout | `src/app.rs:43` | Hardcoded `AUTO_LOCK_SECS: u64 = 300` (5 min) |
| Clipboard auto-clear | `src/app.rs:42` | Hardcoded `CLIPBOARD_CLEAR_SECS: u64 = 30` (30 s) |
| OS keyring remember | `src/app.rs:344` | Per-session checkbox `vault_remember: bool` (off by default, `PRODUCT.md:50`) |
| Argon2id KDF params | `crates/vault/src/lib.rs:60-76` | Default `64 MiB / 3 passes / 1 lane`; stored per-vault in the AEAD-bound header (not a global UI pref) |
| Default SSH dir | `src/app.rs:416-418` | `aegispq_crypto_ssh::audit::ssh_dir()` (`~/.ssh`); editable only inside Audit's scan bar |
| Default key algorithm & name | `src/app.rs:451-452` | Hardcoded `key_algo_idx: 0` (`ML-DSA-44 + Ed25519`) and `"id_mldsa44_ed25519"` |
| SSH config path & backups | `src/app.rs:424`, `PRODUCT.md:49` | `default_config_path()` (`~/.ssh/config`); backups always written as `config.aegispq-backup-<UTC timestamp>` |
| Color palette | `src/theme.rs:16-43`, `DESIGN.md` | Hardcoded dark-only slate palette (`u32` hex constants); no light mode token table yet |
| Updates & About | `src/views/overlay.rs`, `src/views/chrome.rs:167,298` | Separate overlays triggered from sidebar brand click (`about_open`), Application Menu, or Command Palette (`CheckUpdates`) |
| Navigation & shortcuts | `src/views/chrome.rs`, `src/app.rs:208-334` | Fixed 232px sidebar with `01–04` views; `Ctrl/Cmd+1..4` switch views; `Ctrl/Cmd+K` palette; `Ctrl/Cmd+=/-/0` zoom |

Key design constraints from `PRODUCT.md` and `DESIGN.md`:
- **Offline-first, zero telemetry:** no background network calls; update checks are strictly manual (`PRODUCT.md:53-58`).
- **Operate-mode aesthetic:** flat surfaces (`surface` / `surface-2`), hairline `1px` borders, no nested cards, no gradients/glows, single cyan accent (`#4CC2FF`) (`DESIGN.md:148-156,227-244`).
- **No hard-coded colors outside `src/theme.rs`** (`DESIGN.md:251`).
- **Keyboard-first:** every control reachable by `Tab`, `Esc` cancels, palette/menu share action labels (`PRODUCT.md:88`, `DESIGN.md:187`).

---

## 2. Primary source findings

### 2.1 GPUI-Kit (`gpui-component 1.1.0`) theme & settings primitives

Verified directly in `gpui-component-1.1.0/src/`:

- **Theme switching (`src/theme/mod.rs`):**
  - `ThemeMode` supports `Light` and `Dark`; `Theme::change(mode, window, cx)` applies the active theme mode and `cx.refresh_windows()` redraws open windows (`src/theme/mod.rs:36-42`; also documented in the ecosystem guide referenced via https://gpui-kit.com/docs/ and https://gpui-kit.com/component/theme/).
  - `gpui_kit::init(cx)` loads `ThemeRegistry` and defaults to `ThemeMode::Light` (`src/theme/mod.rs:39-40`). **Note for AegisPQ:** `src/views/` and `src/theme.rs` currently bypass `cx.theme()` tokens and read static `u32` constants, so adding a Light/System theme requires either (a) migrating `src/theme.rs` to runtime palette lookup driven by `ThemeMode`, or (b) syncing `Theme::change(...)` with a `Palette` struct in `src/theme.rs`. Option (b) preserves AegisPQ's exact slate/cyan `DESIGN.md` tokens while keeping `gpui-kit` controls (TitleBar, dropdown menu) visually aligned.
  - Note: GPUI-Kit's `ThemeMode` does **not** include a `System` variant natively; "Follow system" maps to reading GPUI's `WindowAppearance` (`src/theme/mod.rs:7`) and applying `ThemeMode::Light` or `ThemeMode::Dark`.

- **Built-in `setting` module (`src/setting/`):**
  `gpui-component 1.1.0` ships a complete Settings hierarchy (`src/setting/mod.rs`, `src/setting/settings.rs:28-36`, `src/setting/item.rs:51-75`):
  ```text
  Settings
    SettingSection (optional sidebar heading)
      SettingPage
        SettingGroup
          SettingItem (title, description, keywords, Axis::Horizontal/Vertical)
            SettingField (Switch, Dropdown, Number, String, or custom Element)
  ```
  - Supports built-in sidebar search (`searchable: bool`), reset-to-default dirty state (`reset_handler`), responsive stacking below `480px` (`STACKED_LAYOUT_MAX_WIDTH` in `src/setting/settings.rs:24`), and programmatic reveal via `SettingsState`.
  - **Trade-off for AegisPQ:** adopting `gpui_kit::component::setting::Settings` saves building a nested search/sidebar widget, **but** its default styling pulls from `gpui-component`'s `Theme` tokens rather than `src/theme.rs`'s custom Operate-mode slate tokens, and its `String` field uses `InputState` rather than AegisPQ's hand-rolled root `on_key_down` `InputTarget` router (`src/app.rs:70-92`).
  - **Recommendation:** reuse AegisPQ's own `theme::panel()`, `theme::choice_chip()`, `ui::checkbox()`, and `theme::input_field()` inside a clean `src/views/settings.rs` view for v1 to keep visual fidelity and keyboard routing 100% consistent (no nested cards, no dual focus model). Revisit `component::setting` only if AegisPQ migrates fully to `gpui-component` theme tokens.

### 2.2 Microsoft Fluent / Windows 11 Settings guidelines

Source: Microsoft Learn — Windows app settings design guidelines (`https://learn.microsoft.com/en-us/windows/apps/design/app-settings/guidelines-for-app-settings`, Community Toolkit `SettingsCard` / `SettingsExpander`).

- **Scrollable full-page layout with max-width constraint (~1000–1100 px):** matches AegisPQ's existing `content-scroll` shell (`max_w(px(1200.))`, `p(px(24.))` in `src/views/mod.rs:42-49`).
- **Discrete horizontal row cards (`SettingsCard` pattern):** label + optional description on the left; interactive control right-aligned. Inside AegisPQ's flat `DESIGN.md` style, implement these as **hairline-divided rows inside one `theme::panel()`** per section (avoiding nested cards).
- **Expandable sub-options (`SettingsExpander` pattern):** keep primary rows calm; tuck advanced/secondary parameters (e.g., backup retention, config path details) behind a collapsible row or sub-section.
- **Control selection rules:**
  - Toggle/checkbox for binary on/off preferences.
  - Segmented choice chips or dropdown for 2–5 mutually exclusive options (e.g., Theme, Auto-lock timeout).
  - Never bury normal workflow actions (like "Generate Key" or "Rescan Now") in Settings — restrict Settings strictly to configuration and preferences.
- **Immediate application:** apply safe preference changes immediately without requiring a global Save button.
- **App Info footer:** place version, license, and troubleshooting/update info at the bottom (aligns with AegisPQ's `Updates & About` section).

### 2.3 Apple Human Interface Guidelines — Settings

Source: Apple Developer Documentation — Settings (`https://developer.apple.com/design/human-interface-guidelines/settings`).

- **Standard shortcut:** `Cmd+,` on macOS (`Ctrl+,` on Windows/Linux) should open Settings from anywhere, plus an entry in the Application Menu and Command Palette.
- **Navigation model:** toolbar or sidebar panes for multi-category settings; update the topbar breadcrumb/title to reflect the active category.
- **Remember last pane:** restore the last-viewed Settings category when reopening Settings within a session.
- **Live apply:** macOS desktop users expect preference toggles and selectors to take effect immediately rather than behind an Apply/Save modal.

### 2.4 Security & developer desktop app conventions

- **Zed editor (same GPUI stack):**
  Source: Zed Settings UI architecture (`https://zed.dev/docs/configuring-zed`, Zed engineering blog on unified typed settings schema).
  - Strongly typed Rust schema as single source of truth shared between the visual UI and `settings.json`.
  - Bidirectional sync between UI controls and a human-readable JSON file; unknown/forward fields tolerated so older/newer builds remain safe.
  - Clear separation between **default baseline** and **user overrides**.
  - Native GPUI reactivity: mutating state updates the in-memory struct, writes atomically to disk, and calls `cx.notify()`.
- **Bitwarden desktop app:**
  Source: Bitwarden Vault Timeout & Preferences (`https://bitwarden.com/help/vault-timeout/`, `https://bitwarden.com/help/bitwarden-preferences/`).
  - Dedicated **Account Security** / **Security** section for **Vault Timeout** (e.g., `1 min`, `5 min`, `15 min`, `1 hour`, `Never` — though for AegisPQ, prefer keeping a bounded max or warning if `Never` is offered) and timeout action.
  - Dedicated **Clipboard** clear timeout (`10 s`, `30 s`, `60 s`, `2 min`, `Never`) with honest disclosure that clipboard managers may retain copies.
- **1Password desktop app:**
  Source: 1Password Security & Auto-Lock (`https://support.1password.com/auto-lock/`).
  - Auto-lock idle timeout (`Settings → Security → Auto-Lock`), plus clear status copy for **OS unlock integration** (Windows Hello / Touch ID / keyring) kept explicitly opt-in or clearly labeled with its security trade-off.
  - Disclose clipboard limitations plainly rather than overpromising OS-level secrecy.

---

## 3. Recommended Settings page structure

### 3.1 Placement in AegisPQ's shell

- Add `View::Settings` to `src/app.rs::View` (shortcut `Ctrl/Cmd+,`, command palette item `"Open Settings"`, Application Menu item under `Actions` or `Display`).
- In `src/views/chrome.rs`, keep primary workspace nav as `01 Audit`, `02 Keys`, `03 Vault`, `04 Hosts`; place **Settings** cleanly in the sidebar footer area (above the "OFFLINE BY DESIGN" block, separated by a hairline rule) so it stays distinct from daily workflows and does not inflate the `01–04` workflow numbering.
- Inside the Settings view (`src/views/settings.rs`), use a **two-column Operate-mode layout** matching `src/views/hosts.rs` / `src/views/vault.rs`:
  - **Left category rail (~200px, flat, right hairline border):**
    1. `Appearance`
    2. `Security & Vault`
    3. `SSH & Keys`
    4. `Updates & About`
  - **Right scrolling content pane (max ~760px readable measure):**
    - Active category heading + 1-line summary.
    - One `theme::panel()` per logical group, with hairline-divided setting rows (`title` + `description` left, control right).
    - Remember `app.settings_tab` in memory for the session (per Apple HIG).

*(Optional alternative: a single scrolling page with anchored section headers also works cleanly for ~14 settings, as long as max-width stays ≤ 820px. The 4-tab rail keeps each pane scannable at small window sizes and leaves room to grow without clutter.)*

### 3.2 Visual row anatomy (no nested cards)

Each setting row inside a `theme::panel()`:
```text
┌──────────────────────────────────────────────────────────┐
│ SECTION LABEL                              (optional meta)│  ← surface-2 header band
├──────────────────────────────────────────────────────────┤
│ Setting Title                                 [Control]  │
│ Short, honest helper copy (max ~480px)                   │
├──────────────────────────────────────────────────────────┤  ← 1px border divider
│ Another Setting                               [Control]  │
│ Helper copy explaining default / limit                   │
└──────────────────────────────────────────────────────────┘
```

---

## 4. Setting inventory table

Scopes: **App** (global UI/behavior persisted in `preferences.json`), **Session** (runtime only or ephemeral), **Vault-file** (informational/per-vault, not overridden silently in JSON), **Read-only** (display/action).

| Category | Setting | Control type | Options / Range | Default | Scope | Persistence |
|---|---|---|---|---|---|---|
| **Appearance** | Theme mode | Choice chips | `Dark` \| `Light` \| `System` | `Dark` | App | `preferences.json` (`appearance.theme`) — *requires Phase 2 palette table in `src/theme.rs`* |
| **Appearance** | UI zoom | Choice chips / `−` `100%` `+` + Reset | `80%`–`160%` (step `10%`) | `100%` | App | `preferences.json` (`appearance.zoom_percent`) — *already exists as bare int* |
| **Appearance** | Monospace text size | Choice chips | `Compact (11px)` \| `Default (12px)` \| `Large (13px)` | `Default (12px)` | App | `preferences.json` (`appearance.mono_size`) — *optional Phase 2* |
| **Appearance** | Layout density | Choice chips | `Comfortable` \| `Compact` | `Comfortable` | App | `preferences.json` (`appearance.density`) — *optional Phase 3* |
| **Security & Vault** | Vault auto-lock timeout | Choice chips | `1m` \| `5m` \| `15m` \| `30m` \| `Manual` (warn on Manual) | `5m` (`300s`) | App | `preferences.json` (`security.auto_lock_secs`) |
| **Security & Vault** | Clear clipboard after | Choice chips | `10s` \| `30s` \| `60s` \| `2m` \| `Off` (note best-effort) | `30s` | App | `preferences.json` (`security.clipboard_clear_secs`) |
| **Security & Vault** | Remember vault unlock in OS keyring | Checkbox / toggle | `Off` \| `On` (disclose OS credential store trade-off) | `Off` | App / Keyring | `preferences.json` (`security.keyring_opt_in`) + OS keyring (`crates/vault/src/keyring_store.rs`) |
| **Security & Vault** | Vault file location | Read-only mono + `Copy path` | Platform app-data path | `<app_data>/vault.aegis` | Read-only | Derived by `default_vault_path()` (`src/app.rs:2261`) |
| **Security & Vault** | Vault KDF parameters | Read-only summary badge | e.g., `Argon2id · 64 MiB · 3 passes · 1 lane` | `KdfParams::default()` | Vault-file | Stored in `vault.aegis` header (`crates/vault/src/lib.rs:60`) |
| **SSH & Keys** | Default SSH directory | Input field (mono) + `Reset` | Valid local directory path | `~/.ssh` | App | `preferences.json` (`ssh.default_dir`) |
| **SSH & Keys** | Default key algorithm | Choice chips / cycle | `KeyAlgorithm::ALL` (`ML-DSA-44+Ed25519` recommended) | `MlDsa44Ed25519` | App | `preferences.json` (`ssh.default_algorithm`) |
| **SSH & Keys** | Default key file prefix | Input field (mono) | Valid key filename stem (`validate_key_name`) | `id_mldsa44_ed25519` | App | `preferences.json` (`ssh.default_key_name`) |
| **SSH & Keys** | SSH config path | Input field (mono) + `Reset` | Path to OpenSSH config | `~/.ssh/config` | App | `preferences.json` (`ssh.config_path`) |
| **SSH & Keys** | Backup config before rotating IdentityFile | Checkbox (default `On`) | `On` \| `Off` (warn if disabled) | `On` | App | `preferences.json` (`ssh.backup_on_rotate`) |
| **Updates & About** | Check for updates | Primary/Secondary button | Manual HTTPS call to GitHub Releases API | Manual only | Action | None (never runs on startup, `PRODUCT.md:53`) |
| **Updates & About** | Offline-first guarantee | Notice banner (read-only) | States network scope: TCP probes + manual update check | Always on | Read-only | None |
| **Updates & About** | Preferences file path | Read-only mono + `Copy path` | `<app_data>/preferences.json` | Derived | Read-only | None |
| **Updates & About** | Version, license & repository | Read-only metadata | `v0.1.0`, `MIT`, GitHub URL | Build-time | Read-only | `CARGO_PKG_VERSION`, `Cargo.toml` |

*Explicitly excluded from Settings (avoid clutter / false security):*
- Automatic background update checks (violates offline-first commitment in `PRODUCT.md:53`).
- Telemetry/analytics opt-in (app has zero telemetry).
- Password recovery settings (vault intentionally has no recovery mechanism, `PRODUCT.md:55`).
- Raw private key storage options (keys are never stored inside `preferences.json`).

---

## 5. Persistence strategy

### 5.1 File path per OS

Keep `preferences.json` alongside `vault.aegis` in AegisPQ's existing platform directory (`src/app.rs:2174,2261`) — no new crate required:
- **Windows:** `%APPDATA%\AegisPQ\preferences.json`
- **macOS:** `~/Library/Application Support/AegisPQ/preferences.json`
- **Linux (XDG):** `$XDG_DATA_HOME/aegispq/preferences.json` (fallback `~/.aegispq/preferences.json`)

*(Alternative: `XDG_CONFIG_HOME` on Linux is more canonical for config vs data; if changing paths, add a one-time fallback read from the old location.)*

### 5.2 Schema & backward compatibility

Replace the bare-integer `preferences.json` with a versioned, serde-typed struct (`src/settings.rs`):

```rust
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(default)]
pub struct Preferences {
    pub schema_version: u32, // currently 1
    pub appearance: AppearancePrefs,
    pub security: SecurityPrefs,
    pub ssh: SshPrefs,
}
```

Design rules:
1. **`#[serde(default)]` on every struct:** missing keys gracefully fall back to safe defaults (forward/backward compatible, matching Zed's approach).
2. **Legacy bare-integer migration:** if parsing as JSON object fails, attempt `contents.trim().parse::<u16>()` to preserve existing users' saved zoom percent (`src/app.rs:2178-2185`), then write back in v1 JSON format on next save.
3. **Validation on load:** clamp `zoom_percent` to `80..=160`, clamp `auto_lock_secs` / `clipboard_clear_secs` to allowed bounds, validate `default_key_name` using `aegispq_crypto_ssh::validate_key_name`. Surface corrupt-file warnings in the status bar without crashing.
4. **Never store secrets** (master password, passphrases, mnemonics, TOTP seeds) in `preferences.json`.

### 5.3 Atomic writes & permissions

Reuse the exact pattern already implemented in `src/app.rs:2188-2214`:
1. Ensure parent directory exists (`fs::create_dir_all`).
2. Write pretty-printed JSON (`serde_json::to_string_pretty`) to a unique sibling temp file (`.preferences-<pid>-<nanos>.tmp`) opened with `create_new(true)`.
3. Call `file.sync_all()`.
4. On Unix, set mode `0o600`.
5. `fs::rename(&tmp, &path)` (cleaning up `tmp` on error).

### 5.4 Live apply vs Save button

- **Choice chips, toggles, zoom, theme:** **live apply** immediately (update `AegisApp`, persist atomically, call `cx.notify()`, show concise status bar feedback) — matches Fluent and Apple HIG.
- **Text path inputs (`default_dir`, `config_path`, `default_key_name`):** apply on **`Enter`** or explicit inline **`Apply`** button (with validation and inline error message), **not** per keystroke — prevents invalid intermediate paths from thrashing disk or overwriting `~/.ssh` config targets mid-typing.

---

## 6. Implementation roadmap for AegisPQ

### Phase 1 — Schema, view skeleton & existing settings (low risk, high value)
1. Create `src/settings.rs` with `Preferences` (`schema_version: 1`), defaults, bounds validation, legacy bare-integer zoom migration, and atomic JSON load/save (reusing `src/app.rs:2188-2214` helpers).
2. Add `View::Settings`, `SettingsTab` enum, `PaletteAction::GoSettings`, `Ctrl/Cmd+,` keybinding in `src/app.rs`, and a Settings trigger in the sidebar footer (`src/views/chrome.rs`) + Application Menu.
3. Add `src/views/settings.rs` implementing the two-column layout and flat hairline-divided rows using existing `theme::panel`, `theme::choice_chip`, `ui::checkbox`, and `theme::input_field`.
4. Wire live settings already supported by the app:
   - UI zoom (`80–160%`)
   - Vault auto-lock timeout (replace hardcoded `AUTO_LOCK_SECS` reads in `src/app.rs:509` and `src/views/chrome.rs:423`)
   - Clipboard clear timeout (replace hardcoded `CLIPBOARD_CLEAR_SECS` reads in `src/app.rs:542`)
   - Default SSH directory, default key algorithm, default key name prefix, SSH config path, backup-on-rotate toggle
   - Updates & About section reusing `check_for_updates()` and build metadata
5. Add unit tests in `src/settings.rs`: round-trip JSON, missing-field defaults, legacy bare-integer migration, invalid-value clamping, atomic write failure cleanup.

### Phase 2 — Theme switching (Light / Dark / System)
1. Convert `src/theme.rs` color constants to a runtime `Palette` struct (keeping `DARK` identical to current `DESIGN.md` hex values) plus a WCAG-checked `LIGHT` slate palette.
2. Add a global/app theme accessor (or `AtomicBool` / `ThemeMode` mirror) so views read active tokens without rewriting every call signature.
3. Sync `gpui_kit::component::Theme::change(mode, Some(window), cx)` so `TitleBar` and dropdown menus match the selected theme.
4. Resolve `System` mode from GPUI's `window.appearance()` (`WindowAppearance`).
5. Update `DESIGN.md` with light-mode tokens and contrast verification.

### Phase 3 — Polish & optional enhancements
1. Monospace font size and layout density chips (`src/ui.rs` scale tokens).
2. "Reset section to defaults" inline action and "Open preferences folder" / "Copy path" helpers.
3. Evaluate `gpui_kit::component::setting::Settings` if AegisPQ ever migrates off its hand-rolled `InputTarget` key router onto `gpui-component` `InputState` and `Theme` tokens.
4. Optional: in-vault KDF parameter upgrade flow (re-encrypt `vault.aegis` with user-chosen Argon2id tier) — keep separate from global `preferences.json`.
