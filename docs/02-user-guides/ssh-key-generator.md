# SSH Key Generator

The **SSH Keys** view generates both random (OS CSPRNG) and deterministic (BIP-39 24-word recovery phrase) OpenSSH key pairs locally.

## Supported Algorithms

| Algorithm | SSH Wire Name | Posture Classification | Notes |
| --- | --- | --- | --- |
| **ML-DSA-44 + Ed25519** | `ssh-mldsa44-ed25519` | Hybrid PQC Safe | Recommended default; requires OpenSSH 10.6+ |
| **ML-DSA-87 + P-384** | `ssh-mldsa87-p384` | Hybrid PQC Safe | Higher security margin hybrid; requires OpenSSH 10.6+ |
| **RSA-4096** | `ssh-rsa` | Interim Stop-Gap | Broad server compatibility |
| **ECDSA P-384** | `ecdsa-sha2-nistp384` | Interim Stop-Gap | Interim classical curve |
| **RSA-3072** | `ssh-rsa` | Interim Stop-Gap | Minimum RSA size for Interim status |
| **Ed25519** | `ssh-ed25519` | At Risk | Classical 256-bit curve (flagged by the auditor) |

> **Warning:** Hybrid `ssh-mldsa44-ed25519` and `ssh-mldsa87-p384` keys require **OpenSSH 10.6+** on both your client and the target server. Older experimental OpenSSH keys using the `@openssh.com` suffix are incompatible and should be regenerated.

## Generate a Random Key Pair

1. Press `Ctrl/Cmd + 2` or click **SSH Keys** in the sidebar.
2. Select an **Algorithm** (defaults to **ML-DSA-44 + Ed25519**).
3. Enter a **Key name** (file stem, e.g., `id_mldsa44_ed25519`).
4. Enter an optional **Comment** (e.g., `alex@workstation`).
5. *(Recommended)* Enter a **Passphrase** to encrypt the OpenSSH private key at rest (uses AES-256-CTR with bcrypt KDF).
6. Click **Generate Key**.
7. Inspect the generated **SHA-256 fingerprint** and public key preview.
8. Click **Copy Public Key** to share it, or **Save Key Pair** to write the private and `.pub` files into `~/.ssh` (or your chosen directory).

> **Note:** Saving a key pair uses atomic file writes with owner-only permissions (`0600` on Unix, owner-only protected DACL on Windows) for the private key and refuses to overwrite any existing file.

## Generate a Deterministic Key with BIP-39

Deterministic mode lets you regenerate the exact same SSH key pair on any machine from a 24-word English BIP-39 recovery phrase, the same algorithm, and derivation index `0`.

### How Derivation Works

```text
seed = PBKDF2-HMAC-SHA512(mnemonic, passphrase, 2048 rounds)
derived = SHA-256("AegisPQ/ssh-key-derivation/v1" || seed || algorithm || index)
```

`derived` seeds a `ChaCha20Rng` that deterministically drives `ssh-key` key generation.

### Steps

1. In **SSH Keys**, enable **Deterministic (BIP-39 24-word phrase)**.
2. Choose either:
   - **Generate 24-word phrase** to create a new cryptographically random mnemonic, **or**
   - Paste an existing valid English 24-word BIP-39 phrase into the input field.
3. Write down your recovery phrase offline in a secure location.
4. Complete the confirmation prompt by typing the **two requested words** at their numbered positions.
5. Select the **Algorithm**, **Key name**, and optional OpenSSH **Passphrase** (encrypts the saved file on disk; does not change the derived keypair).
6. Click **Generate Key** and then **Save Key Pair**.

> **Warning:** Anyone who learns your 24-word recovery phrase can re-derive your private key. AegisPQ wipes the mnemonic from memory when the view/app is cleared or dropped, and never saves the phrase to disk.
