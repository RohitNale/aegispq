"""Validation framework for canonical metadata and generated package manifests."""

from __future__ import annotations

import configparser
import json
import re
import shutil
import subprocess
import sys
import tomllib
import xml.etree.ElementTree as ET
from pathlib import Path
from typing import Any

from platforms import find_asset

HEX64_RE = re.compile(r"(?<![0-9a-fA-F])[0-9a-fA-F]{64}(?![0-9a-fA-F])")
SRI_SHA256 = re.compile(r"^sha256-[A-Za-z0-9+/]{43}=$")
VERSION_RE = re.compile(r"^[0-9]+\.[0-9]+\.[0-9]+$")


class ValidationError(ValueError):
    """Raised when a generated manifest fails structural or consistency checks."""


def _require(condition: bool, message: str) -> None:
    if not condition:
        raise ValidationError(message)


def _text(files: dict[str, bytes], path: str) -> str:
    if path not in files:
        raise ValidationError(f"missing generated file: {path}")
    return files[path].decode("utf-8")


def _validate_winget(files: dict[str, bytes], meta: dict[str, Any], config: dict[str, Any]) -> None:
    app = config["application"]
    identifier = app["winget_package_identifier"]
    locale = app["winget_locale"]
    version = meta["version"]
    version_text = _text(files, f"packaging/winget/{identifier}.yaml")
    locale_text = _text(files, f"packaging/winget/{identifier}.locale.{locale}.yaml")
    installer_text = _text(files, f"packaging/winget/{identifier}.installer.yaml")

    for label, text in (("version", version_text), ("locale", locale_text), ("installer", installer_text)):
        _require(f"PackageIdentifier: {identifier}" in text, f"winget {label}: wrong PackageIdentifier")
        _require(f"PackageVersion: {version}" in text, f"winget {label}: wrong PackageVersion")
        _require("ManifestVersion: 1.10.0" in text, f"winget {label}: wrong ManifestVersion")
    _require("ManifestType: version" in version_text, "winget version: missing ManifestType")
    _require("ManifestType: defaultLocale" in locale_text, "winget locale: missing ManifestType")
    _require("ManifestType: installer" in installer_text, "winget installer: missing ManifestType")
    _require(f"PackageLocale: {locale}" in locale_text, "winget locale: wrong PackageLocale")
    _require(f"Publisher: {app['publisher']}" in locale_text, "winget locale: wrong Publisher")
    _require(f"License: {app['license']}" in locale_text, "winget locale: wrong License")
    _require(meta["release_url"] in locale_text, "winget locale: missing release notes URL")
    _require(f"PublisherUrl: {meta['repository_url']}" in locale_text, "winget locale: wrong PublisherUrl")

    architectures = re.findall(r"^\s+- Architecture: (\S+)$", installer_text, re.MULTILINE)
    _require(architectures == ["x64", "arm64"], f"winget installer: architectures must be x64, arm64; got {architectures}")
    urls = re.findall(r"^\s+InstallerUrl: (\S+)$", installer_text, re.MULTILINE)
    hashes = re.findall(r"^\s+InstallerSha256: ([0-9A-F]{64})$", installer_text, re.MULTILINE)
    expected_assets = [
        find_asset(meta, "windows", "x86_64", "installer", "inno"),
        find_asset(meta, "windows", "arm64", "installer", "inno"),
    ]
    _require(urls == [asset["download_url"] for asset in expected_assets], "winget installer: URLs do not match release metadata")
    _require(hashes == [asset["sha256"].upper() for asset in expected_assets], "winget installer: SHA-256 values do not match release metadata")
    _require(installer_text.count("InstallerType: inno") == 2, "winget installer: InstallerType must be inno for both architectures")
    _require(installer_text.count("Scope: user") == 2, "winget installer: Scope must be user")
    _require(installer_text.count("/VERYSILENT") >= 2, "winget installer: missing verified Inno silent switch")
    _require(installer_text.count("UpgradeBehavior: install") == 2, "winget installer: missing UpgradeBehavior")
    _require(installer_text.count(f"{{{app['inno_app_id']}}}_is1") >= 2, "winget installer: missing Inno ProductCode")


