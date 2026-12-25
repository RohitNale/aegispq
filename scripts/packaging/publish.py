"""Optional publishing adapters for package destinations.

Every adapter is idempotent, requires its own credential, and records an
explicit status. Missing credentials yield ``skipped`` (exit 0) so an
already-published GitHub Release is never invalidated.
"""

from __future__ import annotations

import argparse
import json
import os
import shutil
import subprocess
import sys
import tempfile
import urllib.request
from pathlib import Path
from typing import Any

sys.path.insert(0, str(Path(__file__).resolve().parent))

from platforms import load_config


class PublishError(RuntimeError):
    pass


def write_status(
    path: Path,
    manager: str,
    status: str,
    stage: str,
    submission_url: str | None = None,
    error: str | None = None,
) -> None:
    path.parent.mkdir(parents=True, exist_ok=True)
    payload = {
        "manager": manager,
        "status": status,
        "stage": stage,
        "submission_url": submission_url,
        "error": error,
    }
    path.write_text(json.dumps(payload, indent=2) + "\n", encoding="utf-8", newline="\n")


def _run(
    command: list[str],
    *,
    cwd: Path | None = None,
    env: dict[str, str] | None = None,
    check: bool = True,
    timeout: int = 600,
) -> subprocess.CompletedProcess[str]:
    merged_env = os.environ.copy()
    if env:
        merged_env.update(env)
    completed = subprocess.run(
        command,
        cwd=str(cwd) if cwd else None,
        env=merged_env,
        capture_output=True,
        text=True,
        encoding="utf-8",
        errors="replace",
        timeout=timeout,
    )
    if check and completed.returncode != 0:
        detail = (completed.stderr or completed.stdout or "").strip()[:600]
        raise PublishError(f"command failed ({command[0]}): {detail}")
    return completed


def _require_tool(name: str) -> str:
    path = shutil.which(name)
    if not path:
        raise PublishError(f"{name} is not installed on this runner")
    return path


def _gh_env(token: str) -> dict[str, str]:
    return {"GH_TOKEN": token, "GITHUB_TOKEN": token}


def _redact(text: str, secrets: list[str]) -> str:
    for secret in secrets:
        if secret:
            text = text.replace(secret, "***")
    return text


def _github_pr_adapter(
    *,
    manager: str,
    token: str,
    fork_owner: str,
    upstream_repo: str,
    branch: str,
    base_branch: str,
    files: dict[str, Path],
    commit_message: str,
    title: str,
    body: str,
    work: Path,
) -> tuple[str, str, str | None, str | None]:
    _require_tool("gh")
    _require_tool("git")
    env = _gh_env(token)
    fork_repo = f"{fork_owner}/{upstream_repo.split('/', 1)[1]}"

    existing = _run(
        [
            "gh",
            "pr",
            "list",
            "--repo",
            upstream_repo,
            "--head",
            f"{fork_owner}:{branch}",
            "--state",
            "all",
            "--json",
            "url,state",
            "--limit",
            "1",
        ],
        env=env,
    )
    prs = json.loads(existing.stdout or "[]")
    if prs:
        url = prs[0].get("url")
        state = str(prs[0].get("state", "")).upper()
        if state == "MERGED":
            return "merged", "pull_request_merged", url, None
        if state == "OPEN":
            return "submitted", "pull_request_exists", url, None
        raise PublishError(
            f"previous pull request {url} is {state.lower()}; delete the remote branch "
            f"{fork_owner}:{branch} before retrying"
        )

    fork_check = _run(["gh", "repo", "view", fork_repo, "--json", "nameWithOwner"], env=env, check=False)
    if fork_check.returncode != 0:
        raise PublishError(
            f"fork {fork_repo} is not accessible. Create the fork once with an account that has "
            f"write access, then grant the token repository read/write access."
        )

    repo_dir = work / "repo"
    _run(
        [
            "git",
            "-c",
            "credential.helper=",
            "-c",
            "credential.helper=!gh auth git-credential",
            "clone",
            "--depth",
            "1",
            "--filter=blob:none",
            "--sparse",
            f"https://github.com/{fork_repo}.git",
            str(repo_dir),
        ],
        env=env,
    )
    _run(["git", "config", "user.name", "AegisPQ Packaging Bot"], cwd=repo_dir)
    _run(["git", "config", "user.email", "aegispq-packaging@users.noreply.github.com"], cwd=repo_dir)
    _run(["git", "remote", "add", "upstream", f"https://github.com/{upstream_repo}.git"], cwd=repo_dir)
    _run(["git", "fetch", "--depth", "1", "upstream", base_branch], cwd=repo_dir, env=env)
    _run(["git", "checkout", "-B", branch, "FETCH_HEAD"], cwd=repo_dir)
    directories = sorted({str(Path(relative).parent) for relative in files})
    _run(["git", "sparse-checkout", "set", *directories], cwd=repo_dir)
    for relative, source in files.items():
        target = repo_dir / relative
        target.parent.mkdir(parents=True, exist_ok=True)
        shutil.copyfile(source, target)
    _run(["git", "add", "--", *files.keys()], cwd=repo_dir)
    status = _run(["git", "status", "--porcelain"], cwd=repo_dir).stdout.strip()
    if not status:
        raise PublishError("generated files are identical to upstream; nothing to submit")
    _run(["git", "commit", "-m", commit_message], cwd=repo_dir)
    _run(
        [
            "git",
            "-c",
            "credential.helper=",
            "-c",
            "credential.helper=!gh auth git-credential",
            "push",
            "origin",
            f"HEAD:{branch}",
        ],
        cwd=repo_dir,
        env=env,
    )
    creation = _run(
        [
            "gh",
            "pr",
            "create",
            "--repo",
            upstream_repo,
            "--head",
            f"{fork_owner}:{branch}",
            "--base",
            base_branch,
            "--title",
            title,
            "--body",
            body,
        ],
        env=env,
    )
    url = None
    for line in (creation.stdout or "").splitlines():
        candidate = line.strip()
        if candidate.startswith("https://github.com/") and "/pull/" in candidate:
            url = candidate
    if not url:
        raise PublishError("pull request was created but its URL could not be determined")
    return "submitted", "pull_request_created", url, None


