# Secret Vault

The **Secret Vault** stores SSH passphrases, logins, API tokens, recovery codes, and TOTP secrets in a single encrypted local file (`vault.aegis`).

## Encryption & File Security

- **Key derivation:** Argon2id (`64 MiB` memory, `3` passes, `1` lane) with a random 128-bit salt.
- **Authenticated encryption:** XChaCha20-Poly1305 (256-bit key, 192-bit random nonce) with the full header (magic `AEGPQV1\0`, KDF params, salt, nonce) bound as AEAD associated data.
- **Atomic writes:** Saved with owner-only permissions (`0600` on Unix, owner-only protected DACL on Windows).
- **Default location:** See [Configuration](../01-getting-started/configuration.md#default-file-locations).

> **Warning:** There is **no master password recovery**. If you forget your master password (and did not opt in to OS keyring storage), the vault contents cannot be recovered.

## Create or Unlock Your Vault

1. Press `Ctrl/Cmd + 3` or click **Secret Vault** in the sidebar.
2. If no vault exists yet:
   - Enter a strong master password and confirm it.
   - Click **Create Vault**.
3. If a vault already exists:
   - Enter your master password and click **Unlock**.
   - *(Optional)* Enable **Remember in OS keyring** to store the master password in Windows Credential Manager, macOS Keychain, or Linux Secret Service. This option is **off by default**.

## Manage Vault Entries

Entries are organized into four categories:

- **SSH Passphrases** (`SSH`)
- **Logins & Passwords** (`LOGIN`)
- **API Tokens & Env Secrets** (`TOKEN`)
- **Recovery Codes** (`RECOVERY`)

### Add or Edit an Entry

1. Select a category (or click **Add Entry**).
2. Fill in **Title**, **Username**, **Secret**, and optional **URL**, **Notes**, and **TOTP Secret** (Base32).
3. Save the entry. The vault is re-encrypted with a fresh nonce and written atomically to disk.

### Live TOTP Codes (RFC 6238)

When an entry includes a Base32 TOTP secret (spaces, hyphens, lowercase, and `=` padding are automatically normalized), AegisPQ displays a live **6-digit SHA-1 TOTP code** with a **30-second countdown** timer.

Example Base32 secret formats accepted:

- `JBSWY3DPEHPK3PXP`
- `jbsw y3dp ehpk 3pxp`
- `JBSWY3DPEHPK3PXP====`

## Built-in Password & Passphrase Generator

Inside the vault, you can generate strong credentials using the OS CSPRNG:

- **Password mode:** Length `8–256` characters, always including lowercase, uppercase, and digits, plus optional symbols (`!@#$%^&*()-_=+[]{};:,.?/`).
- **Passphrase mode:** `3–24` words drawn randomly from the full **7,776-word EFF Large Wordlist** (~12.92 bits of entropy per word), joined with a customizable separator (default `-`).

AegisPQ displays live **entropy bits**, a strength bucket (`WEAK`, `FAIR`, `STRONG`, `EXCELLENT`), and an **offline crack-time estimate** assuming 10¹² guesses per second.

## Auto-Lock and Clipboard Auto-Clear

- **Auto-lock:** The vault locks automatically after **5 minutes (300 seconds)** of inactivity, wiping decrypted entries and the derived key from memory.
- **Manual lock:** Press `Ctrl/Cmd + L` or click **Lock now** at any time.
- **Clipboard auto-clear:** Secrets copied from the vault are tracked by hash for **30 seconds**. When the timer expires, AegisPQ clears the clipboard **only if its contents still match** what AegisPQ copied.

> **Note:** Clipboard clearing is best-effort. Third-party clipboard history managers or apps that read the clipboard immediately may still retain a copy.