def _validate_scoop(files: dict[str, bytes], meta: dict[str, Any], config: dict[str, Any]) -> None:
    app = config["application"]
    path = f"packaging/scoop/{app['scoop_manifest']}.json"
    manifest = json.loads(_text(files, path))
    _require(manifest.get("version") == meta["version"], "scoop: version mismatch")
    _require(manifest.get("license") == app["license"], "scoop: license mismatch")
    _require(manifest.get("homepage") == meta["repository_url"], "scoop: homepage mismatch")
    arch = manifest.get("architecture", {})
    _require(set(arch) == {"64bit", "arm64"}, f"scoop: architectures must be 64bit and arm64, got {sorted(arch)}")
    for key, asset_arch in (("64bit", "x86_64"), ("arm64", "arm64")):
        asset = find_asset(meta, "windows", asset_arch, "portable-executable")
        entry = arch[key]
        _require(entry.get("url") == asset["download_url"], f"scoop {key}: URL mismatch")
        _require(entry.get("hash") == asset["sha256"], f"scoop {key}: hash mismatch")
        _require(entry.get("bin") == [[asset["name"], app["binary"]]], f"scoop {key}: bin alias must map to {app['binary']}")
        _require(isinstance(entry.get("shortcuts"), list) and entry["shortcuts"], f"scoop {key}: missing shortcut")
    autoupdate = manifest.get("autoupdate", {}).get("architecture", {})
    _require(set(autoupdate) == {"64bit", "arm64"}, "scoop: autoupdate architectures mismatch")
    for key, asset_arch in (("64bit", "x86_64"), ("arm64", "arm64")):
        url = autoupdate[key].get("url", "")
        _require(url.endswith(f"aegispq-$version-{asset_arch}.exe"), f"scoop {key}: autoupdate URL mismatch")
        hash_cfg = autoupdate[key].get("hash", {})
        _require(hash_cfg.get("url") == f"{meta['repository_url']}/releases/download/v$version/SHA256SUMS.txt", f"scoop {key}: autoupdate checksum URL mismatch")
        _require("aegispq-$version-" in hash_cfg.get("regex", ""), f"scoop {key}: autoupdate checksum regex mismatch")
        _require(
            autoupdate[key].get("bin") == [[f"aegispq-$version-{asset_arch}.exe", app["binary"]]],
            f"scoop {key}: autoupdate bin must track the versioned executable",
        )
        _require(
            autoupdate[key].get("shortcuts") == [[f"aegispq-$version-{asset_arch}.exe", app["name"]]],
            f"scoop {key}: autoupdate shortcut must track the versioned executable",
        )
    checkver = manifest.get("checkver", {})
    _require(checkver.get("github") == meta["repository_url"], "scoop: checkver github source must be the repository root")