def publish_winget(manifests: Path, meta: dict[str, Any], config: dict[str, Any], env: dict[str, str], work: Path):
    token = env.get("WINGET_TOKEN", "")
    if not token:
        return "skipped", "credential_missing", None, "WINGET_TOKEN is not configured"
    app = config["application"]
    identifier = app["winget_package_identifier"]
    folder = f"manifests/{identifier[0].lower()}/{identifier.split('.')[0]}/{identifier.split('.', 1)[1]}/{meta['version']}"
    sources = {
        f"{identifier}.yaml": manifests / "packaging" / "winget" / f"{identifier}.yaml",
        f"{identifier}.locale.{app['winget_locale']}.yaml": manifests / "packaging" / "winget" / f"{identifier}.locale.{app['winget_locale']}.yaml",
        f"{identifier}.installer.yaml": manifests / "packaging" / "winget" / f"{identifier}.installer.yaml",
    }
    for path in sources.values():
        if not path.is_file():
            raise PublishError(f"missing generated WinGet manifest: {path}")
    fork_owner = env.get("WINGET_FORK_OWNER") or config["repository"]["owner"]
    branch = f"winget/aegispq-{meta['version']}"
    body = (
        f"Automated manifest submission for {app['name']} {meta['version']}.\n\n"
        f"- Release: {meta['release_url']}\n"
        f"- Checksums: {meta['checksums']['url']} (`{meta['checksums']['sha256']}`)\n"
        f"- Installers: Windows x64 and ARM64 Inno Setup, per-user scope\n"
        f"- License: {app['license']}\n\n"
        "Generated from published GitHub Release metadata and verified against SHA256SUMS.txt.\n"
    )
    return _github_pr_adapter(
        manager="winget",
        token=token,
        fork_owner=fork_owner,
        upstream_repo=config["destinations"]["winget"]["repository"],
        branch=branch,
        base_branch="master",
        files={f"{folder}/{name}": path for name, path in sources.items()},
        commit_message=f"New package: {identifier} version {meta['version']}",
        title=f"New package: {identifier} version {meta['version']}",
        body=body,
        work=work,
    )


