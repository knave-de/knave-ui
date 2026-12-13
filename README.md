# Knave UI

Reusable Rust UI toolkit, wgpu renderer, and standalone window host for Knave (`0.0.1`):

- **`knave-ui`**: Logical geometry, paint styles, ordered display lists, CSS-styled retained scene toolkit, bundled fonts (`Poppins`, `Noto Serif`, `JetBrains Mono`), and themed Tabler / SVG icons — with no GPU, Wayland, or desktop-service dependency.
- **`knave-renderer`**: wgpu-backed 2D renderer (`WgpuPainter`) and Cosmic Text / Glyphon text engine against `knave-ui` display lists, including isolated group-opacity compositing and CPU software-adapter fallback (Mesa lavapipe/llvmpipe).
- **`knave-app`**: Standalone single-window `winit` + `wgpu` application host with clipboard, IME, live desktop/file theme updates, window options, custom shortcuts, drag-and-drop file events, and background wake handles.

The renderer and host depend on `knave-ui`; `knave-ui` does not depend on `knave-renderer` or `knave-app`. Knave Shell (`knaveshell`) consumes `knave-ui` and `knave-renderer` directly and owns desktop surfaces, Wayland shell protocols, and desktop-service integration. The extracted crates originate from [Knave Shell revision 1cd6ac6](https://github.com/knave-de/knaveshell/tree/1cd6ac60f8e03edc110acf3629f468ad3385cb5f); their MIT copyright notice is retained in `LICENSE`.

## Using from crates.io

```toml
[dependencies]
knave-app = "0.0.1"
knave-ui = "0.0.1"
```

For headless or custom window hosting, depend directly on `knave-ui = "0.0.1"` and `knave-renderer = "0.0.1"`. Requires Rust **1.88** or newer (Edition 2024).

## Standalone apps and widget gallery

Run the interactive gallery in an existing Wayland or X11 desktop:

```sh
cargo run -p knave-app --example widget-gallery --locked
```

The gallery has Core, Layout, Navigation, Overlays, States, and Coverage pages. It distinguishes existing primitives, application compositions, and missing features, with side-by-side selection/disabled states and live focus/pressed/expanded states. Tab/Shift+Tab moves focus, `Ctrl+K` (`Cmd+K` on macOS) opens the command palette, `Ctrl+Q` (`Cmd+Q`) closes the window, and page switching preserves values and per-page scrolling. See the [coverage matrix](docs/architecture/widget-catalog.md) for details.

To review every page in both schemes without a window, set `KNAVE_GALLERY_CAPTURE_DIR` and run `cargo test -p knave-app --example widget-gallery --locked capture_pages`; it writes one PPM frame per page and scheme to that directory.

Try the CSS opacity comparison in a standalone window:

```sh
cargo run -p knave-app --example opacity-demo --locked
```

To build an app, implement `knave_app::Application` (`scene()` and `action(&mut self, action, ctx)` — plus optional `ready`, `key_event`, `close_requested`, `wake`, and `file_dropped` hooks) and launch it with:

- **`knave_app::run(title, [width, height], app)`**: Creates a window and, on Linux, reads and follows the desktop `org.freedesktop.portal.Settings` color-scheme preference.
- **`knave_app::run_unthemed(title, [width, height], app)`**: Opts out of desktop theme updates and keeps the scene's initial theme unchanged.
- **`knave_app::run_with_theme_provider(title, [width, height], app, provider)`**: Supplies an `Arc<dyn ThemeProvider>` that resolves application configuration into a `ThemeSelection` and lists paths to watch for live reloads.
- **`knave_app::run_with_options(options, app)`**: Accepts `WindowOptions` for min/max window sizes, resizability, maximization, decorations, `app_id` (Wayland & X11 `WM_CLASS`), window icon, and theme configuration.

See the [gallery source](crates/knave-app/examples/widget-gallery.rs) and [hosting architecture](docs/architecture/standalone-apps.md).

## Fonts and icons

- **Bundled fonts**: `knave-ui::fonts` ships `Poppins` (`sans-serif`), `Noto Serif` (`serif`), and `JetBrains Mono` (`monospace`), loaded automatically by `knave-renderer`. Applications can also select installed system fonts via `TextStyle` or CSS `font-family`.
- **Icons**: `TablerIcon::named` provides 19 curated themed Tabler icons (`outline` / `filled`) rasterized cleanly at device pixel scale. For arbitrary application icons or artwork, `UiImage::from_svg` rasterizes caller-supplied SVG strings via `resvg`, and `UiImage::from_rgba` accepts raw RGBA8 bitmaps.
- **Overflow truncation**: Set `.ellipsize(true)` on elements (`Text`, `Toast`, `Button`, `Selectable`, `Link`, `Checkbox`, `MixedCheckbox`, `Toggle`, `Dropdown`, `Menu`, `ContextMenu`, `Disclosure`, `Draggable`) for grapheme-aware `…` truncation.

## Build and verification

```sh
python3 scripts/check-dependency-boundary.py
cargo fmt --all -- --check
cargo clippy --workspace --all-targets --locked -- -D warnings
cargo test --workspace --locked
cargo test --workspace --examples --locked
RUSTDOCFLAGS="-D warnings" cargo doc --workspace --no-deps --locked
cargo build --workspace --release --locked
```

GPU readback tests need a working Vulkan adapter (Mesa lavapipe/llvmpipe software rendering is supported) and system fonts. Set `KNAVE_RENDERER_TEST_FRAME` or `KNAVE_RENDERER_GALLERY_FRAME` to save their rendered frames.

For coordinated work across Knave repositories, keep `knave`, `knave-ui`, `knaveshell`, `villain`, and `xdg-desktop-portal-knave` as siblings and use Knave's [managed workspace flow](https://github.com/knave-de/knave/blob/master/docs/dev-workflow.md).

See [renderer architecture](docs/architecture/renderer-foundation.md), [scene toolkit](docs/architecture/scene-toolkit.md), [component catalog](docs/architecture/widget-catalog.md), [theme selector reference](docs/architecture/theme-selectors.md), and [releasing guide](docs/releasing.md).

## Current scope and limitations

- **Platform target**: `knave-ui` and `knave-renderer` are Linux-first and portable across `wgpu` targets, while `knave-app`'s live Settings portal theme sync, `inotify` theme-file watching, and Wayland/X11 `app_id` assignment are currently implemented for Linux (`cfg(target_os = "linux")`).
- **Accessibility**: `Scene::accessibility()` provides a renderer-independent semantic tree (`Role`, names, descriptions, bounds, relationships, states) for hosts to adapt; the toolkit does not install an operating-system accessibility bridge itself.
- **Animations & transitions**: Scene-owned feedback animation (spinners, indeterminate progress bars) and toast expiry timers are supported with bounded wakeups; general CSS property transitions/interpolations are not implemented.
- **API stability (`0.0.x`)**: Public extensible enums and structs are marked `#[non_exhaustive]` ahead of `0.1.0`, though `0.0.x` releases may still include breaking API refinements as Knave apps stabilize.

## Licensing

- Library source code (`knave-ui`, `knave-renderer`, `knave-app`) and bundled Tabler icon SVGs (`crates/knave-ui/assets/tabler/`) are licensed under the **MIT License** ([LICENSE](LICENSE), [crates/knave-ui/assets/tabler/LICENSE](crates/knave-ui/assets/tabler/LICENSE)).
- Bundled fonts in `crates/knave-ui/assets/fonts/` (`Poppins`, `Noto Serif`, `JetBrains Mono`) are licensed under the **SIL Open Font License 1.1** (`OFL-1.1`); see the accompanying `OFL-*.txt` files. Accordingly, `knave-ui` declares `MIT AND OFL-1.1`.