def _validate_chocolatey(files: dict[str, bytes], meta: dict[str, Any], config: dict[str, Any]) -> None:
    app = config["application"]
    pkg = app["chocolatey_package"]
    nuspec_text = _text(files, f"packaging/chocolatey/{pkg}.nuspec")
    root = ET.fromstring(nuspec_text)
    ns = {"n": "http://schemas.microsoft.com/packaging/2015/06/nuspec.xsd"}
    metadata = root.find("n:metadata", ns)
    _require(metadata is not None, "chocolatey: nuspec metadata missing")
    fields = {child.tag.split("}")[-1]: (child.text or "") for child in metadata}
    _require(fields.get("id") == pkg, "chocolatey: wrong package id")
    _require(fields.get("version") == meta["version"], "chocolatey: version mismatch")
    _require(fields.get("authors") == app["author"], "chocolatey: authors mismatch")
    _require(fields.get("licenseUrl") == config["repository"]["license_url"], "chocolatey: licenseUrl mismatch")
    _require(fields.get("projectUrl") == meta["repository_url"], "chocolatey: projectUrl mismatch")
    _require(fields.get("requireLicenseAcceptance") == "false", "chocolatey: must not require license acceptance")
    files_node = root.find("n:files", ns)
    _require(files_node is not None and any((item.get("src") or "").startswith("tools") for item in files_node), "chocolatey: tools not packaged")

    install_text = _text(files, "packaging/chocolatey/tools/chocolateyInstall.ps1")
    x64 = find_asset(meta, "windows", "x86_64", "installer", "inno")
    arm64 = find_asset(meta, "windows", "arm64", "installer", "inno")
    for asset in (x64, arm64):
        _require(asset["download_url"] in install_text, f"chocolatey install: missing URL for {asset['name']}")
        _require(asset["sha256"] in install_text, f"chocolatey install: missing SHA-256 for {asset['name']}")
    _require("Install-ChocolateyPackage" in install_text, "chocolatey install: must use Install-ChocolateyPackage")
    _require("checksumType   = 'sha256'" in install_text, "chocolatey install: checksumType must be sha256")
    _require("ARM64" in install_text and "PROCESSOR_ARCHITEW6432" in install_text, "chocolatey install: ARM64 detection missing")
    _require("/VERYSILENT" in install_text, "chocolatey install: silent switch missing")
    _require("fileType       = 'exe'" in install_text, "chocolatey install: installer type must be exe")
    uninstall_text = _text(files, "packaging/chocolatey/tools/chocolateyUninstall.ps1")
    _require("Uninstall-ChocolateyPackage" in uninstall_text, "chocolatey uninstall: must use Uninstall-ChocolateyPackage")
    _require("unins000.exe" in uninstall_text, "chocolatey uninstall: Inno uninstaller lookup missing")
    _require("Remove-Item" not in uninstall_text, "chocolatey uninstall: must not delete user data")
    _require("HKLM:" in uninstall_text and "HKCU:" in uninstall_text, "chocolatey uninstall: must check machine and user uninstall hives")
    _require("$Matches[1]" in uninstall_text, "chocolatey uninstall: must parse quoted UninstallString executable path")


def _validate_homebrew(files: dict[str, bytes], meta: dict[str, Any], config: dict[str, Any]) -> None:
    app = config["application"]
    cask = _text(files, f"packaging/homebrew/{app['homebrew_cask']}.rb")
    _require(f'cask "{app["homebrew_cask"]}" do' in cask, "homebrew: wrong cask token")
    _require(f'version "{meta["version"]}"' in cask, "homebrew: version mismatch")
    _require(f'app "{app["macos_app_bundle"]}"' in cask, "homebrew: wrong app bundle")
    _require(f'homepage "{meta["repository_url"]}"' in cask, "homebrew: wrong homepage")
    _require("livecheck do" in cask and "strategy :github_latest" in cask, "homebrew: missing livecheck")
    _require("caveats" in cask and "not currently code-signed or notarized" in cask, "homebrew: missing unsigned-app caveat")
    _require("spctl" not in cask and "xattr" not in cask, "homebrew: must not disable Gatekeeper")
    _require('arch arm: "aarch64", intel: "x86_64"' in cask, "homebrew: arch stanza mismatch")
    arm = find_asset(meta, "macos", "arm64")
    intel = find_asset(meta, "macos", "x86_64")
    _require(f'arm:   "{arm["sha256"]}"' in cask and f'intel: "{intel["sha256"]}"' in cask, "homebrew: architecture SHA-256 mismatch")
    _require("aegispq-#{version}-#{arch}-apple-darwin.tar.gz" in cask, "homebrew: archive URL template mismatch")


