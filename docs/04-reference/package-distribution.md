# Package Distribution

AegisPQ keeps [GitHub Releases](https://github.com/RohitNale/aegispq/releases) as the canonical distribution channel. Package-manager manifests are generated deterministically from the published release's `SHA256SUMS.txt` and release assets, validated, and optionally submitted or pushed by automation. No paid infrastructure is used, and the generators use only the Python standard library.

> **Current status for v0.1.0:** manifests are **generated and locally validated**, not published. No package-manager submission or publish step has been completed yet. Until a package manager lists AegisPQ, install from GitHub Releases as described in [Installation](../01-getting-started/installation.md).

## Status model

`dist/distribution-report.json` and `dist/distribution-report.md` record one entry per package manager, platform, and architecture. Statuses are deliberately distinct:

| Status | Meaning |
| --- | --- |
| `planned` | Destination is configured but no manifest exists yet. |
| `generated` | Manifest was rendered from canonical release metadata. |
| `validated` | Manifest passed deterministic-render and structural validation. |
| `submitted` | A pull request or moderated package push was created; acceptance is not implied. |
| `merged` | A submitted pull request was merged upstream. |
| `accepted` | An upstream package/repository is confirmed to exist. |
| `published` | Manifest was pushed to a directly installable repository (Scoop bucket, Homebrew tap, AUR) or an existing package was confirmed. |
| `skipped` | Adapter did not run, usually because a credential is missing or the destination is manual/disabled. |
| `failed` | Generation, validation, or an adapter failed. |

Generating manifests never marks a package as published. The report overlays publish statuses only from explicit status files written by a publish adapter. Flathub and nixpkgs require upstream review and are never reported as published by this automation. crates.io is disabled.

## Canonical input and generated files

- `packaging/config.json` is the single source of truth for application metadata, supported targets, the unsupported Linux ARM64 platform, destinations, and publish secrets.
- `scripts/packaging/` contains the stdlib-only automation:
  - `release.py` — GitHub Release API validation, tag commit resolution, source archive checksum, canonical metadata.
  - `checksums.py` — strict `SHA256SUMS.txt` parsing, download verification, duplicate/missing/ambiguous rejection.
  - `platforms.py` — target-to-asset mapping and config loading.
  - `renderers.py` — deterministic renderers for all nine managers.
  - `validate.py` — structural validators and optional external validators.
  - `report.py` — JSON/Markdown distribution report.
  - `generate.py` — CLI orchestration (fixture/API input, determinism check, validation, report).
  - `publish.py` — idempotent optional publish adapters; missing credentials return `skipped` with exit code 0.
- `scripts/packaging/tests/` contains unit tests and the v0.1.0 release fixtures.
- `rustyard/aegispq.toml` is generated alongside the 20 files under `packaging/`.

Release metadata rejects draft or prerelease releases, non-`vMAJOR.MINOR.PATCH` tags, version mismatches with `Cargo.toml`, missing or unexpected assets, duplicate assets, duplicate or malformed checksum lines, mismatched GitHub digest values, and any Linux ARM64 asset. Only the seven v0.1.0 binary assets plus `SHA256SUMS.txt` are accepted.

## Package manager matrix

| Manager | Platform / arch | Source asset | Destination | Automation | v0.1.0 status |
| --- | --- | --- | --- | --- | --- |
| WinGet | Windows x64, ARM64 | `-setup.exe` (Inno) | `microsoft/winget-pkgs` PR | Automated with `WINGET_TOKEN` | Generated + validated |
| Scoop | Windows x64, ARM64 | portable `.exe` | `RohitNale/scoop-bucket` direct push | Automated with `SCOOP_BUCKET_TOKEN` | Generated + validated |
| Chocolatey | Windows x64, ARM64 | `-setup.exe` (Inno) | `chocolatey.org` moderated push | Automated with `CHOCOLATEY_API_KEY` | Generated + validated |
| Homebrew Cask | macOS arm64, x86_64 | `.tar.gz` `AegisPQ.app` | `RohitNale/homebrew-tap` direct push | Automated with `HOMEBREW_TAP_TOKEN` | Generated + validated |
| Flathub | Linux x86_64 | source tag tarball + offline Cargo sources | `flathub/io.github.RohitNale.AegisPQ` | Initial submission and review are manual | Generated + validated, not submitted |
| AUR | Linux x86_64 | official Linux `.tar.gz` | `aegispq-bin.git` via SSH | Automated with `AUR_SSH_PRIVATE_KEY` | Generated + validated |
| Nixpkgs | Linux x86_64 | source tag tarball | `NixOS/nixpkgs` PR | Upstream review is manual | Generated + validated, not submitted |
| Rustyard | Windows x64/ARM64, macOS arm64/x86_64, Linux x86_64 | portable `.exe`, `.app` tar, Linux tar | `rustyardorg/rustyard` PR | Automated with `RUSTYARD_TOKEN` | Generated + validated |
| crates.io | Source | Cargo package | `crates.io` | Permanently disabled | Planned / disabled |

Linux ARM64 is not advertised anywhere because no Linux ARM64 release asset is produced. The configuration, renderers, and validators enforce this.

## Manager details

### WinGet

Generated files under `packaging/winget/`:

- `RohitNale.AegisPQ.yaml` (version, `ManifestVersion: 1.10.0`)
- `RohitNale.AegisPQ.locale.en-US.yaml`
- `RohitNale.AegisPQ.installer.yaml`

The installer manifest lists x64 and ARM64 Inno Setup installers with `Scope: user`, `InstallerType: inno`, `UpgradeBehavior: install`, verified installer SHA-256 values, the Inno AppId/ProductCode, and silent switches `/VERYSILENT /SUPPRESSMSGBOXES /NORESTART /SP-`. The publish adapter opens a PR against `microsoft/winget-pkgs` from a fork using `gh`.

### Scoop

`packaging/scoop/aegispq.json` installs the portable x64 and ARM64 executables, exposing the `aegispq` command and Start Menu shortcut. `checkver` targets the GitHub repository releases and `autoupdate` tracks the versioned executable names, `bin`, `shortcuts`, URLs, and `SHA256SUMS.txt` regexes. The adapter pushes `bucket/aegispq.json` to the dedicated `RohitNale/scoop-bucket` repository.

### Chocolatey

`packaging/chocolatey/` contains `aegispq.nuspec`, `tools/chocolateyInstall.ps1`, and `tools/chocolateyUninstall.ps1`.

- The install script selects x64 or ARM64 based on the process architecture, verifies SHA-256, and runs the Inno installer silently.
- The uninstall script looks up AegisPQ under machine (including WOW6432Node) and user uninstall hives, handles quoted `UninstallString` values or `InstallLocation/unins000.exe`, and delegates to `Uninstall-ChocolateyPackage` without deleting user data.
- The adapter runs `choco pack` and `choco push`; pushed packages are reported as `submitted` because Chocolatey moderation is asynchronous.

### Homebrew Cask

`packaging/homebrew/aegispq.rb` uses the canonical multi-arch cask structure with `arch arm: "aarch64", intel: "x86_64"`, paired arm/intel SHA-256 values, the shared GitHub Release URL template, `app "AegisPQ.app"`, and `livecheck` `:github_latest`. The tap repository is `RohitNale/homebrew-tap` at `Casks/aegispq.rb`.

AegisPQ is currently unsigned and not notarized with an Apple Developer ID. Gatekeeper may block first launch. The cask caveats document using Finder's right-click **Open** or **System Settings > Privacy & Security > Open Anyway** and verifying `SHA256SUMS.txt`. Do not disable Gatekeeper globally, and do not add `xattr` quarantine-removal or `spctl --master-disable` instructions to the cask.

### Flathub

`packaging/flathub/` contains:

- `io.github.RohitNale.AegisPQ.yml` — pinned `org.freedesktop.Platform`/`org.freedesktop.Sdk` runtime `26.08`, the `rust-stable` SDK extension, offline Cargo build (`CARGO_HOME=/run/build/aegispq/cargo`, `CARGO_NET_OFFLINE=true`), and git source pinned to the release tag and commit SHA.
- `cargo-sources.json` — complete offline vendored crate sources derived from the committed `Cargo.lock`, with archive URLs, SHA-256 checksums, inline `.cargo-checksum.json` files, and a vendored-sources Cargo config.
- `io.github.RohitNale.AegisPQ.desktop`, `io.github.RohitNale.AegisPQ.metainfo.xml`, and the 512x512 icon.
- `flathub.json` — `only-arches: ["x86_64"]`.

Permissions are minimal for a desktop SSH tool: Wayland and fallback X11 sockets, IPC, DRI device access, secrets portal access (`org.freedesktop.secrets`), `--filesystem=~/.ssh` for the app's core SSH workflows, and network access for the user-initiated update check and TCP host probes. Flathub's initial submission is a manual PR and review; routine builds remain in the Flathub app repository.

### AUR

`packaging/aur/PKGBUILD` and `.SRCINFO` define `aegispq-bin` for `x86_64`, downloading the official Linux release tarball and verifying its SHA-256. Runtime dependencies match the verified ELF dependencies: `alsa-lib`, `dbus`, `fontconfig`, `libx11`, `libxcb`, `libxkbcommon`, `libxkbcommon-x11`, `vulkan-icd-loader`, and `wayland`. Files install under `/usr`, never `/usr/local`. The adapter pushes with git over SSH using `AUR_SSH_PRIVATE_KEY` and optional `AUR_KNOWN_HOSTS`.

### Nix

`packaging/nix/default.nix` is a `rustPlatform.buildRustPackage` derivation with the source archive fetched by `fetchurl` and its computed SRI hash, `cargoLock.lockFile = ./Cargo.lock` (using the committed workspace lockfile), and `platforms = [ "x86_64-linux" ]`. No `cargoHash` is guessed. The directory also carries the desktop entry, AppStream metadata, and `Cargo.lock` needed for a nixpkgs PR at `pkgs/by-name/ae/aegispq/`.

### Rustyard

`rustyard/aegispq.toml` preserves the existing Rustyard registry schema. It advertises portable Windows executables (not `-setup.exe`), macOS archives, and the Linux x86_64 archive, with no Linux ARM64 target. The Rustyard publish adapter opens a PR against `rustyardorg/rustyard`.

### crates.io feasibility

Workspace/package metadata (`homepage`, `repository`, `keywords`, `categories`, descriptions, and version requirements on path dependencies) was added. crates.io publication remains **disabled** because:

1. `aegispq` depends on four unpublished workspace crates (`aegispq-fs`, `aegispq-crypto-ssh`, `aegispq-vault`, `aegispq-ssh-config`); `cargo publish --dry-run -p aegispq --allow-dirty` fails with `no matching package named aegispq-crypto-ssh found`.
2. Publishing would require releasing all five crates in dependency order.
3. The desktop binary depends on GUI/system libraries (GPUI/GPUI-Kit and native Linux/macOS/Windows dependencies), so `cargo install aegispq` is not a practical installation path compared with release binaries.

`CRATES_IO_TOKEN` is not consumed, and the adapter stays disabled even if `ENABLE_CRATES_IO_PUBLISH=true` is set.

## GitHub Actions workflows

### `.github/workflows/package-manifests.yml`

Triggered when the `Release` workflow completes successfully (`workflow_run`) or manually via `workflow_dispatch` with optional `release_tag` and `publish` boolean inputs.

1. **generate** — checks out the default branch, resolves a stable release tag (dispatch input, tag-shaped `workflow_run.head_branch`, or latest stable release), downloads the published release assets with `gh`, runs `generate.py` with `--assets-dir` so every downloaded asset is verified against `SHA256SUMS.txt`, runs available external validators, and uploads manifests, canonical metadata, validation results, and the initial report. Hidden files (`.SRCINFO`) are included.
2. **publish** (dispatch with `publish: true`) — runs optional adapters for `winget`, `scoop`, `homebrew`, `aur`, `rustyard`, plus manual/disabled status adapters for `flathub`, `nix`, and `crates_io`. Missing secrets produce `skipped` statuses without failing the workflow.
3. **publish-chocolatey** (dispatch with `publish: true`) — runs on `windows-latest` with `choco` available.
4. **report** — always runs after a successful generate, overlays any publish statuses, regenerates `distribution-report.json` and `.md`, writes the Markdown report to the job summary, and uploads the final report artifact.

The workflow uses only `contents: read`, a non-cancelling concurrency group, and actions pinned through `.github/workflows/actions.lock` (`actions/checkout@v7.0.1`, `actions/download-artifact@v8.0.2`, `actions/upload-artifact@v7.0.2`).

### `.github/workflows/package-validation.yml`

Runs on pull requests, pushes to `main`/`dev`, and `workflow_dispatch`. It runs the packaging unit tests, generates and validates the pinned fixture release into a temporary directory, and validates the checked-in manifests against the fixture metadata. This workflow never publishes and uses `contents: read`.

When refreshing checked-in manifests for a new release, update the fixture release metadata and `SHA256SUMS` alongside the manifests.

## Required secrets and repository variables

All secrets are optional; without them the generate/report workflow still succeeds and publish adapters report `skipped`.

| Name | Kind | Used by | Notes |
| --- | --- | --- | --- |
| `WINGET_TOKEN` | Secret | WinGet | GitHub token that can push to a `microsoft/winget-pkgs` fork and open PRs. Requires `gh` auth on the runner. |
| `WINGET_FORK_OWNER` | Variable | WinGet | Optional fork owner override; defaults to `RohitNale`. |
| `SCOOP_BUCKET_TOKEN` | Secret | Scoop | Token with contents write access to `RohitNale/scoop-bucket`; the repository must exist before the first run. |
| `CHOCOLATEY_API_KEY` | Secret | Chocolatey | API key for `choco push` to `community.chocolatey.org`. |
| `HOMEBREW_TAP_TOKEN` | Secret | Homebrew | Token with contents write access to `RohitNale/homebrew-tap`; the repository must exist. |
| `AUR_SSH_PRIVATE_KEY` | Secret | AUR | Private SSH key registered on the AUR account for `aegispq-bin`. |
| `AUR_KNOWN_HOSTS` | Secret | AUR | Optional pinned AUR SSH host key; if unset, `StrictHostKeyChecking=accept-new` is used. |
| `RUSTYARD_TOKEN` | Secret | Rustyard | GitHub token that can push to a `rustyardorg/rustyard` fork and open PRs. |
| `RUSTYARD_FORK_OWNER` | Variable | Rustyard | Optional fork owner override; defaults to `RohitNale`. |
| `FLATHUB_TOKEN` | Secret | Flathub | Reserved for future Flathub automation; the current adapter is manual only. |
| `NIXPKGS_TOKEN` | Secret | Nix | Reserved for future nixpkgs automation; the current adapter is manual only. |
| `CRATES_IO_TOKEN` | Secret | crates.io | Not used; crates.io publishing is disabled. |

Before enabling pushes, create the dedicated `RohitNale/scoop-bucket` and `RohitNale/homebrew-tap` repositories with their default branches, create the WinGet/Rustyard forks, register the AUR SSH key for `aegispq-bin`, and configure the matching GitHub repository secrets/variables.

## Local commands

Run packaging tests:

```bash
python3 -m unittest discover -s scripts/packaging/tests -v
```

Generate manifests from the checked-in v0.1.0 fixtures into a temporary directory:

```bash
python3 scripts/packaging/generate.py \
  --root . \
  --release-json scripts/packaging/tests/fixtures/release-v0.1.0.json \
  --checksums-file scripts/packaging/tests/fixtures/SHA256SUMS-v0.1.0.txt \
  --out-dir dist/package-manifests \
  --metadata-out dist/release-metadata.json \
  --report-dir dist \
  --external
```

Refresh checked-in manifests and the report from a published GitHub Release:

```bash
python3 scripts/packaging/generate.py --tag v0.1.0 \
  --out-dir . \
  --metadata-out dist/release-metadata.json \
  --report-dir dist \
  --external
```

Validate checked-in manifests against canonical metadata:

```bash
python3 scripts/packaging/validate.py --release dist/release-metadata.json --root . --external
```

Run optional publish adapters manually (missing credentials return `skipped`):

```bash
python3 scripts/packaging/publish.py scoop \
  --manifests . \
  --metadata dist/release-metadata.json \
  --status-out dist/publish-status/scoop.json
```

Trigger the automation for a published release, optionally attempting publishing with configured secrets:

```bash
gh workflow run package-manifests.yml \
  -f release_tag=v0.1.0 \
  -f publish=false
```

Set `-f publish=true` only after the relevant secrets and destination repositories exist.

## Install test commands

These commands are for testing after a package is actually submitted/published. Do not run them expecting success for v0.1.0 yet.

```powershell
# WinGet (after accepted into winget-pkgs)
winget install --id RohitNale.AegisPQ --exact --source winget --accept-package-agreements --accept-source-agreements

# Scoop (after the bucket and manifest exist)
scoop bucket add aegispq https://github.com/RohitNale/scoop-bucket
scoop install aegispq

# Chocolatey (after moderation)
choco install aegispq -y
```

```bash
# Homebrew (after the tap is pushed)
brew tap RohitNale/tap
brew install --cask aegispq

# Flathub (after initial submission/review)
flatpak remote-add --if-not-exists flathub https://flathub.org/repo/flathub.flatpakrepo
flatpak install flathub io.github.RohitNale.AegisPQ
flatpak run io.github.RohitNale.AegisPQ

# Local Flathub manifest build (from packaging/flathub, with runtime/SDK installed)
flatpak-builder --user --install --force-clean build-dir io.github.RohitNale.AegisPQ.yml

# AUR (after push)
yay -S aegispq-bin

# Nix (after nixpkgs acceptance)
nix run github:NixOS/nixpkgs#aegispq

# Rustyard (after registry merge)
rustyard install aegispq
```

## Validation and limitations

- Local validation covers deterministic double-render, all generated file formats, checksum/asset consistency, unsupported-arch rejection, report semantics, missing-credential adapter behavior, and checked-in manifest freshness.
- The v0.1.0 validation run on Windows passed: all 16 unit tests, `winget validate` for `packaging/winget`, `bash -n` for the AUR `PKGBUILD`, PowerShell parsing for both Chocolatey scripts, and the local structural validators.
- `ruby -c`, `nix-instantiate --parse`, `flatpak-builder`, and `makepkg` were skipped locally because those tools are not installed on the Windows runner; they run when available in CI.
- Homebrew cask installation is untested because no tap exists yet and the macOS app is unsigned/not notarized.
- Flathub source builds have not been executed in a Flatpak sandbox; the offline Cargo sources and runtime/SDK version must be verified on a Linux Flathub-capable runner.
- Nix flake/sandbox builds have not been executed locally; `cargoLock.lockFile` requires the committed `Cargo.lock` beside the derivation.
- Chocolatey and Scoop installs are untested because their destination repositories/package entries do not exist yet.
- No Linux ARM64 package metadata is generated or advertised.
- crates.io installation is unsupported.

## Remaining external steps

1. Merge these packaging changes and workflows to the default branch (`main`) so `workflow_run` can trigger from the `Release` workflow.
2. Create `RohitNale/scoop-bucket` and `RohitNale/homebrew-tap`, create WinGet and Rustyard forks, and add the required secrets/variables.
3. Register the AUR SSH key for `aegispq-bin`.
4. Run `Package manifests` with `publish=false` to confirm generation from the live v0.1.0 release, then with `publish=true` (or run individual adapters) to create the WinGet/Rustyard PRs and push Scoop/Homebrew/AUR/Chocolatey updates.
5. Submit `packaging/flathub/` as the initial Flathub PR and submit the Nix derivation to nixpkgs for review.
6. Wait for external reviews/acceptance, then update the status report and documentation from generated/validated to published only when actually live.
