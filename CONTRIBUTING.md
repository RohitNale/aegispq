# Contributing to AegisPQ

Thanks for considering a contribution.

## Before you start

- For a substantial change, open an issue or discussion first so scope and approach can be agreed.
- Do not include real SSH keys, vault files, passwords, tokens, personal configuration, or private host data in issues, tests, screenshots, or commits.
- Keep changes focused and describe user-visible behavior, security implications, and known limitations.
- Do not copy code, documentation, artwork, or other assets from another project unless its license permits the use and all required notices are retained.

## Development setup

AegisPQ is a Rust 2024 workspace. Install a current Rust toolchain and the platform build prerequisites described in the [README](README.md#run-and-build).

Before submitting, run:

```powershell
cargo fmt --all -- --check
cargo test --workspace
cargo clippy --workspace --all-targets -- -D warnings
```

If you change runtime behavior, add or update focused tests. If a command cannot run on your platform, state that in the pull request.

## Pull requests

- Use a clear title and explain the problem, approach, and relevant trade-offs.
- Link related issues and include manual verification steps for UI changes.
- Update user documentation and the changelog for user-visible changes.
- Keep generated files, build output, local configuration, and secrets out of the pull request.
- Do not claim a security property that the implementation or tests do not establish.

## Licensing

By submitting a contribution, you confirm that you have the right to submit it and agree that it may be distributed under the repository's [MIT License](LICENSE). You retain copyright in your contribution; no separate contributor agreement is currently required. Include any third-party notices required for material you contribute.

## Security issues

Do not report vulnerabilities in a public issue. Follow the private process in [SECURITY.md](SECURITY.md).
