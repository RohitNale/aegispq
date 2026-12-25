"""Distribution status report (JSON + Markdown)."""

from __future__ import annotations

import json
from pathlib import Path
from typing import Any

from platforms import find_asset

VALID_STATUSES = (
    "generated",
    "validated",
    "submitted",
    "merged",
    "accepted",
    "published",
    "skipped",
    "failed",
)


def _destination(config: dict[str, Any], manager: str, version: str) -> str:
    dest = config["destinations"][manager]
    path = dest["path"].replace("{version}", version)
    repo = dest["repository"]
    if manager == "chocolatey":
        return f"{repo} ({config['application']['chocolatey_package']}.{version}.nupkg)"
    if repo.startswith("https://"):
        return f"{repo} ({path})" if path != "." else repo
    return f"{repo}:{path}"


def _entry(
    config: dict[str, Any],
    meta: dict[str, Any],
    manager: str,
    platform: str,
    arch: str,
    asset: dict[str, Any] | None,
    *,
    status: str = "validated",
    stage: str = "manifest_validated",
    submission_url: str | None = None,
    error: str | None = None,
    asset_label: str | None = None,
    checksum: str | None = None,
) -> dict[str, Any]:
    if asset is not None:
        asset_name = asset["name"]
        asset_checksum = asset["sha256"]
    else:
        asset_name = asset_label or f"source:{meta['tag']}"
        asset_checksum = checksum or meta["source"]["sha256"]
    return {
        "platform": platform,
        "package_manager": manager,
        "version": meta["version"],
        "status": status,
        "stage": stage,
        "architecture": arch,
        "asset": asset_name,
        "checksum": asset_checksum,
        "destination": _destination(config, manager, meta["version"]),
        "submission_url": submission_url,
        "error": error,
    }


def default_entries(meta: dict[str, Any], config: dict[str, Any]) -> list[dict[str, Any]]:
    entries: list[dict[str, Any]] = []
    for arch in ("x86_64", "arm64"):
        entries.append(_entry(config, meta, "winget", "Windows", arch, find_asset(meta, "windows", arch, "installer", "inno")))
    for arch in ("x86_64", "arm64"):
        entries.append(_entry(config, meta, "scoop", "Windows", arch, find_asset(meta, "windows", arch, "portable-executable")))
    for arch in ("x86_64", "arm64"):
        entries.append(_entry(config, meta, "chocolatey", "Windows", arch, find_asset(meta, "windows", arch, "installer", "inno")))
    for arch in ("arm64", "x86_64"):
        entries.append(_entry(config, meta, "homebrew", "macOS", arch, find_asset(meta, "macos", arch)))
    entries.append(_entry(config, meta, "flathub", "Linux", "x86_64", None))
    entries.append(_entry(config, meta, "aur", "Linux", "x86_64", find_asset(meta, "linux", "x86_64")))
    entries.append(_entry(config, meta, "nix", "Linux", "x86_64", None))
    rustyard_targets = [
        ("Windows", "x86_64", find_asset(meta, "windows", "x86_64", "portable-executable")),
        ("Windows", "arm64", find_asset(meta, "windows", "arm64", "portable-executable")),
        ("macOS", "arm64", find_asset(meta, "macos", "arm64")),
        ("macOS", "x86_64", find_asset(meta, "macos", "x86_64")),
        ("Linux", "x86_64", find_asset(meta, "linux", "x86_64")),
    ]
    for platform, arch, asset in rustyard_targets:
        entries.append(_entry(config, meta, "rustyard", platform, arch, asset))
    entries.append(
        _entry(
            config,
            meta,
            "crates_io",
            "Cross-platform",
            "source",
            None,
            status="skipped",
            stage="disabled",
            asset_label="Cargo package (not built from release assets)",
            checksum="-",
            error="crates.io publication is disabled: workspace path crates are not published and `cargo install aegispq` fails until they are. See docs/04-reference/package-distribution.md.",
        )
    )
    return entries


def apply_publish_status(entries: list[dict[str, Any]], status_dir: str | Path | None) -> None:
    if not status_dir:
        return
    directory = Path(status_dir)
    if not directory.is_dir():
        return
    statuses: dict[str, dict[str, Any]] = {}
    for path in sorted(directory.glob("*.json")):
        data = json.loads(path.read_text(encoding="utf-8"))
        manager = data.get("manager")
        if manager:
            statuses[manager] = data
    for entry in entries:
        update = statuses.get(entry["package_manager"])
        if not update:
            continue
        status = update.get("status", entry["status"])
        if status not in VALID_STATUSES:
            status = "failed"
            update = {**update, "error": f"invalid published status {update.get('status')!r}"}
        entry["status"] = status
        entry["stage"] = update.get("stage", status)
        entry["submission_url"] = update.get("submission_url", entry["submission_url"])
        entry["error"] = update.get("error", entry["error"])


