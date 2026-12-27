# Standalone applications and widget gallery

> **Note:** This is a contributor architecture note. For user-facing application guides, see [Application Model](https://knave-de.github.io/ui/application-model/) and [Getting Started](https://knave-de.github.io/ui/getting-started/) on the Knave documentation site.

## Host architecture

`knave-app` owns `winit` + `wgpu` application hosting and composes `knave-ui` and `knave-renderer` without introducing desktop-service dependencies into those lower-level crates. The `widget-gallery` and `opacity-demo` examples demonstrate the same public `knave_app::Application` API consumed by standalone applications (such as [Knave Settings](https://github.com/knave-de/knave-settings) and [Notes](https://github.com/knave-de/knave-notepad)).

Applications retain their own `Scene`, implement `Application::scene` and `Application::action(&mut self, action, ctx)`, and optionally handle `ready`, `input`, `shortcut`, `key_event`, `paint`, `close_requested`, `after_action`, `wake`, `shutdown`, `file_dropped`, `theme_changed`, `theme_policy_changed`, `refresh_theme`, and `clipboard_error`.

- **Window & input context**: `AppContext<'_>` provides title control, clean shutdown (`ctx.close()`), window sizing/state (`set_resizable`, `set_min_size`, `set_max_size`, `set_maximized`, `set_minimized`, `set_fullscreen`, `set_window_icon`), clipboard helpers, redraw requests, and `WakeHandle` for background threads.
- **Several windows**: `ctx.open_window()` returns a `WindowKey` and opens a window with the same `WindowOptions` after the callback returns. All windows share one `Application` and event loop. The host calls `activate_window(key)` whenever the following callbacks concern a different window, and `scene()` must then return that window's scene; a new window is activated before its `ready`. `ctx.close()` closes only the current window, `window_closed(key)` follows, and the application exits after the last one. New windows adopt the theme in use, and theme updates reach every window. Call `ctx.request_redraw_all()` after changing state that several windows show.
- **Application-edited content**: Views that are not scene widgets, such as a document editor, handle `input` (text, paste, IME composition, focus, keys, and pointer, before the scene), draw in `paint` with the renderer's text measurer, and return their caret from `ime_cursor_area` to enable IME. Consuming `Input::Key` in `input` leaves the key's `Input::Text` to be delivered; consume the key in `shortcut` to suppress both.
- **Coordinates & scrolling**: Input and layout use logical pixels; the host scales display commands and clips to physical pixels. `winit` reports content-motion scroll deltas while `Scene` expects scroll offsets, so the host negates both axes once, converts physical deltas to logical pixels, and uses 40 logical pixels per line delta.
- **Linux window identity & Wayland EGL**: On Linux (`cfg(target_os = "linux")`), `WindowOptions::app_id` / `Application::app_id` sets Wayland `app_id` and X11 `WM_CLASS`. Window decorations remain `winit`-negotiated unless disabled via `WindowOptions::decorations(false)`. On Wayland, `knave_renderer::window_gpu` tries hardware EGL on the window's display first before probing Vulkan adapters.
- **Keyboard routing**: Each key goes to `Application::shortcut` first, then the retained scene (focused widget), then `Application::key_event`. Focused widgets consume navigation keys (a table uses `Left`/`Right` for its active column regardless of modifiers), so app-wide bindings such as history navigation belong in `shortcut`; `key_event` is a fallback for keys nothing else used.
- **Clipboard & IME**: Host handles `Action::Copy`, `Action::Cut`, and `Action::RequestPaste` (`Input::PasteTo`) before delivering actions to the application. On Wayland, `smithay-clipboard` runs one event-driven worker joined cleanly on drop; other platforms use `arboard`. IME preedit/commit, surrounding-text deletion, password purpose hints, and caret geometry are bridged via `Scene::text_input_state()`.
- **Idle & lifecycle**: The event loop uses `ControlFlow::Wait`, waking only for input, theme/wake signals, `Scene::next_wakeup()` animation/toast deadlines, or the application's own `wake_at()` deadline, which runs `wake`. `shutdown` runs once after the last window closes.

## Theme providers

- **`run`**: On Linux, reads `org.freedesktop.portal.Settings` (`org.freedesktop.appearance` / `color-scheme`) before the first frame and subscribes to `SettingChanged` for live updates while keeping contrast, chroma, and application CSS intact.
- **`run_unthemed`**: Opts out of desktop theme tracking and preserves the scene's initial theme.
- **`run_with_theme_provider`**: Accepts an `Arc<dyn ThemeProvider>` returning `ThemeSelection { policy, stylesheet }` and `watch_paths()`. On Linux, `inotify` watches those paths and reloads live on changes; invalid reloads retain the active scene styles.

```rust
use std::{path::PathBuf, sync::Arc};
use knave_app::{ThemeProvider, ThemeSelection, run_with_theme_provider};
use knave_ui::toolkit::{Chroma, Contrast, Theme, ThemePolicy};

struct AppTheme { css: PathBuf }

impl ThemeProvider for AppTheme {
    fn load(&self) -> Result<ThemeSelection, String> {
        let stylesheet = knave_ui::toolkit::theme_file::load_css(&self.css)
            .map_err(|error| error.to_string())?
            .unwrap_or_default();
        Ok(ThemeSelection::new(
            ThemePolicy::new(Theme::Dark, Contrast::Standard, Chroma::FullColor),
            stylesheet,
        ))
    }

    fn watch_paths(&self) -> Vec<PathBuf> { vec![self.css.clone()] }
}
```

## Verification

Debug builds can capture the frame an application actually draws, which helps where the display server cannot screenshot Vulkan output. Start the application with `KNAVE_APP_CAPTURE_REQUEST=/path/request`, write an absolute PNG path into that file, and cause a redraw. The next frame drawn by any window is written and the request file removed.

Run workspace formatting, clippy, unit/example/doc tests, and exercise `cargo run -p knave-app --example widget-gallery --locked` on a live Wayland or X11 session (click/keyboard activation, text editing, clipboard, menus, popups, scrolling, resizing, and idle CPU).
