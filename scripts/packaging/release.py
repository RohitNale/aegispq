"""Canonical release metadata from GitHub Release API + validated config."""

from __future__ import annotations

import copy
import json
import re
import urllib.error
import urllib.request
from datetime import datetime
from pathlib import Path
from typing import Any

from checksums import (
    HEX64,
    ChecksumError,
    download_bytes,
    parse_sha256sums,
    sha256_bytes,
    verify_checksum_entries,
)
from platforms import expected_asset_specs

STABLE_TAG = re.compile(r"^v(0|[1-9]\d*)\.(0|[1-9]\d*)\.(0|[1-9]\d*)$")
GIT_SHA = re.compile(r"^[0-9a-f]{40}$")
USER_AGENT = "aegispq-packaging/1"


class ReleaseError(ValueError):
    """Raised when release metadata is incomplete, ambiguous, or inconsistent."""


def api_get(url: str, token: str | None = None) -> dict[str, Any]:
    if not url.startswith("https://"):
        raise ReleaseError(f"refusing non-HTTPS API URL: {url}")
    headers = {"User-Agent": USER_AGENT, "Accept": "application/vnd.github+json"}
    if token:
        headers["Authorization"] = f"Bearer {token}"
    request = urllib.request.Request(url, headers=headers)
    try:
        with urllib.request.urlopen(request, timeout=60) as response:
            return json.loads(response.read().decode("utf-8"))
    except (urllib.error.URLError, json.JSONDecodeError) as exc:
        raise ReleaseError(f"GitHub API request failed for {url}: {exc}") from exc


def read_cargo_version(repo_root: str | Path) -> tuple[str, str]:
    import tomllib

    cargo_path = Path(repo_root) / "Cargo.toml"
    try:
        cargo = tomllib.loads(cargo_path.read_text(encoding="utf-8"))
    except FileNotFoundError as exc:
        raise ReleaseError(f"Cargo.toml not found at {cargo_path}") from exc
    package = cargo.get("package", {})
    package_name = package.get("name")
    version = package.get("version")
    if version == {"workspace": True} or version == "workspace":
        version = cargo.get("workspace", {}).get("package", {}).get("version")
    if not isinstance(version, str) or not version:
        raise ReleaseError("could not determine package version from Cargo.toml")
    if not isinstance(package_name, str):
        raise ReleaseError("could not determine root package name from Cargo.toml")
    return package_name, version


def resolve_tag_commit(owner: str, name: str, tag: str, token: str | None = None) -> str:
    base = f"https://api.github.com/repos/{owner}/{name}"
    ref = api_get(f"{base}/git/ref/tags/{tag}", token)
    obj = ref.get("object", {})
    if obj.get("type") == "commit" and GIT_SHA.match(str(obj.get("sha", ""))):
        return obj["sha"]
    if obj.get("type") == "tag":
        tag_obj = api_get(f"{base}/git/tags/{obj.get('sha')}", token)
        sha = tag_obj.get("object", {}).get("sha", "")
        if GIT_SHA.match(str(sha)):
            return sha
    raise ReleaseError(f"could not resolve commit for tag {tag}")


def fetch_source_archive_sha256(config: dict[str, Any], tag: str, token: str | None = None) -> str:
    repo = config["repository"]
    url = f"https://github.com/{repo['owner']}/{repo['name']}/archive/refs/tags/{tag}.tar.gz"
    try:
        data = download_bytes(url, token=token, timeout=180)
    except ChecksumError as exc:
        raise ReleaseError(f"could not download source archive {url}: {exc}") from exc
    return sha256_bytes(data)