def build_report(
    meta: dict[str, Any],
    config: dict[str, Any],
    *,
    validation: dict[str, Any] | None = None,
    status_dir: str | Path | None = None,
) -> dict[str, Any]:
    entries = default_entries(meta, config)
    apply_publish_status(entries, status_dir)
    summary: dict[str, int] = {}
    for entry in entries:
        summary[entry["status"]] = summary.get(entry["status"], 0) + 1
    notes = [
        "`validated` means manifests were generated from verified release metadata and passed local structural validation.",
        "`submitted` means an external submission (pull request or moderated package push) was created; it does not mean acceptance.",
        "`published` is only set when a manifest was pushed to a directly installable repository (bucket, tap, AUR) or an existing package was confirmed.",
        "Flathub and nixpkgs require upstream review; generated manifests are prepared artifacts and are not reported as published.",
        "crates.io integration is disabled pending publication of workspace crates.",
    ]
    return {
        "schema_version": 1,
        "release": {
            "application": config["application"]["name"],
            "version": meta["version"],
            "tag": meta["tag"],
            "repository_url": meta["repository_url"],
            "release_url": meta["release_url"],
            "checksums_file": meta["checksums"]["filename"],
            "checksums_sha256": meta["checksums"]["sha256"],
        },
        "entries": entries,
        "summary": dict(sorted(summary.items())),
        "validation": validation or {},
        "notes": notes,
    }


def render_markdown(report: dict[str, Any]) -> str:
    release = report["release"]
    lines = [
        f"# AegisPQ {release['version']} Distribution Report",
        "",
        f"- Release: {release['release_url']}",
        f"- Checksums: `{release['checksums_file']}` (`{release['checksums_sha256']}`)",
        f"- Summary: " + ", ".join(f"{status}={count}" for status, count in report["summary"].items()),
        "",
        "| Package manager | Platform | Arch | Version | Status | Stage | Asset | SHA-256 | Destination | Submission URL | Error |",
        "| --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- |",
    ]
    for entry in report["entries"]:
        url = entry["submission_url"] or "-"
        error = (entry["error"] or "-").replace("|", "\\|").replace("\n", " ")
        lines.append(
            "| {package_manager} | {platform} | {architecture} | {version} | {status} | {stage} | `{asset}` | `{checksum}` | {destination} | {url} | {error} |".format(
                **{**entry, "url": url, "error": error}
            )
        )
    lines.extend(["", "## Status definitions", ""])
    for note in report["notes"]:
        lines.append(f"- {note}")
    validation = report.get("validation") or {}
    if validation:
        lines.extend(["", "## Validation", ""])
        lines.append(f"- Local validation: {validation.get('local', 'not recorded')}")
        for result in validation.get("external", []):
            lines.append(f"- {result['tool']} ({result['target']}): {result['status']} — {result['detail']}")
    return "\n".join(lines) + "\n"


def write_report(report: dict[str, Any], directory: str | Path) -> tuple[Path, Path]:
    target = Path(directory)
    target.mkdir(parents=True, exist_ok=True)
    json_path = target / "distribution-report.json"
    md_path = target / "distribution-report.md"
    json_path.write_text(json.dumps(report, indent=2, ensure_ascii=False) + "\n", encoding="utf-8", newline="\n")
    md_path.write_text(render_markdown(report), encoding="utf-8", newline="\n")
    return json_path, md_path


def main(argv: list[str] | None = None) -> int:
    import argparse

    parser = argparse.ArgumentParser(description="Regenerate the distribution report")
    parser.add_argument("--metadata", required=True)
    parser.add_argument("--config", default="packaging/config.json")
    parser.add_argument("--validation", default=None)
    parser.add_argument("--status-dir", default=None)
    parser.add_argument("--out-dir", required=True)
    args = parser.parse_args(argv)

    from platforms import load_config

    meta = json.loads(Path(args.metadata).read_text(encoding="utf-8"))
    config = load_config(args.config)
    validation = None
    if args.validation:
        validation = json.loads(Path(args.validation).read_text(encoding="utf-8"))
    report = build_report(meta, config, validation=validation, status_dir=args.status_dir)
    json_path, md_path = write_report(report, args.out_dir)
    print(f"wrote {json_path}")
    print(f"wrote {md_path}")
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
