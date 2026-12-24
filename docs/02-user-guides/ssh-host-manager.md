# SSH Host Manager

The **SSH Hosts** view parses your OpenSSH config file (default `~/.ssh/config`), checks TCP reachability for individual hosts, and rotates `IdentityFile` directives safely while preserving comments, indentation, blank lines, and unrelated directives.

## View and Filter Hosts

1. Press `Ctrl/Cmd + 4` or click **SSH Hosts** in the sidebar.
2. Browse the parsed `Host` blocks from your active SSH config file.
   - To use a different config file, configure it in **Settings → General → SSH configuration**.
3. Type in the **Filter** field to match hosts by alias, `HostName`, or `User`.
4. Press `Ctrl/Cmd + R` (or click reload) if you edited `~/.ssh/config` outside AegisPQ.

> **Note:** Wildcard / global blocks (patterns containing `*`, `?`, or leading `!`) are displayed for visibility but are **never modified** by bulk `IdentityFile` rotation.

## Test TCP Reachability

1. Locate the host you want to check in the list.
2. Click its **Test** / reachability button.
3. AegisPQ attempts a direct TCP connection to `HostName` (or the host alias) on the configured `Port` (defaults to `22`) and reports reachability and measured latency.

> **Note:** This is a user-initiated TCP probe only—no SSH handshake is performed, no credentials are sent, and no probes run automatically. A reachable port does not guarantee the server is trusted or configured properly.

## Rotate `IdentityFile` Across Selected Hosts

1. Select one or more concrete (non-wildcard) hosts in the list.
2. Choose or enter the new private key path (e.g., `~/.ssh/id_mldsa44_ed25519`). Paths containing spaces or quotes are safely quoted when written.
3. Confirm the rotation. AegisPQ will:
   - Create a backup next to your config file named `<config-name>.aegispq-backup-<UTC timestamp>` (e.g., `config.aegispq-backup-20261225-140512`, or `-1`, `-2` on same-second collisions) with `0600` permissions on Unix.
   - Replace the first `IdentityFile` directive in each selected host block (removing duplicates in that block) or insert a new `IdentityFile` line matching the block's indentation.
   - Preserve all comments, unrelated directives, line endings, and unselected host blocks byte-for-byte.
   - Write the updated config atomically.

## Example Before & After

Before rotation:

```sshconfig
# Production bastion
Host prod-bastion
    HostName bastion.example.com
    User deploy
    Port 2222
    IdentityFile ~/.ssh/id_ed25519
    ForwardAgent no
```

After rotating `IdentityFile` to `~/.ssh/id_mldsa44_ed25519`:

```sshconfig
# Production bastion
Host prod-bastion
    HostName bastion.example.com
    User deploy
    Port 2222
    IdentityFile ~/.ssh/id_mldsa44_ed25519
    ForwardAgent no
```

## Roll Back a Change

If you need to restore a previous config:

1. Locate the backup file in the same directory as your config (e.g., `~/.ssh/config.aegispq-backup-20261225-140512`).
2. Copy it back over your config file:

   **Linux / macOS:**

   ```bash
   cp ~/.ssh/config.aegispq-backup-20261225-140512 ~/.ssh/config
   chmod 600 ~/.ssh/config
   ```

   **Windows (PowerShell):**

   ```powershell
   Copy-Item "$HOME\.ssh\config.aegispq-backup-20261225-140512" "$HOME\.ssh\config" -Force
   ```

3. Press `Ctrl/Cmd + R` in **SSH Hosts** to reload.
