# Releasing `knave-ui`

This repository ships three workspace crates together at the same version (`knave-ui`, `knave-renderer`, and `knave-app`) via tagged releases to [crates.io](https://crates.io/crates/knave-ui) and GitHub Releases, documented on [knave-de.github.io](https://knave-de.github.io/ui/overview/).

## Release workflow (crates.io + GitHub Release)

- **Workflow**: [`.github/workflows/release.yml`](../.github/workflows/release.yml)
- **Trigger**: Pushing a version tag matching `v*.*.*` (for example `v0.0.3`).
- **One-time setup**: Add a `CARGO_REGISTRY_TOKEN` secret in GitHub repository settings (**Settings → Secrets and variables → Actions**) with publish scope for `knave-ui`, `knave-renderer`, and `knave-app`.
- **Behavior**:
  1. Verifies the tag matches `vX.Y.Z`, matches `version` across all workspace crates, and `CARGO_REGISTRY_TOKEN` is configured.
  2. Runs `check-dependency-boundary.py`, `check-docs-and-metadata.py`, `cargo fmt`, `cargo clippy`, `cargo test --workspace --locked`, `cargo test --workspace --examples --locked`, `cargo test --doc --workspace --locked`, `cargo doc`, and `cargo package` verification.
  3. Builds `knave-ui-${TAG}-linux-x86_64.tar.gz` (`widget-gallery` + `README.md`, `LICENSE`, `CHANGELOG.md`) and `SHA256SUMS.txt`.
  4. Publishes crates in dependency order (`knave-ui` → sparse index wait → `knave-renderer` → sparse index wait → `knave-app`), skipping any crate already published at `X.Y.Z`.
  5. Creates the GitHub Release using the matching `## [X.Y.Z]` section from `CHANGELOG.md`, links to `knave-de.github.io`, crates.io, and docs.rs, and attaches the tarball and checksums.

## Release checklist

1. Create a release preparation branch from `master` (never work directly on `master`).
2. Bump `[workspace.package].version` and internal `[workspace.dependencies]` versions (`knave-ui`, `knave-renderer`) in `Cargo.toml`, and update version examples in `README.md`.
3. Move entries from `## [Unreleased]` in `CHANGELOG.md` into `## [X.Y.Z] - YYYY-MM-DD` and update comparison links at the bottom of `CHANGELOG.md`.
4. Run all local checks and `cargo package --workspace --locked` after committing:
   ```sh
   python3 scripts/check-dependency-boundary.py
   python3 scripts/check-docs-and-metadata.py
   cargo fmt --all -- --check
   cargo clippy --workspace --all-targets --locked -- -D warnings
   cargo test --workspace --locked
   cargo test --workspace --examples --locked
   cargo test --doc --workspace --locked
   RUSTDOCFLAGS="-D warnings" cargo doc --workspace --no-deps --locked
   cargo package --workspace --locked
   ```
5. Sync version snippets, screenshots, and crate links on [knave-de.github.io](https://github.com/knave-de/knave-de.github.io) so the documentation site matches the release.
6. Open and merge the PR into `master` via squash merge.
7. Tag `master` and push the tag:
   ```sh
   git checkout master && git pull --ff-only
   git tag -a v0.0.3 -m "Release v0.0.3"
   git push origin v0.0.3
   ```