def _validate_release_assets(
    release: dict[str, Any],
    config: dict[str, Any],
    version: str,
) -> tuple[dict[str, dict[str, Any]], dict[str, str]]:
    repo = config["repository"]
    tag = release["tag_name"]
    expected_specs = expected_asset_specs(config, version)
    expected_names = [spec["name"] for spec in expected_specs]
    checksums_name = config["checksums_file"]
    expected_all = set(expected_names) | {checksums_name}

    raw_assets = release.get("assets")
    if not isinstance(raw_assets, list) or not raw_assets:
        raise ReleaseError("release metadata has no assets")
    by_name: dict[str, dict[str, Any]] = {}
    for asset in raw_assets:
        name = asset.get("name")
        if not isinstance(name, str) or not name.strip():
            raise ReleaseError("release contains an asset without a valid name")
        if "/" in name or "\\" in name or name in (".", ".."):
            raise ReleaseError(f"unsafe release asset name: {name!r}")
        if name in by_name:
            raise ReleaseError(f"duplicate release asset: {name}")
        by_name[name] = asset

    missing = sorted(expected_all - set(by_name))
    unexpected = sorted(set(by_name) - expected_all)
    if missing:
        raise ReleaseError(f"release is missing expected assets: {', '.join(missing)}")
    if unexpected:
        raise ReleaseError(f"release contains unexpected assets: {', '.join(unexpected)}")

    expected_url_prefix = f"https://github.com/{repo['owner']}/{repo['name']}/releases/download/{tag}/"
    for name, asset in by_name.items():
        url = asset.get("browser_download_url")
        if not isinstance(url, str) or not url.startswith(expected_url_prefix):
            raise ReleaseError(f"asset {name} has unexpected download URL: {url!r}")
        if url.rsplit("/", 1)[-1] != name:
            raise ReleaseError(f"asset {name} download URL filename mismatch: {url}")
        size = asset.get("size")
        if not isinstance(size, int) or size <= 0:
            raise ReleaseError(f"asset {name} has invalid size: {size!r}")
        digest = asset.get("digest")
        if digest is not None:
            if not isinstance(digest, str) or not digest.startswith("sha256:"):
                raise ReleaseError(f"asset {name} has unsupported digest field: {digest!r}")
            digest_value = digest.split(":", 1)[1].lower()
            if not HEX64.match(digest_value):
                raise ReleaseError(f"asset {name} has malformed sha256 digest")
    return by_name, {spec["name"]: spec["artifact_type"] for spec in expected_specs}


