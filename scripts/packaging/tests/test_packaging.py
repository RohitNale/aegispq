"""Unit tests for the stdlib-only AegisPQ packaging system."""

from __future__ import annotations

import copy
import json
import os
import shutil
import subprocess
import sys
import tempfile
import unittest
from pathlib import Path

PACKAGING_DIR = Path(__file__).resolve().parents[1]
REPO_ROOT = PACKAGING_DIR.parents[1]
sys.path.insert(0, str(PACKAGING_DIR))

from checksums import ChecksumError, parse_sha256sums, verify_checksum_entries  # noqa: E402
from platforms import load_config  # noqa: E402
from publish import (  # noqa: E402
    ADAPTERS,
    publish_aur,
    publish_chocolatey,
    publish_crates_io,
    publish_flathub,
    publish_homebrew,
    publish_nix,
    publish_rustyard,
    publish_scoop,
    publish_winget,
)
from release import ReleaseError, canonical_release, load_release_json  # noqa: E402
from renderers import render_all  # noqa: E402
from report import _entry, apply_publish_status, build_report  # noqa: E402
from validate import ValidationError, validate_generated  # noqa: E402

FIXTURES = Path(__file__).resolve().parent / "fixtures"
RELEASE_JSON = FIXTURES / "release-v0.1.0.json"
CHECKSUMS = FIXTURES / "SHA256SUMS-v0.1.0.txt"


def make_fixture_root(destination: Path) -> Path:
    """Create a minimal repository root pinned to the fixture release version."""
    (destination / "assets").mkdir(parents=True, exist_ok=True)
    shutil.copyfile(FIXTURES / "Cargo.toml", destination / "Cargo.toml")
    shutil.copyfile(REPO_ROOT / "Cargo.lock", destination / "Cargo.lock")
    shutil.copyfile(REPO_ROOT / "assets" / "logo.png", destination / "assets" / "logo.png")
    return destination


