"""Deterministic manifest renderers for all supported package ecosystems."""

from __future__ import annotations

import base64
import json
import tomllib
from pathlib import Path
from typing import Any
from xml.sax.saxutils import escape as xml_escape

from platforms import find_asset

WINGET_MANIFEST_VERSION = "1.10.0"
INNO_SILENT = "/VERYSILENT /SUPPRESSMSGBOXES /NORESTART /SP-"
INNO_SILENT_PROGRESS = "/SILENT /SUPPRESSMSGBOXES /NORESTART /SP-"
SCHEMA_BASE = "https://aka.ms/winget-manifest"


def _text(value: str) -> bytes:
    return (value.rstrip("\n") + "\n").encode("utf-8")


def _yaml_scalar(value: Any) -> str:
    if isinstance(value, bool):
        return "true" if value else "false"
    if isinstance(value, (int, float)):
        return str(value)
    text = str(value)
    if text == "" or any(ch in text for ch in ":#{}[],&*?|-<>=!%@`\"'\\") or text != text.strip():
        return json.dumps(text, ensure_ascii=False)
    return text


def _json_bytes(value: Any) -> bytes:
    return (json.dumps(value, indent=4, ensure_ascii=False) + "\n").encode("utf-8")


def render_winget(meta: dict[str, Any], config: dict[str, Any]) -> dict[str, bytes]:
    app = config["application"]
    version = meta["version"]
    tag = meta["tag"]
    repo = meta["repository_url"]
    identifier = app["winget_package_identifier"]
    locale = app["winget_locale"]
    description_long = (
        f"{app['name']} is an offline, 100% Rust desktop application for auditing SSH keys against "
        "post-quantum risk, generating hybrid ML-DSA + Ed25519/P-384 keys, managing ~/.ssh/config hosts, "
        "and storing secrets in a local Argon2id + XChaCha20-Poly1305 vault. No telemetry or accounts."
    )

    version_manifest = "\n".join(
        [
            f"# yaml-language-server: $schema={SCHEMA_BASE}.version.{WINGET_MANIFEST_VERSION}.schema.json",
            f"PackageIdentifier: {identifier}",
            f"PackageVersion: {version}",
            f"DefaultLocale: {locale}",
            "ManifestType: version",
            f"ManifestVersion: {WINGET_MANIFEST_VERSION}",
        ]
    )

    locale_manifest = "\n".join(
        [
            f"# yaml-language-server: $schema={SCHEMA_BASE}.defaultLocale.{WINGET_MANIFEST_VERSION}.schema.json",
            f"PackageIdentifier: {identifier}",
            f"PackageVersion: {version}",
            f"PackageLocale: {locale}",
            f"Publisher: {app['publisher']}",
            f"PublisherUrl: {repo}",
            f"PublisherSupportUrl: {repo}/issues",
            f"Author: {app['author']}",
            f"PackageName: {app['name']}",
            f"PackageUrl: {repo}",
            f"License: {app['license']}",
            f"LicenseUrl: {config['repository']['license_url']}",
            f"Copyright: {app['copyright']}",
            f"ShortDescription: {_yaml_scalar(app['short_description'])}",
            f"Description: {_yaml_scalar(description_long)}",
            "Tags:",
            *[f"  - {_yaml_scalar(tag_value)}" for tag_value in [*app["keywords"], "rust"]],
            f"ReleaseNotesUrl: {meta['release_url']}",
            "ManifestType: defaultLocale",
            f"ManifestVersion: {WINGET_MANIFEST_VERSION}",
        ]
    )

    lines = [
        f"# yaml-language-server: $schema={SCHEMA_BASE}.installer.{WINGET_MANIFEST_VERSION}.schema.json",
        f"PackageIdentifier: {identifier}",
        f"PackageVersion: {version}",
        "MinimumOSVersion: 10.0.17763.0",
        "Installers:",
    ]
    for arch, winget_arch in (("x86_64", "x64"), ("arm64", "arm64")):
        asset = find_asset(meta, "windows", arch, "installer", "inno")
        lines.extend(
            [
                f"  - Architecture: {winget_arch}",
                f"    InstallerUrl: {asset['download_url']}",
                f"    InstallerSha256: {asset['sha256'].upper()}",
                "    InstallerType: inno",
                "    Scope: user",
                "    InstallerSwitches:",
                f"      Silent: {INNO_SILENT}",
                f"      SilentWithProgress: {INNO_SILENT_PROGRESS}",
                "    UpgradeBehavior: install",
                f"    ProductCode: '{{{app['inno_app_id']}}}_is1'",
                "    AppsAndFeaturesEntries:",
                f"      - DisplayName: {app['name']}",
                f"        DisplayVersion: {version}",
                f"        Publisher: {app['name']}",
                f"        ProductCode: '{{{app['inno_app_id']}}}_is1'",
            ]
        )
    lines.extend(["ManifestType: installer", f"ManifestVersion: {WINGET_MANIFEST_VERSION}"])
    return {
        f"packaging/winget/{identifier}.yaml": _text(version_manifest),
        f"packaging/winget/{identifier}.locale.{locale}.yaml": _text(locale_manifest),
        f"packaging/winget/{identifier}.installer.yaml": _text("\n".join(lines)),
    }


