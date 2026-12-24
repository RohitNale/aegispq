# FAQ and Common Issues

## Why does my SSH server reject my new hybrid key?

Hybrid `ssh-mldsa44-ed25519` and `ssh-mldsa87-p384` keys require **OpenSSH 10.6+** on **both** the client and the remote server. Older OpenSSH servers do not recognize the `ssh-mldsa*` key types.

- Check your local version with `ssh -V`.
- On older servers, use an **Interim Stop-Gap** algorithm (`RSA-4096` or `ECDSA P-384`) until the server upgrades to OpenSSH 10.6+.
- If you previously generated an experimental pre-10.6 key with an `@openssh.com` suffix, regenerate it—those keys are not compatible with the final algorithm.

## I forgot my vault master password. Can I recover it?

No. AegisPQ intentionally has **no password recovery mechanism** and no cloud backup. If you previously enabled **Remember in OS keyring**, you may still be able to unlock the vault on the same OS user account; otherwise, you must delete or move `vault.aegis` to start a new vault.

## Why did AegisPQ not overwrite my existing SSH key?

By design, AegisPQ refuses to overwrite existing private or public key files when generating or migrating keys. During 1-click migration, if `<name>_pqc` already exists, AegisPQ automatically picks `<name>_pqc_2`, `<name>_pqc_3`, and so on.

## Does AegisPQ send my SSH keys or vault data over the internet?

No. AegisPQ is offline-first with no accounts, no sync, and no telemetry. Network access occurs **only** when you explicitly:

1. Click a host's TCP reachability test in **SSH Hosts**, or
2. Trigger **Check for updates** (which makes a single read-only HTTPS request to GitHub Releases).

## Why is a copied secret still in my clipboard history?

AegisPQ clears the system clipboard **30 seconds** after you copy a secret from the vault, provided the clipboard still holds the same secret hash. However, third-party clipboard history managers (or the OS clipboard history feature) may retain a snapshot taken before the clear ran.

## Why does Linux fail to build with missing library errors?

GPUI renders natively through X11/Wayland and Vulkan. On Debian/Ubuntu, install the development packages listed in [Installation](../01-getting-started/installation.md#platform-prerequisites).

## Where are crash reports and logs saved?

AegisPQ keeps up to 7 daily rolling log files and writes `aegispq-panic.log` on crash in:

- **Windows:** `%LOCALAPPDATA%\AegisPQ\logs\`
- **macOS:** `~/Library/Logs/AegisPQ/`
- **Linux:** `$XDG_STATE_HOME/aegispq/logs/` (fallback `~/.local/state/aegispq/logs/`)

If you report a bug, review logs before sharing to ensure they do not contain local paths you want to keep private.

## How do I open Settings if there is no shortcut listed?

Click **Settings** at the bottom of the left sidebar, or press `Ctrl/Cmd + K` to open the command palette, type `Settings`, and press `Enter`.