def _direct_repo_adapter(
    *,
    repo: str,
    token: str,
    files: dict[str, Path],
    commit_message: str,
    work: Path,
) -> tuple[bool, str]:
    _require_tool("gh")
    _require_tool("git")
    repo_dir = work / "repo"
    env = {"GH_TOKEN": token, "GITHUB_TOKEN": token}
    _run(
        [
            "git",
            "-c",
            "credential.helper=",
            "-c",
            "credential.helper=!gh auth git-credential",
            "clone",
            "--depth",
            "1",
            f"https://github.com/{repo}.git",
            str(repo_dir),
        ],
        env=env,
        check=False,
    )
    if not (repo_dir / ".git").exists():
        raise PublishError(
            f"repository {repo} could not be cloned. Create the repository once on GitHub "
            "and verify the token can push to it."
        )
    _run(["git", "config", "user.name", "AegisPQ Packaging Bot"], cwd=repo_dir)
    _run(["git", "config", "user.email", "aegispq-packaging@users.noreply.github.com"], cwd=repo_dir)
    for relative, source in files.items():
        target = repo_dir / relative
        target.parent.mkdir(parents=True, exist_ok=True)
        shutil.copyfile(source, target)
    _run(["git", "add", "--", *files.keys()], cwd=repo_dir)
    status = _run(["git", "status", "--porcelain"], cwd=repo_dir).stdout.strip()
    if not status:
        return False, f"https://github.com/{repo}"
    _run(["git", "commit", "-m", commit_message], cwd=repo_dir)
    _run(
        [
            "git",
            "-c",
            "credential.helper=",
            "-c",
            "credential.helper=!gh auth git-credential",
            "push",
            "origin",
            "HEAD",
        ],
        cwd=repo_dir,
        env=env,
    )
    return True, f"https://github.com/{repo}"


def publish_scoop(manifests: Path, meta: dict[str, Any], config: dict[str, Any], env: dict[str, str], work: Path):
    token = env.get("SCOOP_BUCKET_TOKEN", "")
    if not token:
        return "skipped", "credential_missing", None, "SCOOP_BUCKET_TOKEN is not configured"
    dest = config["destinations"]["scoop"]
    source = manifests / "packaging" / "scoop" / f"{config['application']['scoop_manifest']}.json"
    if not source.is_file():
        raise PublishError(f"missing generated Scoop manifest: {source}")
    pushed, url = _direct_repo_adapter(
        repo=dest["repository"],
        token=token,
        files={dest["path"]: source},
        commit_message=f"Update AegisPQ to {meta['version']}",
        work=work,
    )
    return "published", ("manifest_pushed" if pushed else "already_up_to_date"), url, None


def publish_homebrew(manifests: Path, meta: dict[str, Any], config: dict[str, Any], env: dict[str, str], work: Path):
    token = env.get("HOMEBREW_TAP_TOKEN", "")
    if not token:
        return "skipped", "credential_missing", None, "HOMEBREW_TAP_TOKEN is not configured"
    dest = config["destinations"]["homebrew"]
    source = manifests / "packaging" / "homebrew" / f"{config['application']['homebrew_cask']}.rb"
    if not source.is_file():
        raise PublishError(f"missing generated Homebrew cask: {source}")
    pushed, url = _direct_repo_adapter(
        repo=dest["repository"],
        token=token,
        files={dest["path"]: source},
        commit_message=f"Update AegisPQ to {meta['version']}",
        work=work,
    )
    return "published", ("manifest_pushed" if pushed else "already_up_to_date"), url, None


