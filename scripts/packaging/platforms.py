"""Repository configuration and target/architecture mappings."""

from __future__ import annotations

import json
from pathlib import Path
from typing import Any

SUPPORTED_ARCHES = ("x86_64", "arm64")
SUPPORTED_OS = ("windows", "macos", "linux")


class ConfigError(ValueError):
    """Raised when packaging/config.json is missing or inconsistent."""


def load_config(path: str | Path) -> dict[str, Any]:
    config_path = Path(path)
    try:
        data = json.loads(config_path.read_text(encoding="utf-8"))
    except FileNotFoundError as exc:
        raise ConfigError(f"packaging config not found: {config_path}") from exc
    except json.JSONDecodeError as exc:
        raise ConfigError(f"invalid JSON in {config_path}: {exc}") from exc
    validate_config(data, config_path)
    return data


def validate_config(config: dict[str, Any], source: str | Path = "config") -> None:
    if config.get("schema_version") != 1:
        raise ConfigError(f"{source}: unsupported schema_version")
    for key in ("application", "repository", "targets", "unsupported_platforms", "checksums_file", "destinations"):
        if key not in config:
            raise ConfigError(f"{source}: missing top-level key '{key}'")
    app = config["application"]
    for key in (
        "name",
        "binary",
        "windows_exe",
        "description",
        "short_description",
        "publisher",
        "author",
        "license",
        "winget_package_identifier",
        "scoop_manifest",
        "chocolatey_package",
        "homebrew_cask",
        "flathub_app_id",
        "aur_package",
        "nix_package",
        "rustyard_id",
        "inno_app_id",
        "macos_bundle_id",
        "macos_app_bundle",
        "linux_desktop_id",
        "linux_icon_path",
    ):
        if not isinstance(app.get(key), str) or not app[key].strip():
            raise ConfigError(f"{source}: application.{key} must be a non-empty string")
    if len(app["short_description"]) > 120:
        raise ConfigError(f"{source}: application.short_description exceeds 120 characters")
    repo = config["repository"]
    for key in ("owner", "name", "url", "default_branch", "tag_prefix", "license_url"):
        if not isinstance(repo.get(key), str) or not repo[key]:
            raise ConfigError(f"{source}: repository.{key} must be a non-empty string")
    if repo["url"] != f"https://github.com/{repo['owner']}/{repo['name']}":
        raise ConfigError(f"{source}: repository.url does not match owner/name")
    if repo["tag_prefix"] != "v":
        raise ConfigError(f"{source}: only the 'v' tag prefix is supported")

    seen_targets: set[str] = set()
    seen_platforms: set[tuple[str, str]] = set()
    seen_assets: set[str] = set()
    for target in config["targets"]:
        target_id = target.get("target")
        os_name = target.get("os")
        arch = target.get("arch")
        if not target_id or target_id in seen_targets:
            raise ConfigError(f"{source}: duplicate or missing target '{target_id}'")
        if os_name not in SUPPORTED_OS or arch not in SUPPORTED_ARCHES:
            raise ConfigError(f"{source}: unsupported os/arch '{os_name}/{arch}' in {target_id}")
        if (os_name, arch) in seen_platforms:
            raise ConfigError(f"{source}: duplicate platform mapping for {os_name}/{arch}")
        seen_targets.add(target_id)
        seen_platforms.add((os_name, arch))
        assets = target.get("assets") or []
        if not assets:
            raise ConfigError(f"{source}: target {target_id} has no assets")
        artifact_types = set()
        for asset in assets:
            name = asset.get("name", "")
            if "{version}" not in name:
                raise ConfigError(f"{source}: asset template '{name}' must contain {{version}}")
            if name in seen_assets:
                raise ConfigError(f"{source}: duplicate asset template '{name}'")
            seen_assets.add(name)
            artifact_types.add(asset.get("artifact_type"))
            if not isinstance(asset.get("installer_formats", []), list):
                raise ConfigError(f"{source}: installer_formats must be a list for {name}")
        if "archive" not in artifact_types and "portable-executable" not in artifact_types:
            raise ConfigError(f"{source}: target {target_id} has no distributable artifact")
    if seen_platforms != {("windows", "x86_64"), ("windows", "arm64"), ("macos", "arm64"), ("macos", "x86_64"), ("linux", "x86_64")}:
        raise ConfigError(f"{source}: target matrix does not match the release pipeline")
    for unsupported in config["unsupported_platforms"]:
        if (unsupported.get("os"), unsupported.get("arch")) in seen_platforms:
            raise ConfigError(f"{source}: platform {unsupported} is both supported and unsupported")
    if config["checksums_file"] != "SHA256SUMS.txt":
        raise ConfigError(f"{source}: unsupported checksums file name")


def asset_name(template: str, version: str) -> str:
    return template.replace("{version}", version)


def expected_asset_specs(config: dict[str, Any], version: str) -> list[dict[str, Any]]:
    specs: list[dict[str, Any]] = []
    for target in config["targets"]:
        for asset in target["assets"]:
            specs.append(
                {
                    "name": asset_name(asset["name"], version),
                    "target": target["target"],
                    "os": target["os"],
                    "arch": target["arch"],
                    "artifact_type": asset["artifact_type"],
                    "installer_formats": list(asset.get("installer_formats", [])),
                }
            )
    return specs


def find_asset(
    metadata: dict[str, Any],
    os_name: str,
    arch: str,
    artifact_type: str | None = None,
    installer_format: str | None = None,
) -> dict[str, Any]:
    matches = []
    for asset in metadata["assets"]:
        if asset["os"] != os_name or asset["arch"] != arch:
            continue
        if artifact_type and asset["artifact_type"] != artifact_type:
            continue
        if installer_format and installer_format not in asset["installer_formats"]:
            continue
        matches.append(asset)
    if len(matches) != 1:
        detail = f"os={os_name} arch={arch} type={artifact_type} format={installer_format}"
        raise ConfigError(f"expected exactly one release asset for {detail}, found {len(matches)}")
    return matches[0]


def architecture_listing(config: dict[str, Any]) -> list[dict[str, str]]:
    return [
        {"os": target["os"], "arch": target["arch"], "target": target["target"]}
        for target in config["targets"]
    ]