def render_scoop(meta: dict[str, Any], config: dict[str, Any]) -> dict[str, bytes]:
    app = config["application"]
    repo = meta["repository_url"]
    base = f"{repo}/releases/download/v$version"
    version = meta["version"]
    arch_block: dict[str, Any] = {}
    autoupdate_arch: dict[str, Any] = {}
    for arch_key, asset_arch in (("64bit", "x86_64"), ("arm64", "arm64")):
        asset = find_asset(meta, "windows", asset_arch, "portable-executable")
        filename = asset["name"]
        arch_block[arch_key] = {
            "url": asset["download_url"],
            "hash": asset["sha256"],
            "bin": [[filename, app["binary"]]],
            "shortcuts": [[filename, app["name"]]],
        }
        autoupdate_arch[arch_key] = {
            "url": f"{base}/aegispq-$version-{asset_arch}.exe",
            "hash": {
                "url": f"{base}/SHA256SUMS.txt",
                "regex": rf"([a-fA-F0-9]{{64}})\s+\*?aegispq-$version-{asset_arch}\.exe",
            },
            "bin": [[f"aegispq-$version-{asset_arch}.exe", app["binary"]]],
            "shortcuts": [[f"aegispq-$version-{asset_arch}.exe", app["name"]]],
        }
    manifest = {
        "version": version,
        "description": app["short_description"],
        "homepage": repo,
        "license": app["license"],
        "architecture": arch_block,
        "checkver": {
            "github": repo,
            "regex": r"v([\d.]+)",
        },
        "autoupdate": {"architecture": autoupdate_arch},
    }
    return {f"packaging/scoop/{app['scoop_manifest']}.json": _json_bytes(manifest)}


