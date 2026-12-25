"""Generate canonical release metadata, package manifests, reports, and validation."""

from __future__ import annotations

import argparse
import json
import os
import sys
import time
from pathlib import Path
from typing import Any

sys.path.insert(0, str(Path(__file__).resolve().parent))

from checksums import verify_downloaded_assets
from platforms import load_config
from release import (
    ReleaseError,
    api_get,
    canonical_release,
    dump_metadata,
    fetch_release,
    load_release_json,
)
from renderers import render_all
from report import build_report, write_report
from validate import ValidationError, external_validators, validate_directory, validate_generated


def wait_for_release(config: dict[str, Any], tag: str | None, token: str | None, timeout: int) -> dict[str, Any]:
    repo = config["repository"]
    base = f"https://api.github.com/repos/{repo['owner']}/{repo['name']}"
    deadline = time.monotonic() + max(timeout, 0)
    while True:
        try:
            if tag is None:
                release = api_get(f"{base}/releases/latest", token)
            else:
                release = api_get(f"{base}/releases/tags/{tag}", token)
            if release.get("prerelease") is True:
                raise ReleaseError(f"release {release.get('tag_name')} is marked prerelease")
            if release.get("draft") is False:
                return release
            if time.monotonic() >= deadline:
                raise ReleaseError(f"release {release.get('tag_name')} is still a draft after waiting {timeout}s")
        except ReleaseError:
            if time.monotonic() >= deadline:
                raise
        print("waiting for published GitHub Release...", file=sys.stderr, flush=True)
        time.sleep(15)


def write_outputs(out_dir: Path, files: dict[str, bytes]) -> None:
    for relative, content in files.items():
        target = out_dir / relative
        target.parent.mkdir(parents=True, exist_ok=True)
        target.write_bytes(content)


def main(argv: list[str] | None = None) -> int:
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--config", default="packaging/config.json")
    parser.add_argument("--root", default=".")
    parser.add_argument("--out-dir", default="dist/package-manifests")
    parser.add_argument("--metadata-out", default="dist/release-metadata.json")
    parser.add_argument("--report-dir", default="dist")
    parser.add_argument("--validation-out", default=None)
    parser.add_argument("--release-json", default=None, help="GitHub release API JSON fixture/file")
    parser.add_argument("--checksums-file", default=None)
    parser.add_argument("--tag", default=None)
    parser.add_argument("--token", default=None)
    parser.add_argument("--assets-dir", default=None, help="directory containing downloaded release assets to verify")
    parser.add_argument("--tag-commit", default=None)
    parser.add_argument("--source-sha256", default=None)
    parser.add_argument("--wait-seconds", type=int, default=0)
    parser.add_argument("--external", action="store_true", help="run available external packaging validators")
    parser.add_argument("--publish-status-dir", default=None)
    args = parser.parse_args(argv)

    token = args.token or os.environ.get("GITHUB_TOKEN") or os.environ.get("GH_TOKEN")
    config = load_config(args.config)
    root = Path(args.root).resolve()
    out_dir = (root / args.out_dir).resolve() if not Path(args.out_dir).is_absolute() else Path(args.out_dir).resolve()
    metadata_path = (root / args.metadata_out).resolve() if not Path(args.metadata_out).is_absolute() else Path(args.metadata_out).resolve()
    report_dir = (root / args.report_dir).resolve() if not Path(args.report_dir).is_absolute() else Path(args.report_dir).resolve()
    validation_path = (
        (root / args.validation_out).resolve()
        if args.validation_out and not Path(args.validation_out).is_absolute()
        else (Path(args.validation_out).resolve() if args.validation_out else report_dir / "validation-results.json")
    )

    checksums_text = None
    if args.checksums_file:
        checksums_text = Path(args.checksums_file).read_text(encoding="utf-8")

    try:
        if args.release_json:
            metadata = load_release_json(
                args.release_json,
                config,
                root,
                checksums_path=args.checksums_file,
                tag_commit=args.tag_commit,
                source_archive_sha256=args.source_sha256,
            )
        elif args.wait_seconds > 0:
            raw_release = wait_for_release(config, args.tag, token, args.wait_seconds)
            metadata = canonical_release(
                raw_release,
                config,
                root,
                checksums_text=checksums_text,
                tag_commit=args.tag_commit,
                source_archive_sha256=args.source_sha256,
                token=token,
            )
        else:
            metadata = fetch_release(
                config,
                root,
                tag=args.tag,
                token=token,
                checksums_text=checksums_text,
                source_archive_sha256=args.source_sha256,
            )

        if args.assets_dir:
            verified = verify_downloaded_assets(metadata, args.assets_dir)
            print(f"verified {len(verified)} downloaded release assets against SHA256SUMS.txt")

        first = render_all(metadata, config, root)
        second = render_all(metadata, config, root)
        if first != second:
            raise ValidationError("manifest generation is not deterministic")
        validate_generated(first, metadata, config, root)
    except (ReleaseError, ValidationError, ValueError, OSError) as exc:
        print(f"packaging generation failed: {exc}", file=sys.stderr)
        return 1

    write_outputs(out_dir, first)
    dump_metadata(metadata, metadata_path)
    validate_directory(out_dir, first, metadata, config, root)

    external: list[dict[str, str]] = []
    if args.external:
        external = external_validators(out_dir)
        failed_external = [item for item in external if item["status"] == "failed"]
        if failed_external:
            validation = {"local": "passed", "external": external}
            validation_path.parent.mkdir(parents=True, exist_ok=True)
            validation_path.write_text(json.dumps(validation, indent=2) + "\n", encoding="utf-8")
            print(f"external validation failed: {json.dumps(failed_external, indent=2)}", file=sys.stderr)
            return 1
    validation = {"local": "passed", "external": external}
    validation_path.parent.mkdir(parents=True, exist_ok=True)
    validation_path.write_text(json.dumps(validation, indent=2) + "\n", encoding="utf-8", newline="\n")

    report = build_report(metadata, config, validation=validation, status_dir=args.publish_status_dir)
    json_report, md_report = write_report(report, report_dir)
    print(f"release: {metadata['tag']} ({metadata['version']})")
    print(f"generated {len(first)} deterministic manifest files in {out_dir}")
    print(f"metadata: {metadata_path}")
    print(f"report: {json_report} / {md_report}")
    for result in external:
        print(f"  {result['tool']}: {result['status']} ({result['detail']})")
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