def canonical_release(
    release: dict[str, Any],
    config: dict[str, Any],
    repo_root: str | Path,
    *,
    checksums_text: str | None = None,
    tag_commit: str | None = None,
    source_archive_sha256: str | None = None,
    token: str | None = None,
) -> dict[str, Any]:
    repo = config["repository"]
    app = config["application"]

    if not isinstance(release, dict):
        raise ReleaseError("release metadata must be a JSON object")
    tag = release.get("tag_name")
    if not isinstance(tag, str):
        raise ReleaseError("release metadata has no tag_name")
    match = STABLE_TAG.match(tag)
    if not match:
        raise ReleaseError(f"release tag {tag!r} is not a stable vMAJOR.MINOR.PATCH tag")
    version = tag[1:]

    if release.get("draft") is not False:
        raise ReleaseError("release is a draft; publish it before generating package manifests")
    if release.get("prerelease") is not False:
        raise ReleaseError("release is a prerelease; only stable releases are packaged")

    package_name, cargo_version = read_cargo_version(repo_root)
    if package_name != app["crate"]:
        raise ReleaseError(f"Cargo package name {package_name!r} does not match configured crate {app['crate']!r}")
    if cargo_version != version:
        raise ReleaseError(f"release tag version {version} does not match Cargo.toml version {cargo_version}")

    release_url = release.get("html_url")
    expected_release_url = f"{repo['url']}/releases/tag/{tag}"
    if release_url != expected_release_url:
        raise ReleaseError(f"unexpected release URL: {release_url!r}")
    published_at = release.get("published_at") or release.get("created_at")
    if not isinstance(published_at, str):
        raise ReleaseError("release metadata has no published_at timestamp")
    try:
        release_date = datetime.fromisoformat(published_at.replace("Z", "+00:00")).date().isoformat()
    except ValueError as exc:
        raise ReleaseError(f"invalid release timestamp: {published_at!r}") from exc

    by_name, _artifact_types = _validate_release_assets(release, config, version)
    expected_specs = expected_asset_specs(config, version)
    expected_names = [spec["name"] for spec in expected_specs]
    checksums_name = config["checksums_file"]
    checksums_asset = by_name[checksums_name]
    checksums_url = checksums_asset["browser_download_url"]

    if checksums_text is None:
        try:
            checksums_bytes = download_bytes(checksums_url, token=token)
        except ChecksumError as exc:
            raise ReleaseError(f"could not download {checksums_name}: {exc}") from exc
        checksums_text = checksums_bytes.decode("utf-8")
    checksums_bytes = checksums_text.encode("utf-8")
    checksums_sha = sha256_bytes(checksums_bytes)
    checksum_digest = checksums_asset.get("digest")
    if checksum_digest and checksum_digest.split(":", 1)[1].lower() != checksums_sha:
        raise ReleaseError(
            f"{checksums_name} SHA-256 mismatch: release digest {checksum_digest} != downloaded content {checksums_sha}"
        )
    try:
        entries = parse_sha256sums(checksums_text)
    except ChecksumError as exc:
        raise ReleaseError(str(exc)) from exc

    release_digests: dict[str, str] = {}
    for name in expected_names:
        digest = by_name[name].get("digest")
        if digest:
            release_digests[name] = digest.split(":", 1)[1].lower()
    try:
        verify_checksum_entries(entries, expected_names, release_digests)
    except ChecksumError as exc:
        raise ReleaseError(str(exc)) from exc

    assets: list[dict[str, Any]] = []
    for spec in expected_specs:
        raw = by_name[spec["name"]]
        assets.append(
            {
                "name": spec["name"],
                "download_url": raw["browser_download_url"],
                "sha256": entries[spec["name"]],
                "size": raw["size"],
                "target": spec["target"],
                "os": spec["os"],
                "arch": spec["arch"],
                "artifact_type": spec["artifact_type"],
                "installer_formats": spec["installer_formats"],
            }
        )

    if tag_commit is None:
        tag_commit = release.get("tag_commit")
    if tag_commit is None:
        tag_commit = resolve_tag_commit(repo["owner"], repo["name"], tag, token)
    if not isinstance(tag_commit, str) or not GIT_SHA.match(tag_commit):
        raise ReleaseError(f"invalid tag commit SHA: {tag_commit!r}")

    if source_archive_sha256 is None:
        source_archive_sha256 = release.get("source_archive_sha256")
    if source_archive_sha256 is None:
        source_archive_sha256 = fetch_source_archive_sha256(config, tag, token)
    if not isinstance(source_archive_sha256, str) or not HEX64.match(source_archive_sha256):
        raise ReleaseError(f"invalid source archive SHA-256: {source_archive_sha256!r}")

    metadata = {
        "schema_version": 1,
        "application": copy.deepcopy(app),
        "repository": copy.deepcopy(repo),
        "destinations": copy.deepcopy(config["destinations"]),
        "version": version,
        "tag": tag,
        "tag_commit": tag_commit,
        "release_date": release_date,
        "repository_url": repo["url"],
        "release_url": release_url,
        "release_published": True,
        "release_draft": False,
        "release_prerelease": False,
        "checksums": {
            "filename": checksums_name,
            "url": checksums_url,
            "sha256": checksums_sha,
            "entries": {name: entries[name] for name in expected_names},
        },
        "source": {
            "archive_url": f"https://github.com/{repo['owner']}/{repo['name']}/archive/refs/tags/{tag}.tar.gz",
            "sha256": source_archive_sha256,
        },
        "assets": assets,
        "unsupported_platforms": copy.deepcopy(config["unsupported_platforms"]),
    }
    validate_metadata(metadata, config)
    return metadata