def render_chocolatey(meta: dict[str, Any], config: dict[str, Any]) -> dict[str, bytes]:
    app = config["application"]
    version = meta["version"]
    repo = meta["repository_url"]
    pkg = app["chocolatey_package"]
    x64 = find_asset(meta, "windows", "x86_64", "installer", "inno")
    arm64 = find_asset(meta, "windows", "arm64", "installer", "inno")
    nuspec = f"""<?xml version="1.0" encoding="utf-8"?>
<package xmlns="http://schemas.microsoft.com/packaging/2015/06/nuspec.xsd">
  <metadata>
    <id>{xml_escape(pkg)}</id>
    <version>{xml_escape(version)}</version>
    <title>{xml_escape(app["name"])}</title>
    <authors>{xml_escape(app["author"])}</authors>
    <owners>{xml_escape(app["publisher"])}</owners>
    <projectUrl>{xml_escape(repo)}</projectUrl>
    <packageSourceUrl>{xml_escape(repo)}/tree/main/packaging/chocolatey</packageSourceUrl>
    <docsUrl>{xml_escape(repo)}/blob/main/docs/01-getting-started/installation.md</docsUrl>
    <projectSourceUrl>{xml_escape(repo)}</projectSourceUrl>
    <bugTrackerUrl>{xml_escape(repo)}/issues</bugTrackerUrl>
    <licenseUrl>{xml_escape(config["repository"]["license_url"])}</licenseUrl>
    <requireLicenseAcceptance>false</requireLicenseAcceptance>
    <summary>{xml_escape(app["short_description"])}</summary>
    <description>{xml_escape(app["description"])}</description>
    <releaseNotes>{xml_escape(meta["release_url"])}</releaseNotes>
    <tags>ssh post-quantum mldsa security vault</tags>
  </metadata>
  <files>
    <file src="tools\\**" target="tools" />
  </files>
</package>
"""
    install_ps1 = f"""$ErrorActionPreference = 'Stop'

$packageName = '{pkg}'
$toolsDir = Split-Path -Parent $MyInvocation.MyCommand.Definition
$version = '{version}'

$url64 = '{x64["download_url"]}'
$checksum64 = '{x64["sha256"]}'
$urlArm64 = '{arm64["download_url"]}'
$checksumArm64 = '{arm64["sha256"]}'

$isArm64 = ($env:PROCESSOR_ARCHITECTURE -eq 'ARM64') -or ($env:PROCESSOR_ARCHITEW6432 -eq 'ARM64')
if ($isArm64) {{
  $url = $urlArm64
  $checksum = $checksumArm64
}} else {{
  $url = $url64
  $checksum = $checksum64
}}

$packageArgs = @{{
  packageName    = $packageName
  fileType       = 'exe'
  url            = $url
  checksum       = $checksum
  checksumType   = 'sha256'
  silentArgs     = '{INNO_SILENT}'
  validExitCodes = @(0)
}}

Install-ChocolateyPackage @packageArgs
"""
    uninstall_ps1 = rf"""$ErrorActionPreference = 'Stop'

$packageName = '{pkg}'
$innoAppId = '{{{app["inno_app_id"]}}}_is1'
$uninstallKeys = @(
  'HKLM:\Software\Microsoft\Windows\CurrentVersion\Uninstall',
  'HKLM:\Software\WOW6432Node\Microsoft\Windows\CurrentVersion\Uninstall',
  'HKCU:\Software\Microsoft\Windows\CurrentVersion\Uninstall'
)
$removed = $false

foreach ($key in $uninstallKeys) {{
  Get-ChildItem -Path $key -ErrorAction SilentlyContinue | ForEach-Object {{
    $props = Get-ItemProperty -Path $_.PSPath -ErrorAction SilentlyContinue
    if (-not $props) {{ return }}
    if (($_.PSChildName -ne $innoAppId) -and ($props.DisplayName -notlike 'AegisPQ*')) {{ return }}
    $uninstaller = $null
    if ($props.UninstallString) {{
      $uninstallString = $props.UninstallString.Trim()
      if ($uninstallString -match '^"([^"]+)"') {{
        $candidate = $Matches[1]
      }} else {{
        $candidate = ($uninstallString -split '\s+', 2)[0]
      }}
      if (Test-Path -LiteralPath $candidate) {{ $uninstaller = $candidate }}
    }}
    if (-not $uninstaller -and $props.InstallLocation) {{
      $candidate = Join-Path $props.InstallLocation 'unins000.exe'
      if (Test-Path -LiteralPath $candidate) {{ $uninstaller = $candidate }}
    }}
    if (-not $uninstaller) {{ return }}
    Uninstall-ChocolateyPackage -PackageName $packageName -FileType 'exe' `
      -SilentArgs '{INNO_SILENT}' -File $uninstaller -ValidExitCodes @(0, 1605, 1614, 1641, 3010)
    $removed = $true
  }}
}}

if (-not $removed) {{
  Write-Warning "AegisPQ ({version}) was not found in the uninstall registry. Nothing to remove."
}}
"""
    return {
        f"packaging/chocolatey/{pkg}.nuspec": _text(nuspec),
        "packaging/chocolatey/tools/chocolateyInstall.ps1": _text(install_ps1),
        "packaging/chocolatey/tools/chocolateyUninstall.ps1": _text(uninstall_ps1),
    }