def _validate_flathub(files: dict[str, bytes], meta: dict[str, Any], config: dict[str, Any], repo_root: Path) -> None:
    app = config["application"]
    app_id = app["flathub_app_id"]
    manifest = _text(files, f"packaging/flathub/{app_id}.yml")
    _require(f"app-id: {app_id}" in manifest, "flathub: wrong app-id")
    _require("runtime: org.freedesktop.Platform" in manifest, "flathub: missing runtime")
    _require("runtime-version: '26.08'" in manifest, "flathub: runtime must be pinned to 26.08")
    _require("org.freedesktop.Sdk.Extension.rust-stable" in manifest, "flathub: rust-stable SDK extension missing")
    _require(f"command: {app['binary']}" in manifest, "flathub: wrong command")
    _require(f"tag: {meta['tag']}" in manifest and f"commit: {meta['tag_commit']}" in manifest, "flathub: git source tag/commit must match release")
    _require("CARGO_NET_OFFLINE: 'true'" in manifest and "cargo build --release --locked --offline" in manifest, "flathub: offline cargo build missing")
    _require("CARGO_HOME: /run/build/" in manifest, "flathub: CARGO_HOME must point at vendored config")
    _require("--filesystem=home" not in manifest and "--filesystem=host" not in manifest, "flathub: excessive filesystem permission")
    _require("--filesystem=~/.ssh" in manifest, "flathub: ~/.ssh access required for key management")
    _require("--share=network" in manifest, "flathub: network permission needed for user-initiated checks")
    _require("--socket=wayland" in manifest and "--socket=fallback-x11" in manifest, "flathub: Wayland/X11 sockets missing")
    _require("--device=dri" in manifest, "flathub: GPU device permission missing")
    _require("--talk-name=org.freedesktop.secrets" in manifest, "flathub: secret service talk-name missing")

    cargo_sources = json.loads(_text(files, "packaging/flathub/cargo-sources.json"))
    lock = tomllib.loads((repo_root / "Cargo.lock").read_text(encoding="utf-8"))
    expected_crates: dict[str, str] = {}
    for package in lock.get("package", []):
        if package.get("source"):
            expected_crates[f"{package['name']}-{package['version']}"] = package["checksum"]
    seen_archives: dict[str, str] = {}
    checksum_files: set[str] = set()
    config_found = False
    for source in cargo_sources:
        if source.get("type") == "archive":
            key = source["dest"].split("/")[-1]
            _require(key in expected_crates, f"flathub: unexpected vendored crate {key}")
            _require(source.get("sha256") == expected_crates[key], f"flathub: checksum mismatch for crate {key}")
            _require(source.get("url") == f"https://static.crates.io/crates/{source['url'].split('/')[-2]}/{key}.crate", f"flathub: unexpected crate URL for {key}")
            seen_archives[key] = source["sha256"]
        elif source.get("type") == "inline":
            if source.get("dest-filename") == ".cargo-checksum.json":
                key = source["dest"].split("/")[-1]
                payload = json.loads(source["contents"])
                _require(payload.get("package") == expected_crates.get(key), f"flathub: inline checksum mismatch for {key}")
                checksum_files.add(key)
            elif source.get("dest-filename") == "config":
                _require("replace-with" in source["contents"] and "crates-io" in source["contents"], "flathub: cargo config source replacement missing")
                _require('directory = "cargo/vendor"' in source["contents"], "flathub: cargo vendor directory mismatch")
                config_found = True
        else:
            raise ValidationError(f"flathub: unexpected cargo source type {source.get('type')}")
    _require(set(seen_archives) == set(expected_crates), "flathub: cargo-sources.json does not cover every Cargo.lock crate")
    _require(checksum_files == set(expected_crates), "flathub: missing .cargo-checksum.json entries")
    _require(config_found, "flathub: cargo config inline source missing")

    desktop_text = _text(files, f"packaging/flathub/{app_id}.desktop")
    desktop = configparser.ConfigParser(interpolation=None)
    desktop.read_string(desktop_text)
    _require(desktop.get("Desktop Entry", "Exec") == app["binary"], "flathub: desktop Exec mismatch")
    _require(desktop.get("Desktop Entry", "Icon") == app_id, "flathub: desktop Icon mismatch")
    _require(desktop.get("Desktop Entry", "Type") == "Application", "flathub: desktop Type mismatch")

    metainfo_text = _text(files, f"packaging/flathub/{app_id}.metainfo.xml")
    component = ET.fromstring(metainfo_text)
    _require(component.get("type") == "desktop-application", "flathub: metainfo component type mismatch")
    _require(component.findtext("id") == app_id, "flathub: metainfo id mismatch")
    _require(component.findtext("project_license") == app["license"], "flathub: metainfo license mismatch")
    _require(component.findtext("launchable") == f"{app_id}.desktop", "flathub: metainfo launchable mismatch")
    release = component.find("releases/release")
    _require(release is not None and release.get("version") == meta["version"], "flathub: metainfo release version mismatch")
    _require(release.findtext("url") == meta["release_url"], "flathub: metainfo release URL mismatch")
    _require(component.find("url[@type='details']") is None, "flathub: metainfo uses unsupported details URL type")

    icon = files.get(f"packaging/flathub/{app_id}.png")
    _require(icon is not None and icon.startswith(b"\x89PNG\r\n\x1a\n"), "flathub: icon must be a PNG")
    _require(icon == (repo_root / app["linux_icon_path"]).read_bytes(), "flathub: icon must match repository logo.png")

    flathub_json = json.loads(_text(files, "packaging/flathub/flathub.json"))
    _require(flathub_json.get("only-arches") == ["x86_64"], "flathub: only x86_64 is supported")
    _require("aarch64" not in json.dumps(flathub_json), "flathub: must not advertise unsupported architectures")


