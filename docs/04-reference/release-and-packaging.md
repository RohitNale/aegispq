# Release and Packaging

Pushing a version tag matching `v*` triggers `.github/workflows/release.yml`, which builds release binaries for all four supported desktop targets and publishes a GitHub Release. Manual `workflow_dispatch` runs require an existing release tag.

## Build Matrix

| Target Triple | Runner OS | Archive Format | Packaged Contents |
| --- | --- | --- | --- |
| `x86_64-unknown-linux-gnu` | `ubuntu-22.04` | `.tar.gz` | `aegispq`, `assets/`, `README.md`, `LICENSE`, `usr/share/applications/aegispq.desktop`, 512×512 PNG icon |
| `aarch64-apple-darwin` | `macos-latest` | `.tar.gz` | `AegisPQ.app` (with `.icns` icon and `Info.plist`), `assets/`, `README.md`, `LICENSE` |
| `x86_64-apple-darwin` | `macos-15-intel` | `.tar.gz` | `AegisPQ.app` (with `.icns` icon and `Info.plist`), `assets/`, `README.md`, `LICENSE` |
| `x86_64-pc-windows-msvc` | `windows-latest` | `.zip` | `aegispq.exe`, `assets/`, `README.md`, `LICENSE` |

## Archive Naming & Checksums

- Assets are named `aegispq-<version>-<target>.<ext>` (without the tag's leading `v`).
- The publish job generates `SHA256SUMS.txt` over all `*.tar.gz` and `*.zip` artifacts and uploads it alongside the archives.

> **Note:** A known mismatch exists between `src/updates.rs` (which searches for an asset named `SHA256SUMS`) and `.github/workflows/release.yml` (which publishes `SHA256SUMS.txt`). See the release page directly for the checksum file link.

## Release Cargo Profile

Release builds in `Cargo.toml` use:

```toml
[profile.release]
lto = "thin"
codegen-units = 1
strip = true
panic = "abort"
```

## Rustyard Registry Manifest

`rustyard/aegispq.toml` contains the registry manifest for [Rustyard](https://rustyard.store). Once the repository is public and a `v*` release is published, copy it to `registry/apps/aegispq.toml` in a pull request to `rustyardorg/rustyard`. It uses only documented manifest fields (`name`, `id`, `description`, `repository`, `category`, `gui`, `binaries`, `keywords`) under the `system` category.