def render_homebrew(meta: dict[str, Any], config: dict[str, Any]) -> dict[str, bytes]:
    app = config["application"]
    repo = meta["repository_url"]
    arm = find_asset(meta, "macos", "arm64")
    intel = find_asset(meta, "macos", "x86_64")
    cask = app["homebrew_cask"]
    content = f"""# Generated from AegisPQ {meta["tag"]} release metadata. Do not edit by hand.
cask "{cask}" do
  arch arm: "aarch64", intel: "x86_64"

  version "{meta["version"]}"
  sha256 arm:   "{arm["sha256"]}",
         intel: "{intel["sha256"]}"

  url "{repo}/releases/download/v#{{version}}/aegispq-#{{version}}-#{{arch}}-apple-darwin.tar.gz"

  name "{app["name"]}"
  desc "{app["short_description"].replace('"', '\\"')}"
  homepage "{repo}"

  livecheck do
    url "{repo}/releases/latest"
    strategy :github_latest
  end

  app "{app["macos_app_bundle"]}"

  caveats <<~EOS
    AegisPQ is not currently code-signed or notarized with an Apple Developer ID.
    macOS Gatekeeper may block the first launch. To open it, use Finder's
    right-click > Open, or System Settings > Privacy & Security > Open Anyway.
    Do not disable Gatekeeper globally. Verify downloads with SHA256SUMS.txt.
  EOS
end
"""
    return {f"packaging/homebrew/{cask}.rb": _text(content)}


def _cargo_sources(lock_path: Path) -> list[dict[str, Any]]:
    lock = tomllib.loads(lock_path.read_text(encoding="utf-8"))
    sources: list[dict[str, Any]] = []
    for package in lock.get("package", []):
        source = package.get("source")
        if not source:
            continue
        if not source.startswith("registry+https://github.com/rust-lang/crates.io-index"):
            raise ValueError(f"unsupported Cargo.lock source for Flatpak: {source}")
        name = package["name"]
        version = package["version"]
        checksum = package.get("checksum")
        if not isinstance(checksum, str) or len(checksum) != 64:
            raise ValueError(f"crate {name} {version} has no checksum in Cargo.lock")
        dest = f"cargo/vendor/{name}-{version}"
        sources.append(
            {
                "type": "archive",
                "archive-type": "tar-gzip",
                "url": f"https://static.crates.io/crates/{name}/{name}-{version}.crate",
                "sha256": checksum,
                "dest": dest,
            }
        )
        sources.append(
            {
                "type": "inline",
                "contents": json.dumps({"package": checksum, "files": {}}),
                "dest": dest,
                "dest-filename": ".cargo-checksum.json",
            }
        )
    if not sources:
        raise ValueError("Cargo.lock produced no vendored crate sources")
    cargo_config = (
        "[source.vendored-sources]\n"
        'directory = "cargo/vendor"\n\n'
        "[source.crates-io]\n"
        'replace-with = "vendored-sources"\n'
    )
    sources.append(
        {
            "type": "inline",
            "contents": cargo_config,
            "dest": "cargo",
            "dest-filename": "config",
        }
    )
    return sources


