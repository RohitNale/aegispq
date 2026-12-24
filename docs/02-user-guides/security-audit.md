# Security Audit

The **Security Audit** view scans a local SSH directory (default `~/.ssh`) and scores how ready your SSH keys are for post-quantum cryptography. It parses OpenSSH private keys, public keys, and `authorized_keys` entirely on your device.

## How Keys Are Classified

Every discovered key is placed into one of three risk classes:

| Badge | Classification | Algorithms | Posture Weight |
| --- | --- | --- | --- |
| **Hybrid PQC Safe** | Post-Quantum Hybrid | `ML-DSA-44 + Ed25519` (`ssh-mldsa44-ed25519`), `ML-DSA-87 + P-384` (`ssh-mldsa87-p384`) | 100 |
| **Interim Stop-Gap** | Approved Interim | RSA ≥ 3072-bit, ECDSA P-384, ECDSA P-521 | 55 |
| **256-Bit Curve Warning** | At Risk | Ed25519, ECDSA P-256, RSA < 3072-bit, DSA, FIDO `sk-ssh-ed25519` / `sk-ecdsa` P-256 | 0 |

The **Posture Score** (0–100) is the average of the posture weights across all scanned keys. An empty directory scores `100` (with `0%` hybrid PQC coverage).

## Run an Audit Scan

1. Press `Ctrl/Cmd + 1` or click **Security Audit** in the sidebar.
2. Review the default scan directory (`~/.ssh`). To scan another folder, type a new path into the scan bar.
3. Click **Scan** (or press `Ctrl/Cmd + R` to rescan the current directory).
4. Review the dashboard metrics:
   - **Posture Score** — weighted 0–100 readiness score.
   - **Keys Scanned** — total unique keys found.
   - **Hybrid PQC Coverage** — percentage of keys using hybrid ML-DSA signatures.
   - **Migration Queue** — count of keys needing attention.
   - **Risk Distribution Bar** — visual breakdown across Hybrid PQC Safe, Interim Stop-Gap, and At Risk.
5. Click any key row to inspect its full SHA-256 fingerprint, algorithm label, file path, source (`Private key`, `Public key`, or `authorized_keys`), encryption status, and recommended action.

> **Note:** Private key contents are parsed locally and never uploaded. Encrypted private keys are detected and flagged without requiring you to enter their passphrase.

## Migrate a Legacy Key (1-Click Migration)

For any **At Risk** or **Interim Stop-Gap** key, AegisPQ can generate a hybrid post-quantum replacement and rebind matching hosts in `~/.ssh/config`:

1. Select the key you want to replace in the **Security Audit** inventory.
2. Click **Migrate** (or the migrate action on the key row).
3. AegisPQ generates a fresh **ML-DSA-44 + Ed25519** key pair in the same target directory using a collision-free name:
   - If the old key is `id_ed25519` (or `id_ed25519.pub`), the new key is named `id_ed25519_pqc`.
   - If `id_ed25519_pqc` already exists, AegisPQ appends `_2`, `_3`, etc. Existing files are **never** overwritten.
4. Copy the new public key from the migration modal using **Copy Public Key** and install it in `~/.ssh/authorized_keys` on the remote server(s) you use.
5. Review the list of **Affected Hosts** whose `IdentityFile` references the old key.
6. Click **Bind Hosts** (when affected hosts are found) to atomically update those `IdentityFile` lines in `~/.ssh/config`. A timestamped backup (`config.aegispq-backup-<UTC timestamp>`) is created automatically before writing.

> **Warning:** Installing the new public key on remote servers is always a **manual step**. Do not delete your old key until you have confirmed you can log in with the new hybrid key (which requires **OpenSSH 10.6+** on both client and server).