def _validate_aur(files: dict[str, bytes], meta: dict[str, Any], config: dict[str, Any]) -> None:
    app = config["application"]
    pkg = app["aur_package"]
    asset = find_asset(meta, "linux", "x86_64", "archive")
    pkgbuild = _text(files, "packaging/aur/PKGBUILD")
    srcinfo = _text(files, "packaging/aur/.SRCINFO")
    _require(f"pkgname={pkg}" in pkgbuild, "aur: wrong pkgname")
    _require(f"pkgver={meta['version']}" in pkgbuild, "aur: version mismatch")
    _require("arch=('x86_64')" in pkgbuild, "aur: arch must be x86_64 only")
    _require(f"sha256sums=('{asset['sha256']}')" in pkgbuild, "aur: checksum mismatch")
    _require(f'url="{meta["repository_url"]}"' in pkgbuild, "aur: repository URL mismatch")
    _require(
        'source=("aegispq-${pkgver}-x86_64-unknown-linux-gnu.tar.gz::${url}/releases/download/v${pkgver}/aegispq-${pkgver}-x86_64-unknown-linux-gnu.tar.gz")' in pkgbuild,
        "aur: source URL template mismatch",
    )
    _require("/usr/local" not in pkgbuild, "aur: must not install into /usr/local")
    _require("LICENSE" in pkgbuild and "README.md" in pkgbuild, "aur: must install license and documentation")
    _require("aarch64" not in pkgbuild and "linux-arm64" not in pkgbuild, "aur: must not advertise Linux ARM64")
    _require(f"pkgbase = {pkg}" in srcinfo and f"pkgname = {pkg}" in srcinfo, "aur: .SRCINFO pkgname mismatch")
    _require(f"\tpkgver = {meta['version']}" in srcinfo, "aur: .SRCINFO version mismatch")
    _require("\tarch = x86_64" in srcinfo, "aur: .SRCINFO arch mismatch")
    _require(f"\tsha256sums = {asset['sha256']}" in srcinfo, "aur: .SRCINFO checksum mismatch")
    _require(f"\tsource = {asset['name']}::{asset['download_url']}" in srcinfo, "aur: .SRCINFO source mismatch")


