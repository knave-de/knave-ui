# Desktop presentation boundary

> **Note:** This is a contributor architecture note. Application developer documentation lives on the [Knave UI documentation site](https://knave-de.github.io/ui/overview/).

## Overview

`knave-ui` and `knave-renderer` provide generic UI primitives, widgets, layout, CSS theming, and `wgpu` rendering with zero desktop-service or Wayland dependencies. Desktop shell projections—workspaces, status bar composition, window rules, desktop assets, and compositor/layer-shell hosting—belong in the [Knave Desktop](https://github.com/knave-de/knave) repository (`knave-shell-ui`).

## Dependency rule

- `knave-ui` depends on no GPU, Wayland, or desktop-service crates (`resvg` and `unicode-segmentation` only, plus `rustix` on Linux for file watching).
- `knave-renderer` depends on `knave-ui`, `wgpu`, `glyphon`, and `bytemuck`.
- `knave-app` depends on `knave-ui` and `knave-renderer` for standalone `winit` application hosting.
- `knave` desktop crates consume `knave-ui` and `knave-renderer` directly, implementing `UiScene` / shell projections in `knave-shell-ui`.

Run `python3 scripts/check-dependency-boundary.py` to verify that no reusable UI crate or dev-dependency pulls in desktop-service packages.
