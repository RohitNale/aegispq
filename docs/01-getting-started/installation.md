# Installation

You can install AegisPQ either by downloading a prebuilt archive from GitHub Releases or by building it from source with Cargo.

## Option 1: Download a Prebuilt Release

Prebuilt archives are published for each tagged release (`v*`) on the [GitHub Releases](https://github.com/RohitNale/aegispq/releases) page.

| Platform | Target | Archive |
| --- | --- | --- |
| Windows (x64) | `x86_64-pc-windows-msvc` | `aegispq-<version>-x86_64-pc-windows-msvc.zip` |
| macOS (Apple Silicon) | `aarch64-apple-darwin` | `aegispq-<version>-aarch64-apple-darwin.tar.gz` |
| macOS (Intel) | `x86_64-apple-darwin` | `aegispq-<version>-x86_64-apple-darwin.tar.gz` |
| Linux (x64) | `x86_64-unknown-linux-gnu` | `aegispq-<version>-x86_64-unknown-linux-gnu.tar.gz` |

1. Open the latest release on [GitHub Releases](https://github.com/RohitNale/aegispq/releases).
2. Download the archive for your platform and `SHA256SUMS.txt`.
3. Verify the checksum before extracting:

   **Linux / macOS:**

   ```bash
   sha256sum -c SHA256SUMS.txt --ignore-missing
   ```

   *(On macOS without GNU coreutils, use `shasum -a 256 -c SHA256SUMS.txt`.)*

   **Windows (PowerShell):**

   ```powershell
   Get-FileHash .\aegispq-<version>-x86_64-pc-windows-msvc.zip -Algorithm SHA256
   ```

   Compare the output hash against the matching line in `SHA256SUMS.txt`.

4. Extract the archive and run the application:
   - **Windows:** Extract the `.zip` and run `aegispq.exe`.
   - **macOS:** Extract the `.tar.gz` and move `AegisPQ.app` into `/Applications`.
   - **Linux:** Extract the `.tar.gz` and run `./aegispq` (the archive also includes a `.desktop` entry and 512×512 icon under `usr/share/`).

> **Warning:** AegisPQ's built-in **Check for updates** command does not automatically download, install, or cryptographically verify release archives. Always download from the official repository and verify `SHA256SUMS.txt`.

## Option 2: Build from Source

AegisPQ is a native GPUI desktop app (no Electron, no WebView, no OpenSSL) and requires a Rust toolchain supporting **edition 2024** (Rust 1.85+; developed with Rust 1.100.1).

### Platform Prerequisites

- **Windows:** Install the Microsoft C++ Build Tools (MSVC) and the `x86_64-pc-windows-msvc` Rust target.
- **macOS:** Install Xcode Command Line Tools:

  ```bash
  xcode-select --install
  ```

- **Linux (Debian/Ubuntu):** Install the X11, Wayland, font, and Vulkan development libraries:

  ```bash
  sudo apt-get install -y \
    build-essential pkg-config clang libclang-dev libdbus-1-dev \
    libxkbcommon-dev libxkbcommon-x11-dev libwayland-dev wayland-protocols \
    libxcb1-dev libxcb-randr0-dev libxcb-xfixes0-dev libxcb-shape0-dev \
    libxcb-keysyms1-dev libxcb-icccm4-dev libxcb-xkb-dev libx11-xcb-dev \
    libfontconfig1-dev libasound2-dev libvulkan-dev
  ```

### Clone, Build, and Run

1. Clone the repository:

   ```bash
   git clone https://github.com/RohitNale/aegispq.git
   cd aegispq
   ```

2. Build and launch the release binary:

   ```bash
   cargo run --release
   ```

> **Note:** On Windows, debug builds (`cargo run`) keep a console window attached for logs, while release builds (`cargo run --release`) launch as a native GUI without a console.

### Verify Your Build (Optional)

Run the workspace tests and linter to verify your local environment:

```bash
cargo test --workspace
cargo clippy --workspace --all-targets -- -D warnings
cargo fmt --check
```

## Runtime Requirement for Hybrid Keys

AegisPQ can generate and audit hybrid post-quantum SSH keys on any supported OS, but **using** hybrid `ssh-mldsa44-ed25519` or `ssh-mldsa87-p384` keys to connect to remote servers requires **OpenSSH 10.6+** on both client and server. See the [FAQ](../05-troubleshooting/faq.md#why-does-my-ssh-server-reject-my-new-hybrid-key) for details.