def _validate_nix(files: dict[str, bytes], meta: dict[str, Any], config: dict[str, Any], repo_root: Path) -> None:
    app = config["application"]
    text = _text(files, "packaging/nix/default.nix")
    _require(f'pname = "{app["nix_package"]}"' in text, "nix: wrong pname")
    _require(f'version = "{meta["version"]}"' in text, "nix: version mismatch")
    _require("rustPlatform.buildRustPackage" in text, "nix: must use rustPlatform.buildRustPackage")
    _require(f'url = "{meta["repository_url"]}/archive/refs/tags/v${{version}}.tar.gz"' in text, "nix: source URL mismatch")
    match = re.search(r'hash = "([^"]+)"', text)
    _require(match is not None and SRI_SHA256.match(match.group(1)), "nix: source hash must be SRI sha256")
    _require("cargoLock = {" in text and "lockFile = ./Cargo.lock;" in text, "nix: must use committed Cargo.lock via cargoLock")
    _require("cargoHash" not in text, "nix: must not include a guessed cargoHash")
    for dep in ("dbus", "libxkbcommon", "wayland", "libxcb", "vulkan-loader", "alsa-lib", "fontconfig", "pkg-config", "clang"):
        _require(dep in text, f"nix: missing build dependency {dep}")
    _require("lib.licenses.mit" in text, "nix: license metadata mismatch")
    _require('platforms = [ "x86_64-linux" ]' in text, "nix: platform metadata must be x86_64-linux only")
    _require("meta" in text and "mainProgram" in text, "nix: meta missing")
    lock_bytes = files.get("packaging/nix/Cargo.lock")
    _require(lock_bytes == (repo_root / "Cargo.lock").read_bytes(), "nix: packaging/nix/Cargo.lock differs from Cargo.lock")
    for name in (f"{app['flathub_app_id']}.desktop", f"{app['flathub_app_id']}.metainfo.xml"):
        _require(f"packaging/nix/{name}" in files, f"nix: missing desktop integration file {name}")


def _validate_rustyard(files: dict[str, bytes], meta: dict[str, Any], config: dict[str, Any]) -> None:
    app = config["application"]
    text = _text(files, f"rustyard/{app['rustyard_id']}.toml")
    parsed = tomllib.loads(text)
    _require(parsed.get("id") == app["rustyard_id"], "rustyard: wrong id")
    _require(parsed.get("name") == app["name"], "rustyard: wrong name")
    _require(parsed.get("repository") == meta["repository_url"], "rustyard: wrong repository")
    _require(parsed.get("gui") is True, "rustyard: gui must be true")
    _require(parsed.get("binaries") == [app["binary"]], "rustyard: binaries mismatch")
    keywords = parsed.get("keywords", [])
    _require(2 <= len(keywords) <= 12, "rustyard: keyword count invalid")
    _require(all(2 <= len(word) <= 32 for word in keywords), "rustyard: keyword length invalid")
    _require("aarch64-unknown-linux" not in text and "linux-arm64" not in text, "rustyard: must not advertise Linux ARM64")
    _require("no Linux ARM64 asset" in text, "rustyard: must document missing Linux ARM64 asset")
    _require("aegispq-<version>-x86_64.exe" in text, "rustyard: must document portable Windows asset")
    _require("SHA256SUMS.txt" in text, "rustyard: must document checksum file")


