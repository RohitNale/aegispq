# Quickstart

This guide walks you through your first five minutes with AegisPQ: auditing your existing SSH keys, generating a hybrid post-quantum key, checking your SSH hosts, and creating your encrypted vault.

## Prerequisites

- AegisPQ installed or built from source (see [Installation](installation.md)).
- An existing `~/.ssh` directory (optional; AegisPQ handles empty or missing directories gracefully).

## 1. Run Your First Security Audit

1. Launch AegisPQ. It opens directly to **Security Audit** and automatically scans `~/.ssh`.
2. Review the summary cards at the top:
   - **Posture Score** (0–100)
   - **Keys Scanned**
   - **Hybrid PQC Coverage**
   - **Migration Queue**
3. Select any key row in the inventory to inspect its algorithm, fingerprint, source (`Private key`, `Public key`, or `authorized_keys`), and recommended action.

> **Note:** Want to scan a different directory? Edit the directory path in the scan bar and click **Scan** (or press `Ctrl/Cmd + R` to rescan).

## 2. Generate a Hybrid Post-Quantum SSH Key

1. Press `Ctrl/Cmd + 2` (or click **SSH Keys** in the sidebar).
2. Keep the recommended algorithm **ML-DSA-44 + Ed25519 (Hybrid PQC)**.
3. Enter a **Key name** (for example, `id_mldsa44_ed25519`) and an optional **Comment** (for example, `you@laptop`) and **Passphrase**.
4. Click **Generate Key**.
5. Click **Copy Public Key** to copy it to your clipboard, or click **Save Key Pair** to write both private and public key files to `~/.ssh`. Existing files are never overwritten.

For deterministic recovery using a 24-word BIP-39 phrase, see the [SSH Key Generator guide](../02-user-guides/ssh-key-generator.md).

## 3. Check Your SSH Hosts

1. Press `Ctrl/Cmd + 4` (or click **SSH Hosts** in the sidebar).
2. Browse the parsed hosts from `~/.ssh/config` (wildcard blocks like `Host *` are shown but never modified by bulk actions).
3. Use the filter input to narrow by alias, hostname, or user.
4. Click a host's reachability test button to run a user-initiated TCP connection probe and view measured latency.

## 4. Create Your Encrypted Secret Vault

1. Press `Ctrl/Cmd + 3` (or click **Secret Vault** in the sidebar).
2. Choose a strong master password and confirm it to create `vault.aegis`.
3. Add your first secret (SSH passphrase, login, API token, or recovery code).
4. Press `Ctrl/Cmd + L` whenever you want to lock the vault immediately.

> **Warning:** The vault has **no password recovery mechanism**. If you lose your master password, your encrypted entries cannot be recovered.

## Next Steps

- Press `Ctrl/Cmd + K` from anywhere to open the **Command Palette** and jump to any screen or action.
- Explore the full [User Guides](../02-user-guides/security-audit.md) or customize paths and themes in [Configuration](configuration.md).