def render_flathub(meta: dict[str, Any], config: dict[str, Any], repo_root: Path) -> dict[str, bytes]:
    app = config["application"]
    repo = meta["repository_url"]
    app_id = app["flathub_app_id"]
    version = meta["version"]
    tag = meta["tag"]
    icon_bytes = (repo_root / app["linux_icon_path"]).read_bytes()
    desktop = f"""[Desktop Entry]
Type=Application
Name={app["name"]}
Comment=Post-Quantum SSH Defense
Exec={app["binary"]}
Icon={app_id}
Terminal=false
Categories=Development;Security;Utility;
Keywords=ssh;post-quantum;mldsa;security;vault;
StartupNotify=true
"""
    metainfo = f"""<?xml version="1.0" encoding="UTF-8"?>
<component type="desktop-application">
  <id>{app_id}</id>
  <metadata_license>CC0-1.0</metadata_license>
  <project_license>{app["license"]}</project_license>
  <name>{app["name"]}</name>
  <summary>{app["short_description"]}</summary>
  <developer>
    <name>{app["author"]}</name>
  </developer>
  <description>
    <p>{app["description"]}</p>
    <ul>
      <li>Audit SSH keys locally for post-quantum posture and migration risk.</li>
      <li>Generate hybrid ML-DSA + Ed25519/P-384 keys and BIP-39 deterministic keys.</li>
      <li>Manage ~/.ssh/config hosts with atomic backups.</li>
      <li>Store secrets in a local Argon2id + XChaCha20-Poly1305 vault.</li>
    </ul>
    <p>AegisPQ is offline by design with no telemetry, accounts, or cloud sync.</p>
  </description>
  <launchable type="desktop-id">{app_id}.desktop</launchable>
  <provides>
    <binary>{app["binary"]}</binary>
  </provides>
  <url type="homepage">{repo}</url>
  <url type="bugtracker">{repo}/issues</url>
  <url type="vcs-browser">{repo}</url>
  <screenshots>
    <screenshot type="default">
      <caption>Security Audit screen</caption>
      <image>{repo}/raw/main/.github/assets/audit.png</image>
    </screenshot>
    <screenshot>
      <caption>SSH Key Generator</caption>
      <image>{repo}/raw/main/.github/assets/keys.png</image>
    </screenshot>
    <screenshot>
      <caption>Encrypted Secret Vault</caption>
      <image>{repo}/raw/main/.github/assets/vault.png</image>
    </screenshot>
  </screenshots>
  <categories>
    <category>Development</category>
    <category>Security</category>
    <category>Utility</category>
  </categories>
  <keywords>
    <keyword>ssh</keyword>
    <keyword>post-quantum</keyword>
    <keyword>security</keyword>
    <keyword>vault</keyword>
  </keywords>
  <content_rating type="oars-1.1"/>
  <releases>
    <release version="{version}" date="{meta["release_date"]}">
      <url>{meta["release_url"]}</url>
    </release>
  </releases>
</component>
"""
    manifest = f"""app-id: {app_id}
runtime: org.freedesktop.Platform
runtime-version: '26.08'
sdk: org.freedesktop.Sdk
sdk-extensions:
  - org.freedesktop.Sdk.Extension.rust-stable
command: {app["binary"]}
finish-args:
  - --share=ipc
  - --socket=wayland
  - --socket=fallback-x11
  - --device=dri
  - --share=network
  - --talk-name=org.freedesktop.secrets
  - --filesystem=~/.ssh
modules:
  - name: {app["nix_package"]}
    buildsystem: simple
    build-options:
      append-path: /usr/lib/sdk/rust-stable/bin
      env:
        CARGO_HOME: /run/build/{app["nix_package"]}/cargo
        CARGO_NET_OFFLINE: 'true'
    build-commands:
      - cargo build --release --locked --offline
      - install -Dm755 target/release/{app["binary"]} /app/bin/{app["binary"]}
      - install -Dm644 {app_id}.desktop /app/share/applications/{app_id}.desktop
      - install -Dm644 {app_id}.metainfo.xml /app/share/metainfo/{app_id}.metainfo.xml
      - install -Dm644 {app_id}.png /app/share/icons/hicolor/512x512/apps/{app_id}.png
    sources:
      - type: git
        url: {repo}.git
        tag: {tag}
        commit: {meta["tag_commit"]}
      - cargo-sources.json
      - type: file
        path: {app_id}.desktop
      - type: file
        path: {app_id}.metainfo.xml
      - type: file
        path: {app_id}.png
"""
    cargo_sources = _cargo_sources(repo_root / "Cargo.lock")
    flathub_json = {"only-arches": ["x86_64"]}
    return {
        f"packaging/flathub/{app_id}.yml": _text(manifest),
        f"packaging/flathub/{app_id}.desktop": _text(desktop),
        f"packaging/flathub/{app_id}.metainfo.xml": _text(metainfo),
        f"packaging/flathub/{app_id}.png": icon_bytes,
        "packaging/flathub/cargo-sources.json": _json_bytes(cargo_sources),
        "packaging/flathub/flathub.json": _json_bytes(flathub_json),
    }