def validate_generated(
    files: dict[str, bytes],
    meta: dict[str, Any],
    config: dict[str, Any],
    repo_root: str | Path,
    *,
    require_all_known_hashes: bool = True,
) -> None:
    root = Path(repo_root)
    expected_files = set(files)
    for required_prefix in ("packaging/winget/", "packaging/scoop/", "packaging/chocolatey/", "packaging/homebrew/", "packaging/flathub/", "packaging/aur/", "packaging/nix/", "rustyard/"):
        _require(any(path.startswith(required_prefix) for path in expected_files), f"missing output group {required_prefix}")

    _validate_winget(files, meta, config)
    _validate_scoop(files, meta, config)
    _validate_chocolatey(files, meta, config)
    _validate_homebrew(files, meta, config)
    _validate_flathub(files, meta, config, root)
    _validate_aur(files, meta, config)
    _validate_nix(files, meta, config, root)
    _validate_rustyard(files, meta, config)

    if require_all_known_hashes:
        known_hashes = {asset["sha256"] for asset in meta["assets"]}
        known_hashes.add(meta["source"]["sha256"])
        known_hashes.add(meta["checksums"]["sha256"])
        lock = tomllib.loads((root / "Cargo.lock").read_text(encoding="utf-8"))
        for package in lock.get("package", []):
            checksum = package.get("checksum")
            if checksum:
                known_hashes.add(checksum)
        for path, content in files.items():
            if path.endswith("Cargo.lock") or not (path.endswith((".yaml", ".json", ".ps1", ".nuspec", ".rb", ".yml", ".desktop", ".xml", ".nix", ".toml", "PKGBUILD", ".SRCINFO"))):
                continue
            if path.endswith("cargo-sources.json"):
                continue
            text = content.decode("utf-8")
            for found in HEX64_RE.findall(text):
                lowered = found.lower()
                _require(lowered in known_hashes, f"{path}: contains unknown SHA-256 {found}")

    # Reject references to unsupported Linux ARM64 artifacts anywhere in generated output.
    version = meta["version"]
    banned = [f"aegispq-{version}-arm64-unknown-linux", f"aegispq-{version}-aarch64-unknown-linux", "aarch64-unknown-linux-gnu", "linux-arm64"]
    for path, content in files.items():
        if path.endswith("cargo-sources.json"):
            continue
        text = content.decode("utf-8", errors="ignore")
        for token in banned:
            if path.endswith("rustyard/aegispq.toml") and token == "linux-arm64":
                # Comment explicitly says "no Linux ARM64 asset" / "no Linux ARM64 target".
                continue
            _require(token not in text, f"{path}: references unsupported architecture token {token!r}")

    # Every release binary asset must be referenced by at least one manifest.
    all_text = "\n".join(
        content.decode("utf-8", errors="ignore") for path, content in files.items() if not path.endswith("cargo-sources.json")
    )
    for asset in meta["assets"]:
        name_variants = [
            asset["download_url"],
            asset["name"],
            asset["name"].replace(meta["version"], "#{version}"),
            asset["name"].replace(meta["version"], "<version>"),
        ]
        _require(any(token in all_text for token in name_variants), f"release asset {asset['name']} is not referenced by any manifest")


def validate_directory(
    directory: str | Path,
    files: dict[str, bytes],
    meta: dict[str, Any],
    config: dict[str, Any],
    repo_root: str | Path,
) -> None:
    root = Path(directory)
    for relative, expected in files.items():
        path = root / relative
        _require(path.is_file(), f"generated file missing on disk: {relative}")
        _require(path.read_bytes() == expected, f"generated file differs from deterministic render: {relative}")
    validate_generated(files, meta, config, repo_root)


