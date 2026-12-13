# Changelog

All notable changes to `knave-ui`, `knave-renderer`, and `knave-app` will be documented in this file.

The format is based on [Keep a Changelog](https://keepachangelog.com/en/1.1.0/), and this project adheres to [Semantic Versioning](https://semver.org/spec/v2.0.0.html).

## [Unreleased]

## [0.0.1] - 2026-12-13

Initial crates.io and GitHub release of `knave-ui`, `knave-renderer`, and `knave-app`.

### Added
- **`knave-ui` (`0.0.1`)**:
  - Renderer-independent logical geometry, paint styles, and ordered `DisplayList` / `DisplayListBuilder` (with `Display` and `std::error::Error` for `DisplayListBuildError`).
  - Retained `Scene` toolkit with layout (`Row`, `Column`, `Grid`, `Overlay`, `Justify`, `min_width`/`max_width`/`min_height`/`max_height`, `Element::spacer`), CSS cascade (`dark`, `light`, `high-contrast`, `monochrome` profiles, variables, borders, outlines, shadows, isolated group opacity), roving-focus groups, virtualized-paint collections (`List`, `IconGrid`, `Tree`, `Table`), drag-and-drop, modal/non-modal popups, context menus, semantic accessibility snapshots, and bounded validation limits.
  - Text editing (`TextEdit`) with grapheme-boundary editing, placeholder support (`text-placeholder` CSS part and semantic description), undo/redo history, Unicode word navigation/deletion, double/triple-click selection, `PageUp`/`PageDown` navigation and wheel scrolling in multiline fields, masked password handling, and `InputMode::{Text, Password, Multiline, Search, Numeric}`.
  - Opt-in label truncation with `Element::ellipsize` across text, toasts, buttons, checkboxes, toggles, links, selectables, menus, and disclosures.
  - Bundled `Poppins`, `Noto Serif`, and `JetBrains Mono` fonts (`knave_ui::fonts`), 19 curated themed Tabler icons (`TablerIcon`), and `UiImage::from_svg` for caller-supplied SVG rasterization.
  - `#[non_exhaustive]` attributes and fluent builder APIs on extensible enums/structs (`Element`, `Layout`, `InteractionState`, `Semantics`, `CollectionItem`, `Key::Character`, `EventResult::handled`).
- **`knave-renderer` (`0.0.1`)**:
  - Ordered `wgpu` 2D painter (`WgpuPainter`) with SDF rounded rectangles/borders/shadows, sRGB-aware image caching and device-scale icon rasterization, bounded offscreen group-opacity targets, Cosmic Text + Glyphon text measurement/rendering with encoded-sRGB blending on opaque targets, and deterministic GPU/CPU software-adapter selection (`select_adapter`).
- **`knave-app` (`0.0.1`)**:
  - Standalone `winit` + `wgpu` window host with `WindowOptions`, `AppContext` (dynamic title, close requests, resize/min/max/maximized/minimized/fullscreen/icon controls, clipboard, redraw requests, and `AppContext::headless` for tests), `KeyEvent` forwarding for unhandled shortcuts, `WakeHandle` for background threads, `file_dropped`, Wayland & X11 `app_id`, Wayland/desktop clipboard, IME bridge, Linux Settings portal theme sync, and `inotify` theme-file reloading.
  - Interactive `widget-gallery` and `opacity-demo` examples.

[Unreleased]: https://github.com/knave-de/knave-ui/compare/v0.0.1...HEAD
[0.0.1]: https://github.com/knave-de/knave-ui/releases/tag/v0.0.1