class PackagingTests(unittest.TestCase):
    @classmethod
    def setUpClass(cls) -> None:
        cls.config = load_config(REPO_ROOT / "packaging" / "config.json")
        cls.release = json.loads(RELEASE_JSON.read_text(encoding="utf-8"))
        cls.checksums_text = CHECKSUMS.read_text(encoding="utf-8")

    def canonical(self, release=None, checksums_text=None):
        with tempfile.TemporaryDirectory() as tmp:
            root = make_fixture_root(Path(tmp))
            return canonical_release(
                copy.deepcopy(release or self.release),
                self.config,
                root,
                checksums_text=checksums_text if checksums_text is not None else self.checksums_text,
            )

    def test_generation_is_deterministic_and_valid(self) -> None:
        meta = self.canonical()
        first = render_all(meta, self.config, REPO_ROOT)
        second = render_all(meta, self.config, REPO_ROOT)
        self.assertEqual(first, second)
        validate_generated(first, meta, self.config, REPO_ROOT)
        self.assertEqual(meta["version"], "0.1.0")
        self.assertEqual(meta["tag"], "v0.1.0")
        self.assertEqual(len(meta["assets"]), 7)
        self.assertEqual(len(first), 21)

    def test_no_linux_arm64_is_advertised(self) -> None:
        meta = self.canonical()
        files = render_all(meta, self.config, REPO_ROOT)
        for path, content in files.items():
            if path.endswith("cargo-sources.json"):
                continue
            text = content.decode("utf-8", errors="ignore")
            self.assertNotIn("aarch64-unknown-linux-gnu", text, path)
            self.assertNotIn("aegispq-0.1.0-linux-arm64", text, path)
        report = build_report(meta, self.config)
        for entry in report["entries"]:
            self.assertFalse(entry["platform"] == "Linux" and entry["architecture"] == "arm64", entry)

    def test_missing_asset_is_rejected(self) -> None:
        release = copy.deepcopy(self.release)
        release["assets"] = [asset for asset in release["assets"] if asset["name"] != "aegispq-0.1.0-arm64-setup.exe"]
        with self.assertRaisesRegex(ReleaseError, "missing expected assets"):
            self.canonical(release)

    def test_unexpected_asset_is_rejected(self) -> None:
        release = copy.deepcopy(self.release)
        extra = copy.deepcopy(release["assets"][0])
        extra["name"] = "aegispq-0.1.0-linux-arm64.tar.gz"
        extra["browser_download_url"] = extra["browser_download_url"].rsplit("/", 1)[0] + "/" + extra["name"]
        release["assets"].append(extra)
        with self.assertRaisesRegex(ReleaseError, "unexpected assets"):
            self.canonical(release)

    def test_duplicate_asset_is_rejected(self) -> None:
        release = copy.deepcopy(self.release)
        release["assets"].append(copy.deepcopy(release["assets"][0]))
        with self.assertRaisesRegex(ReleaseError, "duplicate release asset"):
            self.canonical(release)

    def test_draft_and_prerelease_are_rejected(self) -> None:
        release = copy.deepcopy(self.release)
        release["draft"] = True
        with self.assertRaisesRegex(ReleaseError, "draft"):
            self.canonical(release)
        release = copy.deepcopy(self.release)
        release["prerelease"] = True
        with self.assertRaisesRegex(ReleaseError, "prerelease"):
            self.canonical(release)

    def test_bad_tag_and_version_mismatch_are_rejected(self) -> None:
        release = copy.deepcopy(self.release)
        release["tag_name"] = "v0.1.0-rc.1"
        release["html_url"] = "https://github.com/RohitNale/aegispq/releases/tag/v0.1.0-rc.1"
        with self.assertRaisesRegex(ReleaseError, "stable"):
            self.canonical(release)
        release = copy.deepcopy(self.release)
        release["tag_name"] = "v0.2.0"
        release["html_url"] = "https://github.com/RohitNale/aegispq/releases/tag/v0.2.0"
        with self.assertRaisesRegex(ReleaseError, "does not match Cargo.toml"):
            self.canonical(release)

    def test_checksum_mismatch_and_duplicates_are_rejected(self) -> None:
        bad = self.checksums_text.replace(
            "63108a88eec72f7d78a649fd38a1f74a1d4d71cedb03fca480b52120f1066c1a",
            "0" * 64,
        )
        with self.assertRaisesRegex(ReleaseError, "SHA-256 mismatch|checksum mismatch"):
            self.canonical(checksums_text=bad)
        duplicate = self.checksums_text + self.checksums_text.splitlines()[0] + "\n"
        with self.assertRaisesRegex(ChecksumError, "duplicate"):
            parse_sha256sums(duplicate)
        with self.assertRaisesRegex(ChecksumError, "malformed"):
            parse_sha256sums("not a checksum line\n")
        entries = parse_sha256sums(self.checksums_text)
        with self.assertRaisesRegex(ChecksumError, "missing expected"):
            verify_checksum_entries(entries, list(entries) + ["extra.bin"])

    def test_tampered_release_digest_is_rejected(self) -> None:
        release = copy.deepcopy(self.release)
        for asset in release["assets"]:
            if asset["name"] == "aegispq-0.1.0-x86_64.exe":
                asset["digest"] = "sha256:" + "1" * 64
        with self.assertRaisesRegex(ReleaseError, "checksum mismatch"):
            self.canonical(release)

    def test_generated_manifest_tampering_is_detected(self) -> None:
        meta = self.canonical()
        files = render_all(meta, self.config, REPO_ROOT)
        files["packaging/scoop/aegispq.json"] = files["packaging/scoop/aegispq.json"].replace(b"0.1.0", b"0.1.1")
        with self.assertRaises(ValidationError):
            validate_generated(files, meta, self.config, REPO_ROOT)

    def test_report_does_not_claim_published(self) -> None:
        meta = self.canonical()
        report = build_report(meta, self.config)
        statuses = {entry["status"] for entry in report["entries"]}
        self.assertIn("validated", statuses)
        self.assertNotIn("published", statuses)
        self.assertIn("skipped", statuses)
        for entry in report["entries"]:
            self.assertIsNotNone(entry["checksum"])
            self.assertIsNotNone(entry["asset"])

    def test_publish_adapters_require_credentials_and_never_auto_publish(self) -> None:
        meta = self.canonical()
        with tempfile.TemporaryDirectory() as tmp:
            work = Path(tmp)
            for adapter in (
                publish_winget,
                publish_scoop,
                publish_chocolatey,
                publish_homebrew,
                publish_aur,
                publish_rustyard,
            ):
                status, stage, url, error = adapter(REPO_ROOT, meta, self.config, {}, work)
                self.assertEqual(status, "skipped", adapter.__name__)
                self.assertEqual(stage, "credential_missing", adapter.__name__)
                self.assertIsNone(url)
                self.assertTrue(error, adapter.__name__)
        self.assertEqual(
            publish_flathub(REPO_ROOT, meta, self.config, {}, Path("."))[:2],
            ("skipped", "initial_submission_manual"),
        )
        self.assertEqual(
            publish_nix(REPO_ROOT, meta, self.config, {}, Path("."))[:2],
            ("skipped", "upstream_review_manual"),
        )
        self.assertEqual(
            publish_crates_io(REPO_ROOT, meta, self.config, {"ENABLE_CRATES_IO_PUBLISH": "true"}, Path("."))[:2],
            ("skipped", "disabled"),
        )
        self.assertEqual(set(ADAPTERS), {"winget", "scoop", "chocolatey", "homebrew", "flathub", "aur", "nix", "rustyard", "crates_io"})

    def test_report_overlay_requires_explicit_publish_status(self) -> None:
        meta = self.canonical()
        entries = [
            _entry(self.config, meta, "winget", "Windows", "x86_64", meta["assets"][4]),
            _entry(self.config, meta, "scoop", "Windows", "x86_64", meta["assets"][6]),
        ]
        with tempfile.TemporaryDirectory() as tmp:
            status_dir = Path(tmp)
            (status_dir / "winget.json").write_text(
                json.dumps({"manager": "winget", "status": "submitted", "stage": "pull_request_created", "submission_url": "https://github.com/example/pull/1"}),
                encoding="utf-8",
            )
            (status_dir / "scoop.json").write_text(
                json.dumps({"manager": "scoop", "status": "bogus", "stage": "x"}),
                encoding="utf-8",
            )
            apply_publish_status(entries, status_dir)
        self.assertEqual(entries[0]["status"], "submitted")
        self.assertEqual(entries[0]["stage"], "pull_request_created")
        self.assertEqual(entries[1]["status"], "failed")

    def test_publish_cli_missing_credential_exits_zero_and_writes_status(self) -> None:
        meta = self.canonical()
        with tempfile.TemporaryDirectory() as tmp:
            tmp_path = Path(tmp)
            status_path = tmp_path / "status.json"
            metadata_path = tmp_path / "release-metadata.json"
            metadata_path.write_text(json.dumps(meta), encoding="utf-8")
            environment = {k: v for k, v in os.environ.items() if not k.endswith("_TOKEN") and not k.endswith("_KEY")}
            environment.pop("ENABLE_CRATES_IO_PUBLISH", None)
            result = subprocess.run(
                [
                    sys.executable,
                    str(PACKAGING_DIR / "publish.py"),
                    "aur",
                    "--manifests",
                    str(REPO_ROOT),
                    "--metadata",
                    str(metadata_path),
                    "--status-out",
                    str(status_path),
                ],
                capture_output=True,
                text=True,
                cwd=str(REPO_ROOT),
                env=environment,
            )
            self.assertEqual(result.returncode, 0, result.stderr)
            payload = json.loads(status_path.read_text(encoding="utf-8"))
            self.assertEqual(payload["manager"], "aur")
            self.assertEqual(payload["status"], "skipped")

    def test_checked_in_manifests_match_fixture(self) -> None:
        meta = self.canonical()
        files = render_all(meta, self.config, REPO_ROOT)
        for relative, expected in files.items():
            checked_in = REPO_ROOT / relative
            self.assertTrue(checked_in.is_file(), f"missing checked-in manifest: {relative}")
            self.assertEqual(checked_in.read_bytes(), expected, f"checked-in manifest is stale: {relative}")

    def test_cli_generate_twice_identical(self) -> None:
        with tempfile.TemporaryDirectory() as tmp:
            tmp_path = Path(tmp)
            fixture_root = make_fixture_root(tmp_path / "fixture-root")
            outputs = []
            for index in (1, 2):
                out = tmp_path / f"out-{index}"
                report_dir = tmp_path / f"report-{index}"
                result = subprocess.run(
                    [
                        sys.executable,
                        str(PACKAGING_DIR / "generate.py"),
                        "--config",
                        str(REPO_ROOT / "packaging" / "config.json"),
                        "--root",
                        str(fixture_root),
                        "--release-json",
                        str(RELEASE_JSON),
                        "--checksums-file",
                        str(CHECKSUMS),
                        "--out-dir",
                        str(out),
                        "--metadata-out",
                        str(report_dir / "release-metadata.json"),
                        "--report-dir",
                        str(report_dir),
                    ],
                    capture_output=True,
                    text=True,
                    cwd=str(REPO_ROOT),
                )
                self.assertEqual(result.returncode, 0, result.stderr)
                outputs.append((out, report_dir))
            first_files = sorted(str(p.relative_to(outputs[0][0])) for p in outputs[0][0].rglob("*") if p.is_file())
            second_files = sorted(str(p.relative_to(outputs[1][0])) for p in outputs[1][0].rglob("*") if p.is_file())
            self.assertEqual(first_files, second_files)
            for relative in first_files:
                self.assertEqual((outputs[0][0] / relative).read_bytes(), (outputs[1][0] / relative).read_bytes())
            self.assertEqual(
                (outputs[0][1] / "release-metadata.json").read_bytes(),
                (outputs[1][1] / "release-metadata.json").read_bytes(),
            )


if __name__ == "__main__":
    unittest.main()