def publish_aur(manifests: Path, meta: dict[str, Any], config: dict[str, Any], env: dict[str, str], work: Path):
    key = env.get("AUR_SSH_PRIVATE_KEY", "")
    if not key:
        return "skipped", "credential_missing", None, "AUR_SSH_PRIVATE_KEY is not configured"
    _require_tool("git")
    _require_tool("ssh")
    app = config["application"]
    pkg = app["aur_package"]
    source_dir = manifests / "packaging" / "aur"
    for name in ("PKGBUILD", ".SRCINFO"):
        if not (source_dir / name).is_file():
            raise PublishError(f"missing generated AUR file: {source_dir / name}")
    key_path = work / "aur_key"
    key_path.write_text(key if key.endswith("\n") else key + "\n", encoding="utf-8")
    key_path.chmod(0o600)
    known_hosts = work / "known_hosts"
    if env.get("AUR_KNOWN_HOSTS"):
        known_hosts.write_text(env["AUR_KNOWN_HOSTS"], encoding="utf-8")
        strict = "yes"
    else:
        known_hosts.write_text("", encoding="utf-8")
        strict = "accept-new"
    ssh_command = (
        f"ssh -i {key_path} -o IdentitiesOnly=yes -o BatchMode=yes "
        f"-o StrictHostKeyChecking={strict} -o UserKnownHostsFile={known_hosts}"
    )
    remote = config["destinations"]["aur"]["repository"]
    repo_dir = work / "aur-repo"
    clone = _run(
        ["git", "clone", remote, str(repo_dir)],
        env={"GIT_SSH_COMMAND": ssh_command},
        check=False,
    )
    if not (repo_dir / ".git").exists():
        repo_dir.mkdir(parents=True, exist_ok=True)
        _run(["git", "init"], cwd=repo_dir)
        _run(["git", "remote", "add", "origin", remote], cwd=repo_dir)
        _run(["git", "checkout", "-B", "master"], cwd=repo_dir, check=False)
    _run(["git", "config", "user.name", "AegisPQ Packaging Bot"], cwd=repo_dir)
    _run(["git", "config", "user.email", "aegispq-packaging@users.noreply.github.com"], cwd=repo_dir)
    shutil.copyfile(source_dir / "PKGBUILD", repo_dir / "PKGBUILD")
    shutil.copyfile(source_dir / ".SRCINFO", repo_dir / ".SRCINFO")
    _run(["git", "add", "PKGBUILD", ".SRCINFO"], cwd=repo_dir)
    status = _run(["git", "status", "--porcelain"], cwd=repo_dir).stdout.strip()
    url = f"https://aur.archlinux.org/packages/{pkg}"
    if not status:
        return "published", "already_up_to_date", url, None
    _run(["git", "commit", "-m", f"Update to {meta['version']}"], cwd=repo_dir)
    _run(
        ["git", "push", "origin", "HEAD:master"],
        cwd=repo_dir,
        env={"GIT_SSH_COMMAND": ssh_command},
    )
    return "published", "aur_git_pushed", url, None


def publish_chocolatey(manifests: Path, meta: dict[str, Any], config: dict[str, Any], env: dict[str, str], work: Path):
    key = env.get("CHOCOLATEY_API_KEY", "")
    if not key:
        return "skipped", "credential_missing", None, "CHOCOLATEY_API_KEY is not configured"
    app = config["application"]
    pkg = app["chocolatey_package"]
    source_dir = manifests / "packaging" / "chocolatey"
    if not (source_dir / f"{pkg}.nuspec").is_file():
        raise PublishError(f"missing generated Chocolatey manifest: {source_dir / f'{pkg}.nuspec'}")
    _require_tool("choco")
    url = f"https://community.chocolatey.org/packages/{pkg}/{meta['version']}"
    try:
        request = urllib.request.Request(
            f"https://community.chocolatey.org/api/v2/FindPackagesById()?id='{pkg}'",
            headers={"User-Agent": "aegispq-packaging/1"},
        )
        with urllib.request.urlopen(request, timeout=30) as response:
            feed = response.read().decode("utf-8", errors="replace")
        if f">{meta['version']}<" in feed:
            return "published", "existing_package_in_feed", url, None
    except OSError:
        pass
    build_dir = work / "choco"
    shutil.copytree(source_dir, build_dir)
    out_dir = work / "nupkg"
    out_dir.mkdir(parents=True, exist_ok=True)
    _run(["choco", "pack", f"{pkg}.nuspec", "--outputdirectory", str(out_dir)], cwd=build_dir)
    package = out_dir / f"{pkg}.{meta['version']}.nupkg"
    if not package.is_file():
        raise PublishError(f"choco pack did not produce {package.name}")
    push = _run(
        ["choco", "push", str(package), "--source", "https://push.chocolatey.org/", "--api-key", key],
        check=False,
        timeout=900,
    )
    if push.returncode != 0:
        output = _redact((push.stdout or "") + (push.stderr or ""), [key])
        if "already exists" in output.lower():
            return "submitted", "already_submitted", url, None
        raise PublishError(f"choco push failed: {output.strip()[:500]}")
    return "submitted", "package_pushed_moderation_pending", url, None


