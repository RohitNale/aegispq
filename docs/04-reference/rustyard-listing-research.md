# Rustyard Listing Research

Research on how AegisPQ is listed in and installed through [Rustyard](https://rustyard.store) (`rustyardorg/rustyard`). Sources are primary: the Rustyard repository pinned at commit [`cab0220`](https://github.com/rustyardorg/rustyard/commit/cab0220a44d0e65c2e014631a14ebc487e54a58f) (v0.53.2, 2026-12-25) and the AegisPQ repository at [`f46f3f3`](https://github.com/RohitNale/aegispq/commit/f46f3f398f3abdacf4d6ae23324951fa3e197ada), plus GitHub REST API responses for `RohitNale/aegispq`. Date: 2026-12-25.

## Verdict

- **Manifest fields are valid, but the current Windows release artifacts would fail Rustyard asset resolution.** The draft manifest in [`rustyard/aegispq.toml`](https://github.com/RohitNale/aegispq/blob/f46f3f398f3abdacf4d6ae23324951fa3e197ada/rustyard/aegispq.toml) uses only schema fields, and `category = "system"`, `gui = true`, `binaries = ["aegispq"]`, and all 10 keywords pass validation. However, the release workflow's Windows files (`aegispq-0.1.0.exe` and `aegispq-0.1.0-setup.exe`) do not state an architecture, so Rustyard classifies both as Windows x86-64 with unstated arch and rejects the app as **ambiguous** ([`assets.rs`](https://github.com/rustyardorg/rustyard/blob/cab0220a44d0e65c2e014631a14ebc487e54a58f/crates/core/src/assets.rs#L307-L420), [`release_files.rs`](https://github.com/rustyardorg/rustyard/blob/cab0220a44d0e65c2e014631a14ebc487e54a58f/crates/core/src/bin/rustyard-registry/release_files.rs#L90-L114)). Fix by putting `x86_64` in the Windows file names, or add a `[install.windows]` override.
- **No published GitHub Release exists yet.** `RohitNale/aegispq` is **public**, MIT-licensed, Rust is 100% of the language, and tag `v0.1.0` exists (same commit as `main`). But `GET /repos/RohitNale/aegispq/releases` returns `[]`, and the one Release workflow run ([`51816469431`](https://api.github.com/repos/RohitNale/aegispq/actions/runs/51816469431)) concluded `failure`: `Build x86_64-apple-darwin` was cancelled and `Publish GitHub Release` was skipped. Rustyard only offers the latest stable, published, non-draft, non-prerelease release ([`CONTRIBUTING.md` — Releases](https://github.com/rustyardorg/rustyard/blob/cab0220a44d0e65c2e014631a14ebc487e54a58f/CONTRIBUTING.md#releases)).
- **The app repo needs no Rustyard-specific config file.** There is no `.rustyard.toml` or in-repo manifest convention. The only submission artifact is `registry/apps/aegispq.toml` in a PR to `rustyardorg/rustyard` ([`CONTRIBUTING.md` — Add an app](https://github.com/rustyardorg/rustyard/blob/cab0220a44d0e65c2e014631a14ebc487e54a58f/CONTRIBUTING.md#add-an-app)).
- **New project process applies.** AegisPQ was created 2026-12-24 with 0 stars and no history, so it is a Rustyard **New project** (not established: <1000 stars, and not ≥100 stars + ≥6 months old) and will get a VirusTotal scan, source review, sandbox run, and the **New project** label ([`policy.rs`](https://github.com/rustyardorg/rustyard/blob/cab0220a44d0e65c2e014631a14ebc487e54a58f/crates/core/src/policy.rs#L5-L17), [`CONTRIBUTING.md` — New projects](https://github.com/rustyardorg/rustyard/blob/cab0220a44d0e65c2e014631a14ebc487e54a58f/CONTRIBUTING.md#new-projects)). Publisher check should pass: owner `RohitNale` was created 2018-11-10 and owns non-fork repos older than 90 days (`Image-Processing` 2020, `os-tools` 2022, etc.), satisfying the fallback when followers <10 ([`review.rs`](https://github.com/rustyardorg/rustyard/blob/cab0220a44d0e65c2e014631a14ebc487e54a58f/crates/core/src/bin/rustyard-registry/review.rs#L392-L444), [user API](https://api.github.com/users/RohitNale), [repos API](https://api.github.com/users/RohitNale/repos?per_page=100&sort=created)).
- **The draft's comments and [`release-and-packaging.md`](./release-and-packaging.md) are stale.** They describe Windows `.zip` files and `SHA256SUMS` / `aegispq-v<version>` naming. The current [`.github/workflows/release.yml`](https://github.com/RohitNale/aegispq/blob/f46f3f398f3abdacf4d6ae23324951fa3e197ada/.github/workflows/release.yml) ships Linux/macOS `.tar.gz`, standalone Windows `.exe` portables, Inno Setup `-setup.exe` installers, and `SHA256SUMS.txt`; no `.zip` and no leading `v` in asset filenames.

## Repo and Release Status (Question 6)

| Item | State | Source |
| --- | --- | --- |
| Visibility | Public, MIT, default branch `main`, 0 stars, 0 forks | [repo API](https://api.github.com/repos/RohitNale/aegispq) |
| Created | 2026-12-24T11:14:15Z | [repo API](https://api.github.com/repos/RohitNale/aegispq) |
| Languages | Rust only (~364,721 bytes) | [languages API](https://api.github.com/repos/RohitNale/aegispq/languages) |
| Tags | `v0.1.0` at `f46f3f398f3abdacf4d6ae23324951fa3e197ada` | [tags API](https://api.github.com/repos/RohitNale/aegispq/tags) |
| Tag vs `main` | Same commit; local `HEAD` is also `f46f3f3` (branch `dev`, clean) | [compare API](https://api.github.com/repos/RohitNale/aegispq/compare/main...v0.1.0) |
| Releases | None (`[]`) | [releases API](https://api.github.com/repos/RohitNale/aegispq/releases) |
| Release workflow runs | One run, `failure` (run `51816469431`); jobs: Linux success, Windows x64/ARM64 success, macOS ARM64 success, macOS x86-64 **cancelled**, publish **skipped** | [runs API](https://api.github.com/repos/RohitNale/aegispq/actions/runs?per_page=3), [jobs API](https://api.github.com/repos/RohitNale/aegispq/actions/runs/51816469431/jobs) |
| Owner account | `RohitNale`, joined 2018-11-10, 1 follower, 11 public repos, no `aegispq` conflict in Rustyard registry/incumbents | [user API](https://api.github.com/users/RohitNale), [`registry/apps`](https://github.com/rustyardorg/rustyard/tree/cab0220a44d0e65c2e014631a14ebc487e54a58f/registry/apps), [`incumbents.toml`](https://github.com/rustyardorg/rustyard/blob/cab0220a44d0e65c2e014631a14ebc487e54a58f/registry/incumbents.toml) |

Key workflow gap: a tag alone is not a release. GitHub Actions creates the Release only when the workflow's `publish` job runs successfully and `softprops/action-gh-release` uploads the assets with `draft: false`.

## 1. Manifest Schema (Question 1)

Exact schema in [`crates/core/src/manifest.rs`](https://github.com/rustyardorg/rustyard/blob/cab0220a44d0e65c2e014631a14ebc487e54a58f/crates/core/src/manifest.rs#L8-L46) (`#[serde(deny_unknown_fields)]`, so any unknown key is rejected) and [`validate.rs`](https://github.com/rustyardorg/rustyard/blob/cab0220a44d0e65c2e014631a14ebc487e54a58f/crates/core/src/bin/rustyard-registry/validate.rs). Registry validation requires `manifest.id == file stem` and rejects duplicate repositories and duplicate case-insensitive names.

| Field | Required | Type / rule |
| --- | --- | --- |
| `id` | No (defaults to file stem) | String; ≤64; starts lowercase letter or digit; only `[a-z0-9._-]`; for registry apps must equal `<file stem>`. `aegispq` is valid. |
| `name` | Yes | String; non-empty, ≤64 chars, no control/bidi characters. |
| `repository` | Yes | Exactly `https://github.com/<owner>/<repo>` (optional `.git`). |
| `description` | No | String; overrides GitHub description. No extra schema constraint enforced. |
| `category` | No | `Option<String>`. Documented values: `data`, `development`, `games`, `productivity`, `server`, `social`, `system`, `terminal` ([`features.rs`](https://github.com/rustyardorg/rustyard/blob/cab0220a44d0e65c2e014631a14ebc487e54a58f/crates/core/src/features.rs#L9-L19), [manifest reference](https://github.com/rustyardorg/rustyard/blob/cab0220a44d0e65c2e014631a14ebc487e54a58f/CONTRIBUTING.md#manifest-reference)). `system` is valid. |
| `icon` | No | `https://raw.githubusercontent.com/...` ending `.png`, `.jpg`, or `.jpeg`, no `..`. |
| `kind` | No | `application` (default), `library`, `framework`. `library`/`framework` are searchable, never installed. |
| `gui` | No | Boolean, default `false`. `true` marks a windowed app. |
| `binaries` | No | Array of program names to put on PATH; each non-empty, ≤64 chars, not starting `.` or `-`, only alphanumerics or `._+-`. Detected from assets when omitted. |
| `alternatives_to` | No | Array of strings or `{ name, relation = "direct" | "partial", notes?, compared_on?, checked? }`. Names must exist in `registry/incumbents.toml`. Every `partial` added/changed in a PR needs `notes`, `compared_on` (`windows`/`macos`/`linux`), and `checked` (`YYYY-MM-DD`). |
| `unofficial` | No | String; names the service when the app is an unofficial client; ≤64 chars. |
| `keywords` | No | Array, max 12; each 2–32 chars, trimmed, no control chars. |
| `packages` | No | Table of `manager = "package"`; managers: `homebrew`, `homebrew-cask`, `winget`, `scoop`, `flatpak`, `apt`, `dnf`, `pacman`, `cargo`, `cargo-binstall`; package name ≤128, valid chars, not starting `-`. Only list packages that exist and point to the repo. |
| `install.<os>` | No | `windows`, `macos`, or `linux` override; `type` required. `type` is a package manager, `github-release`, `url`, or a format key (`zip`, `tar.gz`, `tar.xz`, `binary`, `appimage`, `dmg`, `pkg`, `msi`, `exe`, `deb`, `rpm`). Optional `asset_pattern` (wildcards `*`/`?`, case-insensitive), `arches` (`x86_64`, `aarch64`), and for fixed `url`: `url` + optional 64-hex `sha256`; `url` and `asset_pattern` are mutually exclusive. An override is the only source on that OS. |

**Category detail:** the schema keeps `category` as a free `Option<String>` and no manifest check against `CATEGORIES` was found; the 8 values are the documented set and are enforced for feature claims (`registry/features.toml`) in [`features.rs`](https://github.com/rustyardorg/rustyard/blob/cab0220a44d0e65c2e014631a14ebc487e54a58f/crates/core/src/features.rs#L368-L372). `system` is the right documented category for AegisPQ.

### What the current draft (`rustyard/aegispq.toml`) gets right or wrong

- `id`, `name`, `description`, `repository`, `category`, `gui`, `binaries`, and all 10 `keywords` are valid. Keyword lengths are 2–32 and count ≤12.
- Comments are TOML comments (ignored by CI) but wrong: the repo is already public, a GitHub Release is missing (not the tag), Windows assets are `.exe` not `.zip`, asset names have no leading `v`, and the checksum file is `SHA256SUMS.txt`.
- No `alternatives_to` is present. That is optional; adding one requires the program to exist in [`registry/incumbents.toml`](https://github.com/rustyardorg/rustyard/blob/cab0220a44d0e65c2e014631a14ebc487e54a58f/registry/incumbents.toml). Relevant entries do exist (`putty`, `termius`, `winscp`, `filezilla`). A plain string claims a full replacement; if AegisPQ only covers part of PuTTY/Termius/WinSCP, use the detailed form with `relation = "partial"`, `notes`, `compared_on`, and `checked`.
- The draft fails the Windows target only because of release-asset naming/ambiguity (below), not because of a schema error.

Recommended manifest after fixing Windows asset names:

```toml
id = "aegispq"
name = "AegisPQ"
description = "Offline post-quantum SSH key auditor, hybrid key generator, host manager, and encrypted secret vault."
repository = "https://github.com/RohitNale/aegispq"
category = "system"
# Optional: assets/logo.png is 512x512 PNG; repo has no auto-detected icon.png/icons/.
icon = "https://raw.githubusercontent.com/RohitNale/aegispq/HEAD/assets/logo.png"
gui = true
binaries = ["aegispq"]
keywords = [
    "ml-dsa",
    "ed25519",
    "argon2id",
    "xchacha20",
    "totp",
    "bip39",
    "passphrase",
    "openssh",
    "keyring",
    "security",
]
```

If the Windows release file names stay as they are, add this override so x86-64 Windows resolves to the portable exe instead of becoming ambiguous:

```toml
[install.windows]
type = "binary"
asset_pattern = "aegispq-*.exe"
arches = ["x86_64"]
```

`type = "binary"` excludes `-setup.exe` (classified `Installer`); `arches = ["x86_64"]` gives the unarchitected x64 portable exe an architecture; on Windows ARM64 the `-arm64.exe` portable wins natively over the emulated x64 one. Recommended instead is to put the arch in the release names so no override is needed.

## 2. Release Asset Naming, Format, and Checksums (Question 2)

There is **no fixed filename template**. Rustyard selects assets by token heuristics and requires an unambiguous single match per target platform per OS; the six CI targets are Windows x86-64, Windows ARM64, macOS x86-64, macOS ARM64, Linux x86-64, Linux ARM64 ([`platform.rs`](https://github.com/rustyardorg/rustyard/blob/cab0220a44d0e65c2e014631a14ebc487e54a58f/crates/core/src/platform.rs#L99-L139), [`release_files.rs`](https://github.com/rustyardorg/rustyard/blob/cab0220a44d0e65c2e014631a14ebc487e54a58f/crates/core/src/bin/rustyard-registry/release_files.rs#L56-L114)).

### Classification rules ([`assets.rs`](https://github.com/rustyardorg/rustyard/blob/cab0220a44d0e65c2e014631a14ebc487e54a58f/crates/core/src/assets.rs#L185-L420))

- **OS tokens:** `windows`, `win`, `win32`, `win64`, `msvc`, `mingw`; `darwin`, `macos`, `apple*`, `osx`, `mac`; `linux`, `lnx`; `.exe` implies Windows. `linux-android` and unsupported arches (`riscv*`, `ppc*`, `s390*`, `loongarch*`, `mips*`, `sparc*`) are skipped.
- **Arch tokens:** `x86_64`, `x86-64`, `amd64`, `x64`, `win64`, `linux64`, `intel`; `aarch64`, `arm64`, `armv8`, `apple-silicon`; x86/32-bit tokens. `universal` counts for both macOS arches. An asset with **no arch token** is "unstated" and causes `Ambiguous` unless the platform filter has `asset_pattern` + `arches` (or the asset is `universal` on macOS). This is the rule AegisPQ's Windows x64 files currently trip.
- **Formats:** `.tar.gz`/`.tgz` and `.tar.xz`/`.txz`, `.zip`, `.AppImage`, `.dmg`, `.pkg`, `.msi`, `.deb`, `.rpm`, `.exe`. `.exe` is `Installer` when its name has token `setup`, `installer`, or `install`; otherwise it is `Binary` (portable). `Binary` is installed directly by Rustyard; `Installer`/`Msi`/`Pkg`/`Deb`/`Rpm` are handed to the OS installer. Rustyard directly manages Zip, TarGz, TarXz, Binary, AppImage, and Dmg ([`assets.rs`](https://github.com/rustyardorg/rustyard/blob/cab0220a44d0e65c2e014631a14ebc487e54a58f/crates/core/src/assets.rs#L90-L107)).
- **Format preference:** TarGz/Zip 30 > TarXz 29 > Binary 25 > AppImage 22 > Dmg 18 > Msi 10 > Installer/Pkg 8 > Deb/Rpm 6; libc preference Musl 3 > Gnu 2 on Linux, Msvc 3 > Gnu 1 on Windows; Windows Zip gets a native bonus. Files such as checksums, signatures, source archives, debug symbols, update feeds are excluded ([`assets.rs`](https://github.com/rustyardorg/rustyard/blob/cab0220a44d0e65c2e014631a14ebc487e54a58f/crates/core/src/assets.rs#L117-L145), [`assets.rs`](https://github.com/rustyardorg/rustyard/blob/cab0220a44d0e65c2e014631a14ebc487e54a58f/crates/core/src/assets.rs#L185-L214)).

### AegisPQ current assets vs. Rustyard resolution

Current workflow at [`release.yml`](https://github.com/RohitNale/aegispq/blob/f46f3f398f3abdacf4d6ae23324951fa3e197ada/.github/workflows/release.yml) would publish, for tag `v0.1.0` (version `0.1.0` stripped of `v`):

| Target | Asset | Rustyard classification | Result |
| --- | --- | --- | --- |
| Linux x86-64 | `aegispq-0.1.0-x86_64-unknown-linux-gnu.tar.gz` | TarGz, Linux, X86_64, Gnu | Selected |
| Linux ARM64 | (none built) | — | `no release asset` (tolerated; Linux still installable on x86-64). Add `aarch64-unknown-linux-gnu` for full coverage. |
| macOS ARM64 | `aegispq-0.1.0-aarch64-apple-darwin.tar.gz` | TarGz, macOS, Aarch64 | Selected |
| macOS x86-64 | `aegispq-0.1.0-x86_64-apple-darwin.tar.gz` | TarGz, macOS, X86_64 | Selected |
| Windows x86-64 | `aegispq-0.1.0.exe`, `aegispq-0.1.0-setup.exe` | Binary/Installer, Windows, **arch unstated** | **Ambiguous -> CI hard error** |
| Windows ARM64 | `aegispq-0.1.0-arm64.exe` (portable) vs `...-arm64-setup.exe` | Binary/Installer, Windows, Aarch64 | Portable selected (Binary preference over Installer) |

Note `list` of `files()` only errors on `Ambiguous`; missing assets for one arch are printed as `no release asset`. `platforms` excludes an OS only when no target resolves and no package manager covers it ([`release_files.rs`](https://github.com/rustyardorg/rustyard/blob/cab0220a44d0e65c2e014631a14ebc487e54a58f/crates/core/src/bin/rustyard-registry/release_files.rs#L56-L114), [`resolve.rs`](https://github.com/rustyardorg/rustyard/blob/cab0220a44d0e65c2e014631a14ebc487e54a58f/crates/core/src/bin/rustyard-registry/resolve.rs#L330-L337)).

**Fix options:**
1. Preferred: rename Windows files to state the architecture, matching Rust target naming style: `aegispq-0.1.0-x86_64.exe`, `aegispq-0.1.0-x86_64-setup.exe`, `aegispq-0.1.0-arm64.exe`, `aegispq-0.1.0-arm64-setup.exe` (update `release.yml` body links and `$portableName` / `$setupBase`). Then the default matcher picks portable over setup on both x64 and ARM64 with no manifest override.
2. Or restore `.zip` per target (for example `aegispq-0.1.0-x86_64-pc-windows-msvc.zip` containing `aegispq.exe`): Zip scores higher than Setup and includes the target arch token.
3. Or keep current names and add the `[install.windows]` override shown above.

### Checksums

- A checksum file is **not required**, but if absent Rustyard verifies with the GitHub release asset digest when present, otherwise marks the download unverified ([`plan.rs`](https://github.com/rustyardorg/rustyard/blob/cab0220a44d0e65c2e014631a14ebc487e54a58f/crates/core/src/install/plan.rs)). With a publisher checksum file, it verifies against that first.
- Recognized names per asset: `<asset>.sha256` / `<asset>.sha256sum`, `<stem>.sha256` / `<stem>.sha256sum`, or a multi-file checksum file whose name contains `sha256` or `checksums` (for example `SHA256SUMS`, `SHA256SUMS.txt`, `checksums.txt`) and is not a `.sig`/`.asc`/`.minisig`, does not contain `sha512`, and is classified as excluded ([`assets.rs::checksum_candidates`](https://github.com/rustyardorg/rustyard/blob/cab0220a44d0e65c2e014631a14ebc487e54a58f/crates/core/src/assets.rs#L435-L463)).
- Accepted lines: `<64-hex>  <filename>`, `<64-hex> *<filename>`, `SHA256 (<filename>) = <64-hex>`; basename matching and lowercase hex ([`parse_checksum`](https://github.com/rustyardorg/rustyard/blob/cab0220a44d0e65c2e014631a14ebc487e54a58f/crates/core/src/assets.rs#L554-L586)).
- AegisPQ's publish job writes `SHA256SUMS.txt` via `sha256sum *.exe *.tar.gz > SHA256SUMS.txt`; this is recognized by Rustyard. (AegisPQ's own updater in [`src/updates.rs`](https://github.com/RohitNale/aegispq/blob/f46f3f398f3abdacf4d6ae23324951fa3e197ada/src/updates.rs#L65-L70) accepts either `SHA256SUMS.txt` or `SHA256SUMS`, so the mismatch noted in the packaging doc does not break the updater.)
- **Name collision caution:** after renaming Windows files, ensure only one matching file per platform passes the resolver. `-setup.exe` is separately classified as `Installer` and loses to the portable `Binary` on format preference, so it does not cause ambiguity once the portable names carry `x86_64`/`arm64`.

### Archive layout expectations

- Rustyard extracts Zip, TarGz, TarXz with path-traversal/symlink protection; Unix executable bits are preserved ([`archive.rs`](https://github.com/rustyardorg/rustyard/blob/cab0220a44d0e65c2e014631a14ebc487e54a58f/crates/core/src/archive.rs)).
- `find_executables` searches up to depth 4 and matches executables to manifest `binaries` by exact/case-insensitive name, prefix, or platform tokens; docs/libraries are ignored; on Unix a script or binary must have the executable bit ([`place.rs`](https://github.com/rustyardorg/rustyard/blob/cab0220a44d0e65c2e014631a14ebc487e54a58f/crates/core/src/install/place.rs#L292-L389)).
- On macOS, `find_app_bundle` accepts a top-level `.app` directory or a `.app` one level below, then copies it to `~/Applications/<Name>.app` ([`place.rs`](https://github.com/rustyardorg/rustyard/blob/cab0220a44d0e65c2e014631a14ebc487e54a58f/crates/core/src/install/place.rs#L500-L609), [`find_app_bundle`](https://github.com/rustyardorg/rustyard/blob/cab0220a44d0e65c2e014631a14ebc487e54a58f/crates/core/src/install/place.rs#L418-L437)). AegisPQ's tar (`AegisPQ.app`, `assets/`, `README.md`, `LICENSE` at archive root, executable `Contents/MacOS/aegispq`, `Info.plist` + `.icns`) fits.
- On Linux, AegisPQ's tar has a top folder containing `aegispq` (executable) and `usr/share/...`; the binary is found by name at depth 1. Rustyard creates its own desktop entry/shortcut for GUI apps ([`place.rs`](https://github.com/rustyardorg/rustyard/blob/cab0220a44d0e65c2e014631a14ebc487e54a58f/crates/core/src/install/place.rs#L560-L600)); shipping a `.desktop` file is harmless, not required.
- On Windows, a `Binary` `.exe` is placed as `aegispq.exe` in the app directory; zip/tar archives would be extracted and searched for `aegispq.exe`. Windows GUI shortcuts are created by Rustyard.

## 3. App-Repo Metadata and Release Requirements (Question 3)

Required by Rustyard CI/review (all from primary sources):

- **Public GitHub repository with an open-source license** GitHub recognizes (`LICENSE` at root). AegisPQ: MIT, public — done.
- **Rust is the largest or second-largest language** on GitHub's language API (≥30% unless second largest; "Partly Rust" label if second). AegisPQ: 100% Rust — done.
- **A published GitHub Release, not just a tag**: latest stable, `draft: false`, non-prerelease, marked Latest; pre-releases/drafts are never offered. Release assets must be attached. ([`HOW-IT-WORKS.md`](https://github.com/rustyardorg/rustyard/blob/cab0220a44d0e65c2e014631a14ebc487e54a58f/docs/HOW-IT-WORKS.md), [`CONTRIBUTING.md` — Releases](https://github.com/rustyardorg/rustyard/blob/cab0220a44d0e65c2e014631a14ebc487e54a58f/CONTRIBUTING.md#releases))
- **Release built by GitHub Actions from the tag / provenance**:
  - Best: build in GitHub Actions on the tag and attest each offered asset with [`actions/attest-build-provenance`](https://github.com/actions/attest-build-provenance) (needs `id-token: write`, `attestations: write`, `contents: read`/`write` as appropriate). Rustyard then shows **Verified build** ([`CONTRIBUTING.md` — How a new app is checked](https://github.com/rustyardorg/rustyard/blob/cab0220a44d0e65c2e014631a14ebc487e54a58f/CONTRIBUTING.md#how-a-new-app-is-checked), [`audit.rs`](https://github.com/rustyardorg/rustyard/blob/cab0220a44d0e65c2e014631a14ebc487e54a58f/crates/core/src/bin/rustyard-registry/audit.rs#L391-L405)).
  - Fallback accepted by code: assets uploaded by `github-actions[bot]` from a tag that is on the default branch ([`verified.rs`](https://github.com/rustyardorg/rustyard/blob/cab0220a44d0e65c2e014631a14ebc487e54a58f/crates/core/src/bin/rustyard-registry/verified.rs#L77-L112), [`github.rs`](https://github.com/rustyardorg/rustyard/blob/cab0220a44d0e65c2e014631a14ebc487e54a58f/crates/core/src/github.rs#L38-L45), [`source_commit.rs`](https://github.com/rustyardorg/rustyard/blob/cab0220a44d0e65c2e014631a14ebc487e54a58f/crates/core/src/bin/rustyard-registry/source_commit.rs)). AegisPQ's current workflow has no attestation step and relies on this fallback; adding attestation is safer and required to guarantee the badge if upload attribution or tag-on-default-branch checks are uncertain.
  - Build must not come from hand-uploaded files or another repository; fixed `url` installs are automatically "not verified".
- **`Cargo.toml` / `Cargo.lock`**:
  - `Cargo.toml` needs normal package metadata (name, version, license, repository, description). AegisPQ's [`Cargo.toml`](https://github.com/RohitNale/aegispq/blob/f46f3f398f3abdacf4d6ae23324951fa3e197ada/Cargo.toml) already has workspace version `0.1.0`, MIT, repository, description, and `[profile.release]` (`lto = "thin"`, `codegen-units = 1`, `strip = true`, `panic = "abort"`).
  - `Cargo.lock` at the release tag root is read by CI for RustSec vulnerability checks (`raw_file(..., "Cargo.lock")` in [`advisories.rs`](https://github.com/rustyardorg/rustyard/blob/cab0220a44d0e65c2e014631a14ebc487e54a58f/crates/core/src/bin/rustyard-registry/advisories.rs#L285-L315)). Keep it committed and up to date.
  - `cargo-deny` runs on source at the release tag; crates from outside crates.io or patched copies are noted/reviewed.
- **No `.rustyard.toml` or other Rustyard file in the app repo.** The only manifest is the registry PR file. A `Listed on Rustyard` README badge is optional post-merge per [`CONTRIBUTING.md`](https://github.com/rustyardorg/rustyard/blob/cab0220a44d0e65c2e014631a14ebc487e54a58f/CONTRIBUTING.md#add-an-app).
- **Optional funding file** (`.github/FUNDING.yml`, `FUNDING.yml`, or `docs/FUNDING.yml`) adds a Support box; not required ([`CONTRIBUTING.md`](https://github.com/rustyardorg/rustyard/blob/cab0220a44d0e65c2e014631a14ebc487e54a58f/CONTRIBUTING.md#add-an-app)).
- **Source review and sandbox expectations**: Claude reads source at the release tag; the Linux x86-64 program is run under strace/sandbox with `--help`, `--version`, and no arguments, no network, fake credentials. AegisPQ is a GUI app that opens a window; those runs are noted/checked without network requirement. Nothing special is needed beyond normal behavior, though `--help`/`--version` handling is nice for the sandbox check.

## 4. Submission Process (Question 4)

From [`CONTRIBUTING.md`](https://github.com/rustyardorg/rustyard/blob/cab0220a44d0e65c2e014631a14ebc487e54a58f/CONTRIBUTING.md#add-an-app), [`.github/pull_request_template.md`](https://github.com/rustyardorg/rustyard/blob/cab0220a44d0e65c2e014631a14ebc487e54a58f/.github/pull_request_template.md), and [`review.yml`](https://github.com/rustyardorg/rustyard/blob/cab0220a44d0e65c2e014631a14ebc487e54a58f/.github/workflows/review.yml):

1. Fork `rustyardorg/rustyard` (or use a branch if you have write access), branch from `main`, and add exactly `registry/apps/aegispq.toml`. No Rust code changes are needed to list an app; only `registry/apps/` (+ optional `registry/incumbents.toml` if adding new alternatives) is touched for a pure new-app PR.
2. Open a PR against `main` with a Conventional Commit title: `feat(registry): add aegispq` (new apps release nothing; `feat(registry)` is a no-release scope per [pull-request titles](https://github.com/rustyardorg/rustyard/blob/cab0220a44d0e65c2e014631a14ebc487e54a58f/CONTRIBUTING.md#pull-request-titles)).
3. Fill the PR template:
   - "What this changes"
   - "Adding an application"
   - Required acknowledgments: "I read CI's comment on which file each platform installs." and "Each partial alternative has `notes` (what is missing), `compared_on` and `checked`." (the latter is N/A if no partial alternatives).
4. CI runs automatically with review labels/checks:
   - `Registry` workflow validates manifest/offline rules, checks partial alternatives against base, resolves changed manifests (repo exists/license/Rust share/release/assets), and comments with what each platform installs ([`.github/workflows/registry.yml`](https://github.com/rustyardorg/rustyard/blob/cab0220a44d0e65c2e014631a14ebc487e54a58f/.github/workflows/registry.yml)).
   - New-app check (`review.yml`) checks latest release tag/source commit/provenance, publisher, packages, dependencies (`cargo-deny` + RustSec/Cargo.lock), build match, source review by Claude, sandbox run, VirusTotal (new projects or files without CI proof), and posts one verdict comment. It labels maintainer decisions and uses `merge`/`recheck`/`hold` labels; the maintainer usually adds `merge` after review, then the workflow merges when checks pass (auto-merge may apply only when `AUTO_MERGE_CLEAN_APPS=true` and every row is clean).
   - First-time contributor workflow runs may need maintainer approval; new-app-only PRs are approved automatically where possible.
5. Optional local pre-check (needs a token and network):
   ```
   GITHUB_TOKEN=... cargo run -p rustyard-core --bin rustyard-registry -- check registry aegispq
   ```
6. After merge, the Registry workflow publishes `index.json`; the app appears on [rustyard.store](https://rustyard.store) and in Rustyard within minutes/a scheduled build. The website URL follows `https://rustyard.store/apps/aegispq/`.

There is no requirement to add `aegispq` to `registry/incumbents.toml` because the manifest has no `alternatives_to`. If `alternatives_to` is added (for example `putty` or `termius` as partial alternatives), that PR may also need to add new incumbents, and any `partial` entry must carry all three comparison fields.

## 5. How Users Install from Rustyard (Question 5)

CLI examples from [`docs/HOW-IT-WORKS.md` — Command line](https://github.com/rustyardorg/rustyard/blob/cab0220a44d0e65c2e014631a14ebc487e54a58f/docs/HOW-IT-WORKS.md#command-line) and [`crates/rustyard/src/cli.rs`](https://github.com/rustyardorg/rustyard/blob/cab0220a44d0e65c2e014631a14ebc487e54a58f/crates/rustyard/src/cli.rs#L43-L220):

```
rustyard search aegispq
rustyard install aegispq          # or: rustyard install aegispq --yes
rustyard list
rustyard update aegispq
rustyard uninstall aegispq
rustyard path --add               # add Rustyard's bin dir to PATH
```

- The desktop app exposes the same registry/search/install UI; `rustyard` with no subcommand opens the app.
- **Install behavior** ([`install/plan.rs`](https://github.com/rustyardorg/rustyard/blob/cab0220a44d0e65c2e014631a14ebc487e54a58f/crates/core/src/install/plan.rs), [`install/mod.rs`](https://github.com/rustyardorg/rustyard/blob/cab0220a44d0e65c2e014631a14ebc487e54a58f/crates/core/src/install/mod.rs), [`install/place.rs`](https://github.com/rustyardorg/rustyard/blob/cab0220a44d0e65c2e014631a14ebc487e54a58f/crates/core/src/install/place.rs)):
  - Download is staged privately, checksum-verified (publisher checksum file first, then GitHub asset digest, else unverified), extracted with traversal/symlink protection, placed atomically, and recorded in a receipt.
  - Linux `.tar.gz`: extracts and registers `aegispq`; GUI app gets a Rustyard-owned `.desktop` entry. Program binary is linked into the PATH bin directory.
  - macOS `.tar.gz`: finds `AegisPQ.app`, copies it to `~/Applications`, and launches with `open`.
  - Windows portable `.exe`: places it as `aegispq.exe` under the Rustyard apps directory and creates a Start Menu shortcut; no installer/admin step.
  - Windows `-setup.exe` would be classified `Installer` and opened for the user to finish outside Rustyard; the portable exe is preferred and is what the override/default selection picks. It is not managed automatically after that.
- **Locations** ([`HOW-IT-WORKS.md` — Where files go](https://github.com/rustyardorg/rustyard/blob/cab0220a44d0e65c2e014631a14ebc487e54a58f/docs/HOW-IT-WORKS.md#where-files-go)):

| | Windows | macOS | Linux |
| --- | --- | --- | --- |
| Programs on PATH | `%LOCALAPPDATA%\rustyard\bin` | `~/.local/bin` | `~/.local/bin` |
| Application files | `%LOCALAPPDATA%\rustyard\apps` | `~/Library/Application Support/rustyard/apps` | `~/.local/share/rustyard/apps` |
| App bundles | - | `~/Applications` | - |
| Receipts | `%LOCALAPPDATA%\rustyard\receipts` (shown as `.\rustyard\receipts`) | `./rustyard/receipts` | `./rustyard/receipts` |

`RUSTYARD_HOME` switches to portable layout; `rustyard path --add` or Settings → Add to PATH modifies PATH.

## 6. Concrete Checklist

### In the AegisPQ repository

- [ ] **Fix Windows asset resolution** in [`.github/workflows/release.yml`](https://github.com/RohitNale/aegispq/blob/f46f3f398f3abdacf4d6ae23324951fa3e197ada/.github/workflows/release.yml): rename portable/setup Windows outputs to include arch, e.g. `aegispq-<version>-x86_64.exe`, `aegispq-<version>-x86_64-setup.exe`, `aegispq-<version>-arm64.exe`, `aegispq-<version>-arm64-setup.exe`; update `$portableName`, `$setupBase` (and Inno `packaging/windows/installer.iss` output usage) and the release-body links. Keep the portable exe (Binary); `-setup.exe` is optional as a manual download. Alternatively leave names and add the `[install.windows]` override to the manifest.
- [ ] **Guarantee Verified build**: add an `actions/attest-build-provenance` step for every published artifact (tar.gz and portable exes at minimum; usually `subject-path: dist/*.tar.gz` + `dist/*.exe` with `--predicate-type` default SLSA) and grant `id-token: write` / `attestations: write` (plus existing `contents: write`). Current workflow has none.
- [ ] **Publish a real GitHub Release from the tag on `main`**: fix/re-run the failed Release run (the `macos-15-intel` job was cancelled, which skipped publish), or bump version/tag (for example `v0.1.1`) after updating `Cargo.toml` version; run via tag push or `workflow_dispatch` with `release_tag`. Confirm the Release is `draft: false`, not a prerelease, marked Latest, contains the three `.tar.gz` plus Windows `.exe` assets, and `SHA256SUMS.txt`.
- [ ] **Optional but recommended:** add an `aarch64-unknown-linux-gnu` build job so all six Rustyard CI targets have a file (Linux ARM64 otherwise reports `no release asset`, non-fatal).
- [ ] **Update [`rustyard/aegispq.toml`](https://github.com/RohitNale/aegispq/blob/f46f3f398f3abdacf4d6ae23324951fa3e197ada/rustyard/aegispq.toml)**: replace the stale comments with current facts (public repo, published Release required, `.exe`/`.tar.gz` naming, `SHA256SUMS.txt`); keep the valid fields; optionally add the `icon` URL; add `[install.windows]` only if Windows filenames are not fixed. This file is the source to copy into the Rustyard PR.
- [ ] **Update stale docs** in [`docs/04-reference/release-and-packaging.md`](./release-and-packaging.md): its matrix lists only 4 targets and says Windows `.zip`; the workflow has 5 targets and publishes portable `.exe` + `-setup.exe`. Update the `SHA256SUMS.txt` note (Rustyard accepts it; AegisPQ updater accepts both names). Update any other references to asset naming.
- [ ] **Keep `Cargo.lock` committed**, version in `Cargo.toml` consistent with the release tag, `LICENSE`/README present (already true). No `.rustyard.toml` needed.

### Outside the repository (or on GitHub)

- [ ] Push the workflow/version changes to `main`; verify the Release workflow succeeds end-to-end and the Release page shows assets + `SHA256SUMS.txt` (fix the Intel macOS runner/availability if it cancels again). Tag `v0.1.0` already exists at `f46f3f3` on `main`; if you change `Cargo.toml`, create/push a new matching tag and let Release run.
- [ ] Fork `rustyardorg/rustyard`, create a branch, add `registry/apps/aegispq.toml` with the final manifest content, and open a PR titled `feat(registry): add aegispq`.
- [ ] Fill both PR template sections/checkboxes; wait for the `Registry` and `New app check` comments (expect VirusTotal scan and provider/source checks as a new project); address any maintainer request and wait for approval/merge (`merge` label if requested). No Rust code in Rustyard is needed for this app-only PR.
- [ ] After merge, optionally add the "Listed on Rustyard" badge to AegisPQ README and check `https://rustyard.store/apps/aegispq/`.

### Not needed

- [ ] Making `RohitNale/aegispq` public (already public).
- [ ] Adding `aegispq` to `registry/incumbents.toml` (only needed if an `alternatives_to` entry is added).
- [ ] Adding a `.rustyard.toml` to the app repo (no such convention).
