# Configuration

AegisPQ works out of the box with sensible defaults and stores user preferences in a single local JSON file (`preferences.json`). You can update all settings directly in the **Settings** view—no manual JSON editing is required.

## Opening Settings

1. Click **Settings** at the bottom of the left sidebar, **or**
2. Press `Ctrl/Cmd + K` to open the command palette, type `Settings`, and press `Enter`.

Settings is organized into four sections:

- **General** — Local file locations (`SSH configuration`, `Encrypted vault`, read-only `Settings file`) and keyboard navigation hint.
- **Appearance** — Color theme (`Light`, `Dark`, `System`) and interface zoom (`80%`–`160%`).
- **Security & privacy** — Read-only summary of local-first guarantees and network boundaries.
- **About & updates** — Application version, license, and the manual **Check for updates** button.

## Default File Locations

AegisPQ stores its preferences and vault in your OS-standard application data directory:

| File | Windows | macOS | Linux |
| --- | --- | --- | --- |
| `preferences.json` | `%APPDATA%\AegisPQ\preferences.json` | `~/Library/Application Support/AegisPQ/preferences.json` | `$XDG_DATA_HOME/aegispq/preferences.json` (fallback `~/.aegispq/preferences.json`) |
| `vault.aegis` | `%APPDATA%\AegisPQ\vault.aegis` | `~/Library/Application Support/AegisPQ/vault.aegis` | `$XDG_DATA_HOME/aegispq/vault.aegis` (fallback `~/.aegispq/vault.aegis`) |
| SSH config | `~/.ssh/config` | `~/.ssh/config` | `~/.ssh/config` |
| Daily logs | `%LOCALAPPDATA%\AegisPQ\logs\` | `~/Library/Logs/AegisPQ/` | `$XDG_STATE_HOME/aegispq/logs/` (fallback `~/.local/state/aegispq/logs/`) |

## Changing Custom File Paths

In **Settings → General**, you can point AegisPQ at a non-default SSH config or vault file:

1. Type the path directly (tilde `~` expansion is supported) or click **Browse…**.
2. Click **Save** to apply the change.
   - For **Encrypted vault**, changing the path locks the currently open vault and points AegisPQ at the new location **without moving or deleting** the old vault file.
   - Missing parent directories are created only when needed and validated before saving.
3. Click **Reset** to restore the platform default path.

## Example `preferences.json`

```json
{
  "zoom_percent": 110,
  "appearance": "system",
  "config_path": "/home/alex/.ssh/work_config",
  "vault_path": "/home/alex/vaults/personal.aegis"
}
```

When you use default paths, `config_path` and `vault_path` are omitted from the file. For the complete schema and legacy migration behavior, see the [Configuration Reference](../04-reference/configuration-reference.md).

> **Note:** Preferences are written atomically with owner-only permissions (`0600` on Unix, owner-only protected DACL on Windows). Never store passwords or private keys in `preferences.json`.
