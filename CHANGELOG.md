# Changelog

All notable changes to `knave-ui`, `knave-renderer`, and `knave-app` will be documented in this file.

The format is based on [Keep a Changelog](https://keepachangelog.com/en/1.1.0/), and this project adheres to [Semantic Versioning](https://semver.org/spec/v2.0.0.html).

## [Unreleased]

## [0.0.8] - 2026-12-29

### Changed
- Share sidebar hover and selection styles, and improve selected text and disabled control contrast.

### Fixed
- Reserve scrollbar space only when vertical content overflows.

## [0.0.7] - 2026-12-28

### Changed
- The renderer now uses bundled Inter Regular and Bold for `sans-serif`. Explicit `Poppins` requests and the existing Poppins font constants remain available. Applications using the default family should check line wrapping and fixed-width controls.

## [0.0.6] - 2026-12-27

### Added
- `knave-app` applications can open more windows with `AppContext::open_window`. `Application::activate_window` and `window_closed` report which `WindowKey` callbacks concern, `AppContext::request_redraw_all` repaints every window, and closing the last window exits. Applications that never open a second window are unaffected.
- `Application::input` sees every input before the scene, including committed text, pasted text, and IME composition, so applications can edit their own content. The default forwards to `Application::pointer`.
- `Application::paint` appends display commands with access to the renderer's text measurer. The default appends `Application::overlay`.
- `Application::ime_cursor_area` enables IME input for text the application edits itself.
- `Application::wake_at` schedules `wake` for a deadline, and `Application::shutdown` runs after the last window closes.
- Debug builds of `knave-app` applications write the next frame to a PNG on request through `KNAVE_APP_CAPTURE_REQUEST`.

## [0.0.4] - 2026-12-23

### Fixed
- Single-line `TextInput` and `ComboBox` keep their layout bounds covering the full text clip when scrolled horizontally, preventing clipped tails and vanished text (#44).
- Overflowing center- and end-aligned single-line inputs measure at their actual field width and switch to start alignment so glyphs, carets, selection, and hit-testing stay aligned (#44).
- Contiguous same-line `text-selection` highlights are merged into one rectangle per line to eliminate subpixel vertical gaps, and centered/end-aligned hard breaks and soft wraps no longer stretch selection bars across the empty right margin (#44).

## [0.0.3] - 2026-12-19

### Added
- Opt-in Linux file drag handling and portal dialog parenting in the `knave-app` host, with bounded drag transfer workers (#42).
- Drag sources can carry a preview image shown in the drag ghost, and the active ghost label updates for the same payload; hosts can read it with `drag_preview()`.
- `Application::shortcut` in `knave-app`, called for every key before the retained scene, so app-wide shortcuts (for example `Ctrl+Left`/`Ctrl+Right` history navigation) keep working while a focused table or text field would otherwise consume them. Returning `true` skips the scene, `key_event`, and text insertion.

### Changed
- Menus fit their rows up to the window height, separate labels from right-aligned shortcut hints with a tab, inset row highlights, and hit-test the drawn rows (#41).
- Styles are invalidated only for changed nodes and their descendants, computed custom properties are shared with descendants, ellipsized labels are cached, and hover is re-resolved after layout.
- The renderer keeps a scene's text layouts in a cache sized from `MAX_ELEMENTS` with a 32 MiB ceiling, reducing text reshaping during rebuilds.

### Fixed
- Tooltips are measured at the 280px wrap limit and sized to their widest line (#40).

## [0.0.2] - 2026-12-14

### Added
- Complete rustdoc coverage across all public items in `knave-ui`, `knave-renderer`, and `knave-app`, enforced with `#![warn(missing_docs)]` and `RUSTDOCFLAGS="-D warnings"`.
- Automated CI and release validation script (`scripts/check-docs-and-metadata.py`) enforcing absolute URLs in `README.md`, valid Cargo manifest links, valid `docs/` links, and `missing_docs` checks, plus `cargo test --doc --workspace --locked`.
- Captured `widget-gallery` showcase screenshot (`docs/assets/widget-gallery.png`) embedded in `README.md` and synced with `knave-de.github.io`.

### Changed
- Pointed Cargo `homepage` (`https://knave-de.github.io/`) and `documentation` (`https://knave-de.github.io/ui/overview/`) across all workspace crates to the official Knave documentation site, and added documentation links to generated GitHub Release notes.
- Redesigned `README.md` for GitHub and crates.io with badges, widget-gallery preview, crate overview table, runnable `0.0.2` quickstart, and structured links to `knave-de.github.io` and `docs.rs`.
- Refreshed `docs/architecture/*.md` and `docs/releasing.md` to remove outdated extraction/migration notes and cross-link `knave-de.github.io`.
- Retired the legacy nightly release workflow (#34).

### Fixed
- Try hardware EGL on the window's Wayland display before probing Vulkan devices in `knave_renderer::window_gpu`, avoiding unnecessary discrete GPU wakeups on hybrid laptops (#33).
- Replaced all broken relative and legacy URLs in published crates.io `README.md` files with verified absolute links.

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

[Unreleased]: https://github.com/knave-de/knave-ui/compare/v0.0.7...HEAD
[0.0.7]: https://github.com/knave-de/knave-ui/compare/v0.0.6...v0.0.7
[0.0.6]: https://github.com/knave-de/knave-ui/compare/v0.0.5...v0.0.6
[0.0.4]: https://github.com/knave-de/knave-ui/compare/v0.0.3...v0.0.4
[0.0.3]: https://github.com/knave-de/knave-ui/compare/v0.0.2...v0.0.3
[0.0.2]: https://github.com/knave-de/knave-ui/compare/v0.0.1...v0.0.2
[0.0.1]: https://github.com/knave-de/knave-ui/releases/tag/v0.0.1
