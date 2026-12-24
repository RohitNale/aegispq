# Configuration Reference

This page documents the exact `preferences.json` schema, the `vault.aegis` format parameters, runtime constants, and OS-specific data/log paths.

## `preferences.json` Schema

Stored next to the default vault file (`%APPDATA%\AegisPQ\preferences.json` on Windows, `~/Library/Application Support/AegisPQ/preferences.json` on macOS, `$XDG_DATA_HOME/aegispq/preferences.json` or `~/.aegispq/preferences.json` on Linux).

| Key | Type | Default | Description |
| --- | --- | --- | --- |
| `zoom_percent` | integer (`u16`) | `100` | UI scale percentage (`80`–`160`, step `10`). |
| `appearance` | `"light" \| "dark" \| "system"` | `"dark"` | Active color theme mode. |
| `config_path` | string \| omitted | `null` (omitted) | Custom path to OpenSSH config file. Omitted when using `~/.ssh/config`. |
| `vault_path` | string \| omitted | `null` (omitted) | Custom path to encrypted vault file. Omitted when using the platform default. |

### Legacy Compatibility

- If `preferences.json` is missing or empty, defaults are used.
- If `preferences.json` contains a bare integer (e.g., `130`), AegisPQ interprets it as `zoom_percent` with default values for all other fields.
- Unknown or missing JSON fields fall back safely when `#[serde(default)]` applies; invalid JSON returns a readable error.

## Vault Format (`AEGPQV1`)

| Property | Value |
| --- | --- |
| Magic header | `AEGPQV1\0` (8 bytes) |
| Format version | `1` |
| KDF | Argon2id (`memory_kib = 65536` / 64 MiB, `iterations = 3`, `parallelism = 1`) |
| Salt length | `16` bytes (128-bit random) |
| AEAD cipher | XChaCha20-Poly1305 |
| Key length | `32` bytes (256-bit) |
| Nonce length | `24` bytes (192-bit random) |
| Associated data | Full header (magic, KDF params, salt, nonce) |
| OS keyring service | `com.aegispq.desktop` (account: `vault-master`) |

## Security & Timing Constants

| Constant | Value | Location |
| --- | --- | --- |
| Vault auto-lock timeout | `300` seconds (5 minutes) | `src/app.rs` (`AUTO_LOCK_SECS`) |
| Clipboard auto-clear timeout | `30` seconds | `src/app.rs` (`CLIPBOARD_CLEAR_SECS`) |
| Update check HTTP timeout | `12` seconds | `src/updates.rs` |
| Daily log retention | `7` files | `src/main.rs` |
| Password length bounds | `8`–`256` characters | `crates/vault/src/generator.rs` |
| Passphrase word bounds | `3`–`24` words (EFF Large Wordlist, 7,776 words) | `crates/vault/src/generator.rs` |

## Environment Variables Used for Path Resolution

AegisPQ does **not** expose custom `AEGISPQ_*` environment variables. It reads only standard OS directory variables:

- **Windows:** `APPDATA` (vault & preferences), `LOCALAPPDATA` (logs), `USERPROFILE` (fallback home)
- **macOS:** `HOME` (Application Support, Logs, fallback home)
- **Linux:** `XDG_DATA_HOME` (vault & preferences), `XDG_STATE_HOME` (logs), `HOME` (fallbacks)

## SSH Config Backup Naming

When rotating `IdentityFile` entries, backups are created in the same directory as the config file:

```text
<config-filename>.aegispq-backup-<YYYYMMDD-HHMMSS>
```

If a backup with the same UTC timestamp already exists, `-1`, `-2`, ... is appended.
