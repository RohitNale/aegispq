# Release and Packaging

Pushing a version tag matching `v*` triggers `.github/workflows/release.yml`, which builds release binaries for five desktop targets and publishes a GitHub Release. Manual `workflow_dispatch` runs require an existing release tag.

A successful `Release` workflow also triggers `.github/workflows/package-manifests.yml`, which generates and validates package-manager manifests from the published release's assets and `SHA256SUMS.txt`, uploads artifacts and a distribution report, and optionally runs publish adapters when dispatched with `publish: true`. Pull requests validate the checked-in manifests via `.github/workflows/package-validation.yml`. See [Package Distribution](./package-distribution.md) for the manager matrix, status model, secrets, validation commands, limitations, and external submission steps.

## Build Matrix

| Target Triple | Runner OS | Packaged Output |
| --- | --- | --- |
| `x86_64-unknown-linux-gnu` | `ubuntu-22.04` | `aegispq-<version>-x86_64-unknown-linux-gnu.tar.gz` (`aegispq`, `assets/`, `README.md`, `LICENSE`, `usr/share/applications/aegispq.desktop`, 512×512 PNG icon) |
| `aarch64-apple-darwin` | `macos-latest` | `aegispq-<version>-aarch64-apple-darwin.tar.gz` (`AegisPQ.app` with `.icns` icon and `Info.plist`, `assets/`, `README.md`, `LICENSE`) |
| `x86_64-apple-darwin` | `macos-15-intel` | `aegispq-<version>-x86_64-apple-darwin.tar.gz` (`AegisPQ.app`, same contents) |
| `x86_64-pc-windows-msvc` | `windows-latest` | `aegispq-<version>-x86_64.exe` (portable), `aegispq-<version>-x86_64-setup.exe` (Inno Setup installer) |
| `aarch64-pc-windows-msvc` | `windows-latest` | `aegispq-<version>-arm64.exe` (portable), `aegispq-<version>-arm64-setup.exe` (Inno Setup installer) |

No Linux ARM64 archive is built. Rustyard tolerates a missing target (`no release asset`).

## Archive Naming & Checksums

- Assets are named `aegispq-<version>-<arch-or-target>.<ext>` (without the tag's leading `v`). Windows names must include an architecture token (`x86_64`, `arm64`) so Rustyard does not reject them as ambiguous.
- The publish job generates `SHA256SUMS.txt` over all `*.exe` and `*.tar.gz` artifacts and uploads it alongside them. `src/updates.rs` accepts either `SHA256SUMS.txt` or `SHA256SUMS`; Rustyard recognizes `SHA256SUMS.txt`.

## Build Provenance

The `publish` job requests `id-token: write` and `attestations: write` and runs `actions/attest-build-provenance@v4` over `dist/*.tar.gz` and `dist/*.exe`, generating SLSA build provenance attestations. Rustyard displays a **Verified build** badge for attested assets.

## Release Cargo Profile

Release builds in `Cargo.toml` use:

```toml
[profile.release]
lto = "thin"
codegen-units = 1
strip = true
panic = "abort"
```

## Rustyard Registry Listing

[`rustyard/aegispq.toml`](../../rustyard/aegispq.toml) is the registry manifest for [Rustyard](https://rustyard.store), generated from published release metadata by `scripts/packaging/generate.py`. Publish a non-draft, non-prerelease, latest GitHub Release first (tag `v*` on `main` with the workflow assets), then either run the `Package manifests` workflow with `publish=true` and `RUSTYARD_TOKEN` configured to open a PR, or copy the manifest to `registry/apps/aegispq.toml` in a PR to `rustyardorg/rustyard` titled `feat(registry): add aegispq` and complete the PR template checkboxes.

Once merged, users install with:

```bash
rustyard search aegispq
rustyard install aegispq
```

Rustyard installs the portable Windows `.exe` (not the `-setup.exe`), extracts the Linux `.tar.gz` and links `aegispq` on `PATH`, and copies `AegisPQ.app` to `~/Applications` on macOS. On Linux ARM64 no asset is offered.

See [Rustyard Listing Research](./rustyard-listing-research.md) for the full schema, asset-resolution rules, and submission checklist.