def publish_rustyard(manifests: Path, meta: dict[str, Any], config: dict[str, Any], env: dict[str, str], work: Path):
    token = env.get("RUSTYARD_TOKEN", "")
    if not token:
        return "skipped", "credential_missing", None, "RUSTYARD_TOKEN is not configured"
    app = config["application"]
    source = manifests / "rustyard" / f"{app['rustyard_id']}.toml"
    if not source.is_file():
        raise PublishError(f"missing generated Rustyard manifest: {source}")
    fork_owner = env.get("RUSTYARD_FORK_OWNER") or config["repository"]["owner"]
    branch = f"aegispq/{meta['version']}"
    dest = config["destinations"]["rustyard"]
    body = (
        f"Automated registry manifest update for {app['name']} {meta['version']}.\n\n"
        f"- Release: {meta['release_url']}\n"
        f"- Checksums: {meta['checksums']['url']} (`{meta['checksums']['sha256']}`)\n"
        f"- Assets verified against SHA256SUMS.txt; no Linux ARM64 asset advertised.\n"
    )
    return _github_pr_adapter(
        manager="rustyard",
        token=token,
        fork_owner=fork_owner,
        upstream_repo=dest["repository"],
        branch=branch,
        base_branch="main",
        files={dest["path"]: source},
        commit_message=f"chore(registry): update {app['rustyard_id']} to {meta['version']}",
        title=f"chore(registry): update {app['rustyard_id']} to {meta['version']}",
        body=body,
        work=work,
    )


def publish_flathub(manifests: Path, meta: dict[str, Any], config: dict[str, Any], env: dict[str, str], work: Path):
    return (
        "skipped",
        "initial_submission_manual",
        "https://github.com/flathub/flathub",
        "Flathub requires an initial manual submission/review of the prepared source build manifest; "
        "routine builds stay in the Flathub app repository.",
    )


def publish_nix(manifests: Path, meta: dict[str, Any], config: dict[str, Any], env: dict[str, str], work: Path):
    return (
        "skipped",
        "upstream_review_manual",
        f"https://github.com/{config['destinations']['nix']['repository']}",
        "nixpkgs requires a reviewed pull request with a successful sandboxed Nix build; generated derivation is prepared in the artifact.",
    )


def publish_crates_io(manifests: Path, meta: dict[str, Any], config: dict[str, Any], env: dict[str, str], work: Path):
    if env.get("ENABLE_CRATES_IO_PUBLISH", "") != "true":
        return (
            "skipped",
            "disabled",
            None,
            "crates.io publishing is disabled: AegisPQ depends on unpublished workspace path crates; "
            "`cargo install aegispq` is not supported yet.",
        )
    return (
        "skipped",
        "disabled",
        None,
        "crates.io publishing remains disabled even with ENABLE_CRATES_IO_PUBLISH=true because workspace "
        "crate publication has not passed dry-run checks.",
    )


ADAPTERS = {
    "winget": publish_winget,
    "scoop": publish_scoop,
    "chocolatey": publish_chocolatey,
    "homebrew": publish_homebrew,
    "flathub": publish_flathub,
    "aur": publish_aur,
    "nix": publish_nix,
    "rustyard": publish_rustyard,
    "crates_io": publish_crates_io,
}


def main(argv: list[str] | None = None) -> int:
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("manager", choices=sorted(ADAPTERS))
    parser.add_argument("--manifests", required=True)
    parser.add_argument("--metadata", required=True)
    parser.add_argument("--config", default="packaging/config.json")
    parser.add_argument("--status-out", required=True)
    args = parser.parse_args(argv)

    config = load_config(args.config)
    meta = json.loads(Path(args.metadata).read_text(encoding="utf-8"))
    manifests = Path(args.manifests).resolve()
    status_path = Path(args.status_out)
    adapter = ADAPTERS[args.manager]
    try:
        with tempfile.TemporaryDirectory(prefix=f"aegispq-{args.manager}-") as temp:
            status, stage, url, error = adapter(manifests, meta, config, os.environ, Path(temp))
    except Exception as exc:  # noqa: BLE001 - report adapter failures without failing the release
        status, stage, url, error = "failed", "publish_error", None, str(exc)
    write_status(status_path, args.manager, status, stage, url, error)
    print(f"{args.manager}: {status} ({stage})" + (f" - {error}" if error else ""))
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
