# Retained scene toolkit

> **Note:** This is a contributor architecture note. Application developer guides live on the [Knave UI documentation site](https://knave-de.github.io/ui/overview/) and [`knave-ui` on docs.rs](https://docs.rs/knave-ui).

## Overview

`knave-ui::toolkit` owns layout, hit testing, focus, pointer capture, text editing, drag-and-drop, semantic accessibility snapshots, and display-list painting without GPU, Wayland, or desktop-service dependencies.

An application builds an `Element` tree with caller-assigned `ElementId`s inside a `Scene`. Containers (`Row`, `Column`, `Grid`, `Overlay`) lay out children using logical pixels, `Insets` padding/margins, `Length::{Px, Percent, Fill, Auto}` sizing, `Justify`, and rectangular clipping. Renderers implement `TextMeasurer` using the same Cosmic Text font system used for painting.

`Scene::event(Input)` processes pointer, scroll, keyboard, text, and IME inputs and returns `EventResult { redraw, action, handled }`. Hosts can forward unhandled shortcuts (`handled == false`) to application-level handlers. Explicit mutations (`insert`, `remove`, `set_widget`, `set_layout`, `set_style`, `set_enabled`, `set_visible`, `replace`) validate invariants atomically and retain focus, scroll, capture, and popup state by `ElementId`.

## Interaction contract

- Hover, pressed, selected, disabled, focused, captured, expanded, dragging, and drop-hovered are independent states. Buttons activate on pointer release over the original control; disabled or covering elements block background pointer delivery.
- `Tab`/`Shift+Tab` traverse enabled eligible controls; arrow keys navigate selection groups (`SelectionGroup`) and collections (`List`, `IconGrid`, `Tree`, `Table`). Keyboard activation ignores key repeat; text editing and slider increments allow repeat.
- Sliders support horizontal/vertical tracks, continuous/stepped ranges, thumb grab offsets, and opt-in wheel scrolling (`SliderScroll`). `Escape`, disabling, or removal cancels capture and restores the prior value.
- `Widget::Draggable` emits `DragStarted`/`DragMoved`/`DragFinished`. Application drag-and-drop (`Element::drag_source` / `Element::drop_target`) activates after four logical pixels, emits `DragBegan`/`DragOver`/`Drop`, stays within the active modal scope, and paints a scene ghost above popups.
- Dropdowns, menus, combo boxes, and context menus use stable option IDs, disabled rows, and separators; menus scroll within the scene viewport.
- Modal popups block background input and trap focus; `Escape` or outside clicks dismiss them and restore opener focus when eligible.
- `TextEdit` supports grapheme-boundary navigation, undo/redo (up to 128 states), Unicode word movement/deletion, double/triple-click selection, placeholder text, masked password fields, multiline `PageUp`/`PageDown` and wheel scroll, clipboard actions (`Copy`, `Cut { id, copied, text }`, `RequestPaste`), and IME preedit/commit.
- `Scene::cursor()` resolves pointer shapes (`CursorShape`) across hit targets, active captures, drag states, and explicit overrides (`Element::cursor` / `Scene::set_cursor`), re-evaluating stationary pointers after layout changes.

## Spacing, clipping, and wrapping

- `Layout::with_padding(Insets)` overrides uniform `padding`; `with_margin(Insets)` reserves outer non-collapsing space outside hit targets.
- `Layout::clip` selects `ClipMode::{Content, Bounds, Visible}` (scroll containers always clip to content). `Style::radii` overrides uniform `Style::radius`.
- `Element::text_wrap(TextWrap)` configures wrapping (`Word`, `WordOrGlyph`, or `None`). Buttons, selectable rows, drag labels, and dropdown/menu headings default to single-line (`None`) and can opt into wrapping; paragraphs and plain text default to `Word`.

## Rendering, bounds, and API stability

- Measurement, placement, and paint invalidation are tracked independently; hover and slider motion repaint without remeasuring or reshaping text.
- Retained scene bounds: `MAX_ELEMENTS = 2,048`, `MAX_DEPTH = 48`, `MAX_TEXT_BYTES = 16 KiB`, `MAX_MENU_ITEMS = 1,024`, `MAX_DROP_PAYLOADS = 1,024`, `MAX_LAYOUT_METRIC = 1,000,000.0` logical pixels. Collections hold up to `100,000` items and `1 MiB` of text with visible-row painting.
- Extensible public enums and structs carry `#[non_exhaustive]` ahead of `0.1.0`; prefer fluent builders (`Layout::new()`, `Element::new()`, `Semantics::new()`, `InteractionState::default()`, `CollectionItem::new()`).
- Verification covers interaction regressions (`interaction.rs`, `interaction_timing.rs`), CSS selector matching (`theme_selectors.rs`), and GPU readback (`knave-renderer`).