def external_validators(directory: str | Path) -> list[dict[str, str]]:
    root = Path(directory)
    results: list[dict[str, str]] = []

    def run(tool: str, target: str, command: list[str], cwd: Path | None = None) -> None:
        if shutil.which(command[0]) is None:
            results.append({"tool": tool, "target": target, "status": "skipped", "detail": f"{command[0]} not installed"})
            return
        try:
            completed = subprocess.run(
                command,
                cwd=str(cwd or root),
                capture_output=True,
                text=True,
                timeout=180,
                encoding="utf-8",
                errors="replace",
            )
        except (OSError, subprocess.TimeoutExpired) as exc:
            results.append({"tool": tool, "target": target, "status": "failed", "detail": str(exc)})
            return
        output = (completed.stdout or "") + (completed.stderr or "")
        detail = " ".join(output.strip().split())[:500]
        results.append(
            {
                "tool": tool,
                "target": target,
                "status": "passed" if completed.returncode == 0 else "failed",
                "detail": detail or f"exit code {completed.returncode}",
            }
        )

    winget_dir = root / "packaging" / "winget"
    if winget_dir.is_dir():
        if shutil.which("winget"):
            run("winget", "packaging/winget", ["winget", "validate", "--manifest", str(winget_dir), "--disable-interactivity"])
        else:
            results.append({"tool": "winget", "target": "packaging/winget", "status": "skipped", "detail": "winget not installed"})

    pkgbuild = root / "packaging" / "aur" / "PKGBUILD"
    if pkgbuild.is_file():
        run("bash", "packaging/aur/PKGBUILD", ["bash", "-n", "PKGBUILD"], cwd=pkgbuild.parent)
    cask = root / "packaging" / "homebrew" / "aegispq.rb"
    if cask.is_file():
        run("ruby", "packaging/homebrew/aegispq.rb", ["ruby", "-c", str(cask)])
    for script in sorted((root / "packaging" / "chocolatey" / "tools").glob("*.ps1")):
        if shutil.which("pwsh"):
            parse_cmd = (
                "$errors=$null;$tokens=$null;"
                f"[void][System.Management.Automation.Language.Parser]::ParseFile('{script.as_posix()}',[ref]$tokens,[ref]$errors);"
                "if($errors.Count -gt 0){$errors | ForEach-Object { Write-Error $_.Message }; exit 1}"
            )
            run("pwsh", script.name, ["pwsh", "-NoProfile", "-NonInteractive", "-Command", parse_cmd])
        else:
            results.append({"tool": "pwsh", "target": script.name, "status": "skipped", "detail": "pwsh not installed"})
    nix_file = root / "packaging" / "nix" / "default.nix"
    if nix_file.is_file():
        run("nix-instantiate", "packaging/nix/default.nix", ["nix-instantiate", "--parse", str(nix_file)])
    if shutil.which("flatpak-builder") is None:
        results.append({"tool": "flatpak-builder", "target": "packaging/flathub", "status": "skipped", "detail": "flatpak-builder not installed"})
    if shutil.which("makepkg") is None:
        results.append({"tool": "makepkg", "target": "packaging/aur", "status": "skipped", "detail": "makepkg not installed"})
    return results


def main(argv: list[str] | None = None) -> int:
    import argparse

    parser = argparse.ArgumentParser(description="Validate AegisPQ package manifests")
    parser.add_argument("--release", required=True, help="canonical release metadata JSON")
    parser.add_argument("--config", default="packaging/config.json")
    parser.add_argument("--root", default=".")
    parser.add_argument("--external", action="store_true")
    parser.add_argument("--json", action="store_true")
    args = parser.parse_args(argv)

    sys.path.insert(0, str(Path(__file__).resolve().parent))
    from platforms import load_config
    from renderers import render_all

    config = load_config(args.config)
    metadata = json.loads(Path(args.release).read_text(encoding="utf-8"))
    root = Path(args.root).resolve()
    files = render_all(metadata, config, root)
    try:
        validate_directory(root, files, metadata, config, root)
    except ValidationError as exc:
        if args.json:
            print(json.dumps({"status": "failed", "error": str(exc)}, indent=2))
        else:
            print(f"validation failed: {exc}", file=sys.stderr)
        return 1
    results = external_validators(root) if args.external else []
    failed = [result for result in results if result["status"] == "failed"]
    payload = {"status": "failed" if failed else "passed", "files": sorted(files), "external": results}
    if args.json:
        print(json.dumps(payload, indent=2))
    else:
        print(f"validated {len(files)} generated files")
        for result in results:
            print(f"  {result['tool']}: {result['status']} ({result['detail']})")
    return 1 if failed else 0


if __name__ == "__main__":
    raise SystemExit(main())