def render_aur(meta: dict[str, Any], config: dict[str, Any]) -> dict[str, bytes]:
    app = config["application"]
    repo = meta["repository_url"]
    version = meta["version"]
    pkg = app["aur_package"]
    asset = find_asset(meta, "linux", "x86_64", "archive")
    depends = [
        "alsa-lib",
        "dbus",
        "fontconfig",
        "libx11",
        "libxcb",
        "libxkbcommon",
        "libxkbcommon-x11",
        "vulkan-icd-loader",
        "wayland",
    ]
    pkgbuild = f"""# Maintainer: RohitNale <RohitNale@users.noreply.github.com>
# Generated from AegisPQ {meta["tag"]} release metadata.
pkgname={pkg}
pkgver={version}
pkgrel=1
pkgdesc="{app["description"]}"
arch=('x86_64')
url="{repo}"
license=('{app["license"]}')
depends=({' '.join(f"'{d}'" for d in depends)})
provides=('{app["binary"]}')
conflicts=('{app["binary"]}')
options=('!strip')
source=("aegispq-${{pkgver}}-x86_64-unknown-linux-gnu.tar.gz::${{url}}/releases/download/v${{pkgver}}/aegispq-${{pkgver}}-x86_64-unknown-linux-gnu.tar.gz")
sha256sums=('{asset["sha256"]}')

package() {{
  local _archive_dir="${{srcdir}}/aegispq-${{pkgver}}-x86_64-unknown-linux-gnu"

  install -Dm755 "${{_archive_dir}}/{app["binary"]}" "${{pkgdir}}/usr/bin/{app["binary"]}"
  install -Dm644 "${{_archive_dir}}/usr/share/applications/{app["linux_desktop_id"]}" \\
    "${{pkgdir}}/usr/share/applications/{app["linux_desktop_id"]}"
  install -Dm644 "${{_archive_dir}}/usr/share/icons/hicolor/512x512/apps/{app["linux_icon_name"]}.png" \\
    "${{pkgdir}}/usr/share/icons/hicolor/512x512/apps/{app["linux_icon_name"]}.png"
  install -Dm644 "${{_archive_dir}}/LICENSE" "${{pkgdir}}/usr/share/licenses/${{pkgname}}/LICENSE"
  install -Dm644 "${{_archive_dir}}/README.md" "${{pkgdir}}/usr/share/doc/${{pkgname}}/README.md"
  install -Dm644 "${{_archive_dir}}/assets/icons/LICENSE" \\
    "${{pkgdir}}/usr/share/licenses/${{pkgname}}/assets-icons-LICENSE"
}}
"""
    srcinfo_lines = [
        f"pkgbase = {pkg}",
        f"\tpkgdesc = {app['description']}",
        f"\tpkgver = {version}",
        "\tpkgrel = 1",
        f"\turl = {repo}",
        "\tarch = x86_64",
        f"\tlicense = {app['license']}",
        *[f"\tdepends = {d}" for d in depends],
        f"\tprovides = {app['binary']}",
        f"\tconflicts = {app['binary']}",
        "\toptions = !strip",
        f"\tsource = aegispq-{version}-x86_64-unknown-linux-gnu.tar.gz::{repo}/releases/download/v{version}/aegispq-{version}-x86_64-unknown-linux-gnu.tar.gz",
        f"\tsha256sums = {asset['sha256']}",
        "",
        f"pkgname = {pkg}",
    ]
    return {
        "packaging/aur/PKGBUILD": _text(pkgbuild),
        "packaging/aur/.SRCINFO": _text("\n".join(srcinfo_lines)),
    }


