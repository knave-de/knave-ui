# Releasing `knave-ui`

This repository ships three workspace crates together at the same version (`knave-ui`, `knave-renderer`, and `knave-app`) using a two-stage release pipeline:

## Stage 1: Nightly prereleases (GitHub only)

- **Workflow**: [`.github/workflows/nightly.yml`](../.github/workflows/nightly.yml)
- **Triggers**: Daily at `02:00 UTC` (when `master` has commits newer than the `nightly` tag) or manually via **Actions → Nightly Release → Run workflow**.
- **Behavior**: Runs the full CI check suite, builds a release `widget-gallery` binary tarball (`knave-ui-nightly-linux-x86_64.tar.gz`) + `SHA256SUMS.txt`, force-updates the `nightly` tag to `master`, and publishes a GitHub **Pre-release**.
- **Does NOT publish to crates.io**.

## Stage 2: Normal releases (crates.io + GitHub Release)

- **Workflow**: [`.github/workflows/release.yml`](../.github/workflows/release.yml)
- **Trigger**: Pushing a version tag matching `v*.*.*` (for example `v0.0.1`).
- **One-time setup**: Add a `CARGO_REGISTRY_TOKEN` secret in GitHub repository settings (**Settings → Secrets and variables → Actions**) with publish scope for `knave-ui`, `knave-renderer`, and `knave-app`.
- **Single-trigger behavior**:
  1. Verifies the tag matches `vX.Y.Z`, matches `version` across all workspace crates, and `CARGO_REGISTRY_TOKEN` is configured.
  2. Runs `check-dependency-boundary.py`, `cargo fmt`, `cargo clippy`, `cargo test --workspace --locked`, `cargo test --workspace --examples --locked`, `cargo doc`, and `cargo package` verification.
  3. Builds `knave-ui-${TAG}-linux-x86_64.tar.gz` (`widget-gallery` + `README.md`, `LICENSE`, `CHANGELOG.md`) and `SHA256SUMS.txt`.
  4. Publishes crates in dependency order (`knave-ui` → sparse index wait → `knave-renderer` → sparse index wait → `knave-app`), skipping any crate already published at `X.Y.Z`.
  5. Creates the GitHub Release using the matching `## [X.Y.Z]` section from `CHANGELOG.md` and attaches the tarball and checksums.

## Release checklist

1. Create a release preparation branch from `master` (never work directly on `master`).
2. Bump `[workspace.package].version` and internal `[workspace.dependencies]` versions (`knave-ui`, `knave-renderer`) in `Cargo.toml`.
3. Move entries from `## [Unreleased]` in `CHANGELOG.md` into `## [X.Y.Z] - YYYY-MM-DD` and update comparison links at the bottom of `CHANGELOG.md`.
4. Run all local checks and `cargo package --workspace --locked` after committing.
5. Open and merge the PR into `master` via squash merge.
6. Tag `master` and push the tag:
   ```sh
   git checkout master && git pull --ff-only
   git tag -a v0.0.1 -m "Release v0.0.1"
   git push origin v0.0.1
   ```
