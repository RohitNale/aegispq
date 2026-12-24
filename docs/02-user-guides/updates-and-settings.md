# Updates and Settings

This guide covers customizing the interface, navigating **Settings**, manually checking for new releases, and finding diagnostic logs.

## Customize Appearance and Zoom

1. Open **Settings** from the bottom of the sidebar (or press `Ctrl/Cmd + K` → **Open Settings**).
2. Select **Appearance**.
3. Choose a **Color theme**:
   - **Light** — Fixed light slate palette.
   - **Dark** — Fixed dark slate palette.
   - **System** — Follows your operating system's appearance automatically.
4. Adjust **Zoom** between **80%** and **160%** in 10% steps using **−**, **+**, or **Reset** (or use `Ctrl/Cmd + =`, `Ctrl/Cmd + -`, and `Ctrl/Cmd + 0` from anywhere).

All appearance and zoom changes apply immediately and are saved to `preferences.json`.

## Collapse the Sidebar

Click the sidebar collapse toggle to switch between the full navigation sidebar and a compact icon rail. The **Settings** shortcut remains accessible at the bottom of the rail.

## Manually Check for Updates

AegisPQ **never** checks for updates automatically on startup or in the background.

1. Open **Settings → About & updates**, or open the **Application Menu** (`Alt + M` / `F10`) or **Command Palette** (`Ctrl/Cmd + K`) and choose **Check for updates**.
2. AegisPQ sends a single TLS-protected request to the official GitHub Releases API (`https://api.github.com/repos/RohitNale/aegispq/releases/latest`) with a 12-second timeout.
3. No SSH key, host config, or vault data is ever transmitted.
4. If a newer version is available, AegisPQ displays the release version and links to the official GitHub Release page.

> **Note:** AegisPQ validates that returned links point strictly to `https://github.com/RohitNale/aegispq/releases/`. It never downloads or installs updates automatically—download the archive manually and verify its SHA-256 checksum as described in [Installation](../01-getting-started/installation.md).

## Locate Application Logs

AegisPQ writes daily rolling log files (keeping up to **7** daily files) plus `aegispq-panic.log` in the event of a crash:

| OS | Log Directory |
| --- | --- |
| Windows | `%LOCALAPPDATA%\AegisPQ\logs\` |
| macOS | `~/Library/Logs/AegisPQ/` |
| Linux | `$XDG_STATE_HOME/aegispq/logs/` (fallback `~/.local/state/aegispq/logs/`) |

If the OS-standard log directory cannot be created, AegisPQ falls back to `<temp>/AegisPQ/logs/`.