def _sri_sha256(hex_digest: str) -> str:
    return "sha256-" + base64.b64encode(bytes.fromhex(hex_digest)).decode("ascii")


def render_nix(meta: dict[str, Any], config: dict[str, Any], repo_root: Path) -> dict[str, bytes]:
    app = config["application"]
    repo = meta["repository_url"]
    version = meta["version"]
    src_hash = _sri_sha256(meta["source"]["sha256"])
    description = app["description"].replace('"', '\\"')
    desktop_content = f"""[Desktop Entry]
Type=Application
Name={app["name"]}
Comment=Post-Quantum SSH Defense
Exec={app["binary"]}
Icon={app["flathub_app_id"]}
Terminal=false
Categories=Development;Security;Utility;
Keywords=ssh;post-quantum;mldsa;security;vault;
StartupNotify=true
"""
    metainfo_content = f"""<?xml version="1.0" encoding="UTF-8"?>
<component type="desktop-application">
  <id>{app["flathub_app_id"]}</id>
  <metadata_license>CC0-1.0</metadata_license>
  <project_license>{app["license"]}</project_license>
  <name>{app["name"]}</name>
  <summary>{app["short_description"]}</summary>
  <description><p>{app["description"]}</p></description>
  <launchable type="desktop-id">{app["flathub_app_id"]}.desktop</launchable>
  <provides><binary>{app["binary"]}</binary></provides>
  <url type="homepage">{repo}</url>
  <url type="bugtracker">{repo}/issues</url>
  <content_rating type="oars-1.1"/>
  <releases><release version="{version}" date="{meta["release_date"]}"/></releases>
</component>
"""
    derivation = f'''# Generated from AegisPQ {meta["tag"]} release metadata.
# Source-based Rust derivation. For a nixpkgs PR, copy this file to
# pkgs/by-name/ae/aegispq/package.nix and Cargo.lock alongside it.
{{
  lib,
  rustPlatform,
  fetchurl,
  pkg-config,
  clang,
  llvmPackages,
  alsa-lib,
  dbus,
  fontconfig,
  freetype,
  libGL,
  libxkbcommon,
  libxcb,
  wayland,
  wayland-protocols,
  vulkan-loader,
  vulkan-headers,
  xorg,
  xcb-util-cursor,
  xcb-util-image,
  xcb-util-keysyms,
  xcb-util-renderutil,
  xcb-util-wm,
}}:

rustPlatform.buildRustPackage rec {{
  pname = "{app["nix_package"]}";
  version = "{version}";

  src = fetchurl {{
    url = "{repo}/archive/refs/tags/v${{version}}.tar.gz";
    hash = "{src_hash}";
  }};

  cargoLock = {{
    lockFile = ./Cargo.lock;
  }};

  nativeBuildInputs = [
    pkg-config
    clang
    llvmPackages.libclang
    wayland-protocols
  ];

  buildInputs = [
    alsa-lib
    dbus
    fontconfig
    freetype
    libGL
    libxkbcommon
    libxcb
    vulkan-loader
    vulkan-headers
    wayland
    xcb-util-cursor
    xcb-util-image
    xcb-util-keysyms
    xcb-util-renderutil
    xcb-util-wm
    xorg.libX11
    xorg.libXcursor
    xorg.libXext
    xorg.libXfixes
    xorg.libXi
    xorg.libXrandr
    xorg.libXrender
  ];

  env.LIBCLANG_PATH = lib.makeLibraryPath [ llvmPackages.libclang.lib ];

  postInstall = \'\'
    install -Dm644 ${{./{app["flathub_app_id"]}.desktop}} \\
      "$out/share/applications/{app["flathub_app_id"]}.desktop"
    install -Dm644 ${{./{app["flathub_app_id"]}.metainfo.xml}} \\
      "$out/share/metainfo/{app["flathub_app_id"]}.metainfo.xml"
    install -Dm644 assets/logo.png \\
      "$out/share/icons/hicolor/512x512/apps/{app["flathub_app_id"]}.png"
  \'\';

  meta = {{
    description = "{description}";
    homepage = "{repo}";
    downloadPage = "{repo}/releases";
    changelog = "{repo}/blob/main/CHANGELOG.md";
    license = lib.licenses.mit;
    mainProgram = "{app["binary"]}";
    platforms = [ "x86_64-linux" ];
  }};
}}
'''
    lock_bytes = (repo_root / "Cargo.lock").read_bytes()
    return {
        "packaging/nix/default.nix": _text(derivation),
        "packaging/nix/Cargo.lock": lock_bytes,
        f"packaging/nix/{app['flathub_app_id']}.desktop": _text(desktop_content),
        f"packaging/nix/{app['flathub_app_id']}.metainfo.xml": _text(metainfo_content),
    }