def validate_metadata(metadata: dict[str, Any], config: dict[str, Any]) -> None:
    if metadata.get("schema_version") != 1:
        raise ReleaseError("unsupported canonical metadata schema_version")
    if metadata.get("release_published") is not True:
        raise ReleaseError("canonical metadata must come from a published release")
    tag = metadata.get("tag")
    version = metadata.get("version")
    if tag != f"v{version}":
        raise ReleaseError("canonical metadata tag/version mismatch")
    expected = {spec["name"]: spec for spec in expected_asset_specs(config, version)}
    seen: set[str] = set()
    for asset in metadata.get("assets", []):
        name = asset.get("name")
        if name in seen:
            raise ReleaseError(f"duplicate canonical asset: {name}")
        seen.add(name)
        spec = expected.get(name)
        if not spec:
            raise ReleaseError(f"unexpected canonical asset: {name}")
        for key in ("os", "arch", "target", "artifact_type", "installer_formats"):
            if asset.get(key) != spec[key]:
                raise ReleaseError(f"asset {name} field {key} does not match config")
        if not HEX64.match(asset.get("sha256", "")):
            raise ReleaseError(f"asset {name} has invalid SHA-256")
        if asset["sha256"] != metadata["checksums"]["entries"].get(name):
            raise ReleaseError(f"asset {name} checksum disagrees with SHA256SUMS")
        if not str(asset.get("download_url", "")).startswith("https://"):
            raise ReleaseError(f"asset {name} has non-HTTPS download URL")
    if seen != set(expected):
        raise ReleaseError("canonical asset list is incomplete")
    for unsupported in config.get("unsupported_platforms", []):
        for asset in metadata["assets"]:
            if asset["os"] == unsupported["os"] and asset["arch"] == unsupported["arch"]:
                raise ReleaseError(f"unsupported platform present in assets: {unsupported['os']}/{unsupported['arch']}")
    if not GIT_SHA.match(metadata.get("tag_commit", "")):
        raise ReleaseError("canonical metadata missing tag commit")
    if not HEX64.match(metadata.get("source", {}).get("sha256", "")):
        raise ReleaseError("canonical metadata missing source archive checksum")


def fetch_release(
    config: dict[str, Any],
    repo_root: str | Path,
    *,
    tag: str | None = None,
    token: str | None = None,
    checksums_text: str | None = None,
    source_archive_sha256: str | None = None,
) -> dict[str, Any]:
    repo = config["repository"]
    base = f"https://api.github.com/repos/{repo['owner']}/{repo['name']}"
    if tag is None:
        release = api_get(f"{base}/releases/latest", token)
        tag = release.get("tag_name")
        if not isinstance(tag, str) or not STABLE_TAG.match(tag):
            raise ReleaseError(f"latest release tag {tag!r} is not a stable v* tag")
    else:
        release = api_get(f"{base}/releases/tags/{tag}", token)
    return canonical_release(
        release,
        config,
        repo_root,
        checksums_text=checksums_text,
        source_archive_sha256=source_archive_sha256,
        token=token,
    )


def load_release_json(
    path: str | Path,
    config: dict[str, Any],
    repo_root: str | Path,
    *,
    checksums_path: str | Path | None = None,
    tag_commit: str | None = None,
    source_archive_sha256: str | None = None,
) -> dict[str, Any]:
    release = json.loads(Path(path).read_text(encoding="utf-8"))
    checksums_text = None
    if checksums_path is not None:
        checksums_text = Path(checksums_path).read_text(encoding="utf-8")
    return canonical_release(
        release,
        config,
        repo_root,
        checksums_text=checksums_text,
        tag_commit=tag_commit,
        source_archive_sha256=source_archive_sha256,
    )


def dump_metadata(metadata: dict[str, Any], path: str | Path) -> None:
    Path(path).parent.mkdir(parents=True, exist_ok=True)
    Path(path).write_text(
        json.dumps(metadata, indent=2, sort_keys=True, ensure_ascii=False) + "\n",
        encoding="utf-8",
        newline="\n",
    )
