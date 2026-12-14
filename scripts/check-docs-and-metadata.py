#!/usr/bin/env python3
"""Validate crate metadata, documentation links, and missing_docs enforcement."""

from __future__ import annotations

import pathlib
import re
import tomllib

ROOT = pathlib.Path(__file__).resolve().parent.parent
EXPECTED_HOMEPAGE = "https://knave-de.github.io/"
EXPECTED_DOCUMENTATION = "https://knave-de.github.io/ui/overview/"
EXPECTED_REPOSITORY = "https://github.com/knave-de/knave-ui"
EXPECTED_README = "README.md"
BANNED_URLS = (
    "knave-de/knaveshell",
    "knave/blob/master/docs/dev-workflow.md",
)
CRATES = ("knave-ui", "knave-renderer", "knave-app")


def strip_fenced_code(markdown: str) -> str:
    return re.sub(r"^```.*?^```", "", markdown, flags=re.MULTILINE | re.DOTALL)


def resolve_pkg_field(pkg: dict, ws_pkg: dict, key: str):
    val = pkg.get(key)
    if val == {"workspace": True}:
        return ws_pkg.get(key)
    return val


def check_cargo_metadata() -> str:
    root_manifest = tomllib.loads((ROOT / "Cargo.toml").read_text(encoding="utf-8"))
    ws = root_manifest.get("workspace", {})
    ws_pkg = ws.get("package", {})
    version = ws_pkg.get("version")
    if not isinstance(version, str) or not version:
        raise SystemExit("Cargo.toml [workspace.package].version must be a non-empty string")

    checks = {
        "homepage": EXPECTED_HOMEPAGE,
        "documentation": EXPECTED_DOCUMENTATION,
        "repository": EXPECTED_REPOSITORY,
        "readme": EXPECTED_README,
    }
    for key, expected in checks.items():
        if ws_pkg.get(key) != expected:
            raise SystemExit(
                f"Cargo.toml [workspace.package].{key} is {ws_pkg.get(key)!r}, expected {expected!r}"
            )

    ws_deps = ws.get("dependencies", {})
    for dep in ("knave-ui", "knave-renderer"):
        entry = ws_deps.get(dep)
        dep_ver = entry.get("version") if isinstance(entry, dict) else entry
        if dep_ver != version:
            raise SystemExit(
                f"Cargo.toml [workspace.dependencies].{dep} version {dep_ver!r} != {version!r}"
            )

    for crate in CRATES:
        manifest_path = ROOT / "crates" / crate / "Cargo.toml"
        manifest = tomllib.loads(manifest_path.read_text(encoding="utf-8"))
        pkg = manifest.get("package", {})
        if resolve_pkg_field(pkg, ws_pkg, "version") != version:
            raise SystemExit(f"{manifest_path} version does not match workspace version {version!r}")
        for key, expected in checks.items():
            actual = resolve_pkg_field(pkg, ws_pkg, key)
            if actual != expected:
                raise SystemExit(
                    f"{manifest_path} package.{key} is {actual!r}, expected {expected!r}"
                )
        for required in ("description", "license", "keywords", "categories"):
            actual = resolve_pkg_field(pkg, ws_pkg, required)
            if not actual:
                raise SystemExit(f"{manifest_path} package.{required} must be non-empty")

    return version


def check_readme(version: str) -> None:
    readme_path = ROOT / "README.md"
    raw = readme_path.read_text(encoding="utf-8")
    for banned in BANNED_URLS:
        if banned in raw:
            raise SystemExit(f"README.md contains banned legacy link fragment: {banned!r}")
    for required in (EXPECTED_DOCUMENTATION, "https://docs.rs/knave-ui"):
        if required not in raw:
            raise SystemExit(f"README.md must link to {required!r}")
    for dep in ("knave-app", "knave-ui"):
        expected_snippet = f'{dep} = "{version}"'
        if expected_snippet not in raw:
            raise SystemExit(f"README.md quickstart must reference {expected_snippet!r}")

    text = strip_fenced_code(raw)
    for target in re.findall(r"!?\[[^\]]*\]\(([^)]+)\)", text):
        target = target.strip()
        if not target.startswith("https://"):
            raise SystemExit(
                f"README.md link {target!r} must be an absolute https:// URL (crates.io breaks relative links)"
            )
    for attr in re.findall(r'(?:href|src)\s*=\s*["\']([^"\']+)["\']', text, flags=re.IGNORECASE):
        if not attr.startswith("https://"):
            raise SystemExit(f"README.md HTML target {attr!r} must be an absolute https:// URL")


def check_docs() -> None:
    for path in sorted((ROOT / "docs").rglob("*.md")):
        raw = path.read_text(encoding="utf-8")
        for banned in BANNED_URLS:
            if banned in raw:
                raise SystemExit(f"{path.relative_to(ROOT)} contains banned legacy URL: {banned!r}")
        text = strip_fenced_code(raw)
        for target in re.findall(r"!?\[[^\]]*\]\(([^)]+)\)", text):
            target = target.strip()
            if target.startswith(("https://", "http://", "#")):
                continue
            target_file = target.split("#", 1)[0]
            if not target_file:
                continue
            resolved = (path.parent / target_file).resolve()
            if not resolved.exists():
                raise SystemExit(
                    f"{path.relative_to(ROOT)} has broken relative link {target!r} -> {resolved}"
                )


def check_missing_docs_lint() -> None:
    for crate in CRATES:
        lib_rs = ROOT / "crates" / crate / "src" / "lib.rs"
        text = lib_rs.read_text(encoding="utf-8")
        if "#![warn(missing_docs)]" not in text:
            raise SystemExit(f"{lib_rs.relative_to(ROOT)} must enable #![warn(missing_docs)]")


def main() -> None:
    version = check_cargo_metadata()
    check_readme(version)
    check_docs()
    check_missing_docs_lint()
    print(f"Docs and Cargo metadata validation passed for version {version}.")


if __name__ == "__main__":
    main()