def render_rustyard(meta: dict[str, Any], config: dict[str, Any]) -> dict[str, bytes]:
    app = config["application"]
    repo = meta["repository_url"]
    comment_lines = [
        "# Rustyard registry manifest for AegisPQ.",
        "#",
        "# Generated from published GitHub Release metadata; copy to",
        f"# registry/apps/{app['rustyard_id']}.toml in a PR to rustyardorg/rustyard.",
        f"# Validated against release {meta['tag']} assets:",
        f"#   Linux:   aegispq-<version>-x86_64-unknown-linux-gnu.tar.gz (no Linux ARM64 asset)",
        "#   macOS:   aegispq-<version>-aarch64-apple-darwin.tar.gz, aegispq-<version>-x86_64-apple-darwin.tar.gz",
        "#   Windows: aegispq-<version>-x86_64.exe, aegispq-<version>-arm64.exe (portable, preferred)",
        "#            plus matching -setup.exe installers",
        f"#   Checksums: {meta['checksums']['filename']} (recognized by Rustyard)",
        "#",
        "# Rustyard resolves assets from the latest stable GitHub Release by token heuristics.",
        "# The portable Windows .exe wins over the -setup.exe installer; no Linux ARM64 target is advertised.",
    ]
    content = "\n".join(comment_lines) + f"""
id = "{app["rustyard_id"]}"
name = "{app["name"]}"
description = "{app["description"]}"
repository = "{repo}"
category = "system"
icon = "{repo.replace('https://github.com/', 'https://raw.githubusercontent.com/')}/HEAD/{app["linux_icon_path"]}"
gui = true
binaries = ["{app["binary"]}"]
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
"""
    return {f"rustyard/{app['rustyard_id']}.toml": _text(content)}


def render_all(meta: dict[str, Any], config: dict[str, Any], repo_root: str | Path) -> dict[str, bytes]:
    root = Path(repo_root)
    outputs: dict[str, bytes] = {}
    outputs.update(render_winget(meta, config))
    outputs.update(render_scoop(meta, config))
    outputs.update(render_chocolatey(meta, config))
    outputs.update(render_homebrew(meta, config))
    outputs.update(render_flathub(meta, config, root))
    outputs.update(render_aur(meta, config))
    outputs.update(render_nix(meta, config, root))
    outputs.update(render_rustyard(meta, config))
    return dict(sorted(outputs.items()))
