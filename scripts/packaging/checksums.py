"""SHA-256 parsing, download, and verification helpers."""

from __future__ import annotations

import hashlib
import re
import urllib.error
import urllib.request
from pathlib import Path
from typing import Any, Iterable

HEX64 = re.compile(r"^[0-9a-f]{64}$")
LINE_PATTERNS = (
    re.compile(r"^(?P<hex>[0-9a-fA-F]{64})\s+\*?(?P<name>\S.*?)\s*$"),
    re.compile(r"^SHA256\s*\((?P<name>[^)]+)\)\s*=\s*(?P<hex>[0-9a-fA-F]{64})\s*$"),
)
USER_AGENT = "aegispq-packaging/1"


class ChecksumError(ValueError):
    """Raised for malformed, missing, duplicate, or mismatched checksums."""


def sha256_bytes(data: bytes) -> str:
    return hashlib.sha256(data).hexdigest()


def sha256_file(path: str | Path) -> str:
    digest = hashlib.sha256()
    with open(path, "rb") as handle:
        for chunk in iter(lambda: handle.read(1024 * 1024), b""):
            digest.update(chunk)
    return digest.hexdigest()


def parse_sha256sums(text: str) -> dict[str, str]:
    entries: dict[str, str] = {}
    for line_number, raw_line in enumerate(text.splitlines(), start=1):
        line = raw_line.strip()
        if not line or line.startswith("#"):
            continue
        digest = None
        name = None
        for pattern in LINE_PATTERNS:
            match = pattern.match(line)
            if match:
                digest = match.group("hex").lower()
                name = match.group("name").strip()
                break
        if digest is None or name is None:
            raise ChecksumError(f"malformed SHA256SUMS line {line_number}: {raw_line!r}")
        if "/" in name or "\\" in name or name in (".", ".."):
            raise ChecksumError(f"unsafe asset name in SHA256SUMS line {line_number}: {name!r}")
        if name in entries:
            raise ChecksumError(f"duplicate SHA256SUMS entry for {name}")
        if not HEX64.match(digest):
            raise ChecksumError(f"invalid SHA-256 digest for {name}")
        entries[name] = digest
    if not entries:
        raise ChecksumError("SHA256SUMS file contains no entries")
    return entries


def verify_checksum_entries(
    checksums: dict[str, str],
    expected_names: Iterable[str],
    expected_digests: dict[str, str] | None = None,
) -> None:
    expected = set(expected_names)
    actual = set(checksums)
    missing = sorted(expected - actual)
    extra = sorted(actual - expected)
    if missing:
        raise ChecksumError(f"SHA256SUMS missing expected assets: {', '.join(missing)}")
    if extra:
        raise ChecksumError(f"SHA256SUMS lists unexpected assets: {', '.join(extra)}")
    if expected_digests:
        for name in sorted(expected):
            if name in expected_digests and checksums[name] != expected_digests[name]:
                raise ChecksumError(
                    f"checksum mismatch between SHA256SUMS and GitHub digest for {name}: "
                    f"{checksums[name]} != {expected_digests[name]}"
                )


def download_bytes(url: str, token: str | None = None, timeout: int = 60) -> bytes:
    assert url.startswith("https://"), f"refusing non-HTTPS download URL: {url}"
    headers = {"User-Agent": USER_AGENT, "Accept": "application/octet-stream"}
    if token:
        headers["Authorization"] = f"Bearer {token}"
    request = urllib.request.Request(url, headers=headers)
    try:
        with urllib.request.urlopen(request, timeout=timeout) as response:
            return response.read()
    except urllib.error.URLError as exc:
        raise ChecksumError(f"download failed for {url}: {exc}") from exc


def download_file(url: str, destination: str | Path, token: str | None = None, timeout: int = 120) -> Path:
    assert url.startswith("https://"), f"refusing non-HTTPS download URL: {url}"
    destination = Path(destination)
    destination.parent.mkdir(parents=True, exist_ok=True)
    headers = {"User-Agent": USER_AGENT}
    if token:
        headers["Authorization"] = f"Bearer {token}"
    request = urllib.request.Request(url, headers=headers)
    try:
        with urllib.request.urlopen(request, timeout=timeout) as response, open(destination, "wb") as output:
            while True:
                chunk = response.read(1024 * 1024)
                if not chunk:
                    break
                output.write(chunk)
    except urllib.error.URLError as exc:
        raise ChecksumError(f"download failed for {url}: {exc}") from exc
    return destination


def verify_file(path: str | Path, expected_sha256: str) -> str:
    if not HEX64.match(expected_sha256):
        raise ChecksumError(f"invalid expected SHA-256: {expected_sha256}")
    actual = sha256_file(path)
    if actual != expected_sha256:
        raise ChecksumError(
            f"SHA-256 mismatch for {Path(path).name}: expected {expected_sha256}, got {actual}"
        )
    return actual


def verify_downloaded_assets(metadata: dict[str, Any], assets_dir: str | Path) -> dict[str, str]:
    directory = Path(assets_dir)
    if not directory.is_dir():
        raise ChecksumError(f"release assets directory does not exist: {directory}")
    verified: dict[str, str] = {}
    for asset in metadata["assets"]:
        path = directory / asset["name"]
        if not path.is_file():
            raise ChecksumError(f"release asset missing from download directory: {asset['name']}")
        verified[asset["name"]] = verify_file(path, asset["sha256"])
    checksums_path = directory / metadata["checksums"]["filename"]
    if checksums_path.is_file():
        verify_file(checksums_path, metadata["checksums"]["sha256"])
    else:
        raise ChecksumError(f"checksum file missing from download directory: {metadata['checksums']['filename']}")
    return verified
