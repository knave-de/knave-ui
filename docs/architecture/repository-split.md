# Standalone UI and renderer repository

> **Note:** This is a contributor architecture note. Application developer documentation lives on the [Knave UI documentation site](https://knave-de.github.io/ui/overview/).

## Ownership and dependency graph

The `knave-ui` repository owns three published crates, their examples, and their architecture notes:

- **`knave-ui`**: Logical geometry, paint styles, ordered `DisplayList`s, retained `Scene` toolkit, bounded CSS cascade, bundled fonts, and Tabler/SVG icon support.
- **`knave-renderer`**: `wgpu` 2D painter (`WgpuPainter`), SDF rounded shapes, image/icon caches, isolated group-opacity compositing, and Cosmic Text / Glyphon text shaping and rendering.
- **`knave-app`**: Standalone `winit` + `wgpu` single-window application host (and interactive `widget-gallery` / `opacity-demo` examples).

```text
knave (compositor & shell) ──▶ knave-renderer ──▶ knave-ui
knave-app (standalone host) ─┘                  ▲
standalone apps ────────────────────────────────┘
```

Desktop surfaces, Wayland layer-shell integration, and desktop assets live in [Knave Desktop](https://github.com/knave-de/knave). Standalone utility apps (such as [Knave Settings](https://github.com/knave-de/knave-settings) and [Notes](https://github.com/knave-de/knave-notepad)) depend on published `knave-ui` and `knave-app` releases.

See [Desktop presentation boundary](desktop-boundary.md) for the crate boundary rule enforced by `scripts/check-dependency-boundary.py`.
