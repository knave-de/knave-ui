# Retained scene toolkit

## Context and decision

Shell controls need layout, focus, capture, text editing and shared rendering
across an entire output. `knave-ui::toolkit` now owns those concerns without
Wayland, GPU or desktop-service dependencies. Desktop `UiScene` projections live in Shell's internal `knave-shell-ui` crate.

An application composes an `Element` tree with stable `ElementId`s into a
`Scene`. Rows, columns, grids and overlays use logical pixels, padding, gaps,
fixed/automatic/fill lengths and rectangular clipping. The renderer implements
`TextMeasurer` with the same Cosmic Text font system used for painting.
`TextSpan` supports inline color and weight in wrapped paragraphs.

`Scene::event` accepts ordered pointer, keyboard and text events and returns an
`EventResult` containing `redraw`, an optional typed `action`, and `handled`
(whether the scene consumed the event, letting window hosts forward unhandled
shortcuts such as `Key::Character('k')` with the primary modifier). Values live
in the scene; applications translate actions into service requests. `insert`,
`remove`, `set_widget`, `set_layout`, `set_style`, `set_enabled` and
`set_visible` are explicit mutation boundaries. Invalid insertions leave the
existing scene intact. Replacing a widget cancels its interaction; unrelated
structural changes retain focus, scroll, capture and popup state by ID.

## Interaction contract

- Hover, pressed, selected, disabled, focused, captured and expanded are
  independent states. Buttons activate on release over the original control.
  Disabled or covering elements block pointer delivery to elements below them.
- Tab/Shift+Tab traverse enabled controls. Arrows navigate spatially, except
  where a control consumes them. Keyboard activation ignores repeat; text
  editing and slider adjustment can repeat. Focused rows scroll into view.
- Sliders support horizontal/vertical tracks, continuous/stepped ranges and
  thumb grab offsets. Pointer motion emits changes; release commits. Escape,
  disabling or removal cancels capture and restores the original value.
- Drags start after four logical pixels, retain capture outside their bounds,
  and report start/move/finish/cancel. They move scene elements; application or
  compositor window dragging is a separate policy.
- Elements can opt into application drag and drop with `Element::drag_source`
  and `Element::drop_target`. A source carries an opaque `u64` payload and a
  short ghost label; a target can accept every payload or a bounded allowlist.
  On release, the nearest visible, enabled compatible target is reported by
  `Action::Drop`; the source subtree never targets itself and resolution stays
  inside the active modal scope. `Action::DragBegan`
  and `Action::DragOver` expose gesture and target changes, Escape or focus
  loss cancels, and releasing on empty space reports `target: None`. Targets
  match `:drop` (also `:drop-target`), sources match `:dragging`, and painting
  uses a scene ghost above popups. This is application payload transfer only;
  filesystem and compositor drag protocols remain host policy.
- Dropdowns and menus use stable option IDs, disabled rows and separators.
  Selection requires release on the pressed row; keyboard navigation skips
  unselectable rows. Menus scroll and stay within the scene viewport.
- Popups render above scene content. Modal popups block background input and
  trap focus; closing restores the opener if still eligible. Outside presses
  dismiss without activating background controls. These are scene popups,
  not separate native Wayland popup surfaces.
- Text editing uses grapheme boundaries, selection, undo/redo history (up to
  128 states), Unicode word navigation/deletion (`Ctrl`/`Cmd` + arrows/Backspace/Delete),
  double-click word selection, triple-click select-all, optional placeholder text,
  clipboard actions (`Ctrl`/`Cmd` + `A`/`C`/`X`/`V`), multiline `PageUp`/`PageDown`
  and wheel scrolling, and preedit/commit events. Glyph-derived carets interpolate
  within ligatures. `Action::Cut { id, copied, text }` reports the clipboard
  payload and resulting value together; consumers must copy `copied` and process
  `text` as a value change. Empty selections do not produce a cut. Copy remains
  `Action::Copy`. Enter and clipboard/undo shortcuts ignore key repeat; deletion,
  navigation and ordinary text entry continue to repeat.
  Full bidirectional selection fidelity and IME preedit cursor attributes are
  not complete. Tooltips are immediate and bounded; there is no idle timer.

Cursor appearance is renderer-independent. `Scene::cursor()` resolves the
current hit target, popup/menu state and pointer capture. Defaults are arrow,
hand, I-beam, horizontal/vertical adjustment, grab/grabbing and not-allowed.
`Element::cursor` and `Scene::set_cursor` provide explicit overrides including
move, diagonal resize, crosshair, wait/progress and intentional hiding. Passive
children inherit the nearest control/override; disabled targets and popup
backdrops do not expose background actions. Layout changes re-evaluate a
stationary pointer without requiring motion.

### Spacing, clipping and wheel parameters

`Layout::with_padding(Insets)` overrides the existing uniform `padding` value;
`with_margin(Insets)` adds non-collapsing space outside the element. Insets have
independent top/right/bottom/left values and `all`/`symmetric` constructors.
Margins participate in row, column and grid allocation but are not hit targets.
Scroll content retains its measured height, including automatic-size grids.

`Layout::clip` selects rectangular child clipping to `Content` (the default),
`Bounds`, or `Visible` overflow. Ancestor and output clips still apply; scroll
containers always clip to their content area. These options do not provide
rounded or arbitrary-path masks. `Style::radii` optionally overrides all four
corners; otherwise a custom background retains its own `ShapePaint::radii`, and
standard controls use the existing uniform `Style::radius`.

Sliders opt in with `slider.with_scroll(Some(SliderScroll {
pixels_per_step: 40.0, inverted: false }))?`; `None` disables wheel adjustment.
Up increases the value by default. Each configured delta unit applies one
slider step, or one percent of the range for continuous sliders. Stepped sliders
accumulate small deltas. Enabled sliders consume scrolling even at endpoints;
disabled wheel handling lets the parent scroll. Changes emit `ValueCommitted`
and repaint without remeasurement. Checkboxes render the Unicode checkmark ✓.

These are workspace-internal source API additions: exhaustive `Layout` and
`Style` literals need the new fields or `..Default::default()`. Existing uniform
padding/radius values and `Slider::new` calls remain supported. No protocol or
configuration migration is involved. Revert the spacing/control change as one
slice to roll back; it has no persisted state.

### Text wrapping

`Element::text_wrap(TextWrap)` configures plain text, rich paragraphs and control
labels; `Scene::set_style` can change `style.text.wrap` at runtime. `Word` wraps
at word boundaries, `WordOrGlyph` also breaks long unbroken words, and `None`
disables soft wrapping. Explicit newlines remain line breaks. Use a constrained
width with `Length::Auto` height to grow to the measured text; fixed heights
clip overflow. Padding and checkbox/toggle indicators reduce the wrap width.
Rich spans share the paragraph's wrapping policy.

Buttons, selectable labels, drag labels, dropdown headings and menu headings
remain single-line by default and opt into wrapping. Text/paragraph defaults
remain `Word`. Text inputs and popup menu rows remain single-line. Dropdown
selection remeasures wrapped headings. Wrapping uses the existing text engine
and invalidation paths, with no new background activity. This is an additive
workspace API; no protocol, configuration or persisted-data migration is needed.
Reverting this slice restores the previous label behavior.

## Rendering and resource behavior

Measurement, placement and paint invalidation are separate. Hover and slider
motion repaint; scrolling and dragging update placement without text shaping.
Paint-only interaction rules skip layout-style snapshots. Rules that may change
layout, including stateful custom properties, compare visible nodes; making a
hidden subtree visible separately invalidates layout. `background` and
`background-color` share the same cascade property. Offscreen elements emit no drawing commands. Large collections retain their
nodes; this is clipping, not list virtualization.

Shape/image CPU staging and GPU instance buffers retain capacity across frames.
Text can batch past later primitives only when conservative paint bounds are
disjoint; overlapping paint, shadows and clips retain their visual order.
`SceneStats` and `RendererStats` expose layout/paint/measurement and instance
buffer allocation counts. Full display-list preparation still occurs on each
painted frame; dirty-region rendering is not implemented.

Bounds: 2,048 elements, depth 48, 16 KiB per text value, 1,024 options per menu;
renderer limits remain 8,192 commands, 512 KiB text per frame, 2,048 text
renderers, 128 cached layouts/4 MiB estimated layout storage, and 512 MiB cached
images. Layout metrics are limited to 1,000,000 logical pixels; computed
extents and text-measurer results are kept finite and within that range.
Opacity groups use isolated RGBA8 targets with at most 48 nested layers and a
128 MiB combined active/cache budget. A 3840x2160 target consumes about 31.6
MiB, so five simultaneously active groups exceed that budget. Exceeding the
opacity budget returns an explicit frame error; it is not silently rendered
with altered opacity. The renderer also reports unsupported transforms or
exceeded text/frame budgets.

## Compatibility, adoption and rollback

`Layout::min_width`/`max_width`/`min_height`/`max_height` (and matching CSS
properties) clamp box dimensions cleanly, `Layout::justify` distributes space
along `Flow::Row` and `Flow::Column` axes (`Start`, `Center`, `End`, `SpaceBetween`),
and `Element::spacer` provides an expanding transparent filler.

`Element::ellipsize(true)` truncates overflowing text on grapheme boundaries with
`…` across `Text`, `Toast`, `Button`, `Selectable`, `Link`, `Checkbox`,
`MixedCheckbox`, `Toggle`, `Dropdown`, `Menu`, `ContextMenu`, `Disclosure`, and
`Draggable`.

`Scene::event` key identifiers normalize typed character keys via
`Key::Character(char)` (`Key::char(c)`), include `PageUp`, `PageDown`, `Insert`,
and `F1`–`F12`, and check platform primary modifiers via `KeyModifiers::primary()`.
Collections also step by visible page height on `PageUp`/`PageDown`.
`DisplayCommand::RichText` adds an exhaustive enum variant: renderer and host
consumers are updated together; external Rust matches require a source update. `Element` also gains an optional
cursor field; constructor users receive automatic defaults, while exhaustive
struct literals must add `cursor: None`.
`Action::Cut` is an additional exhaustive enum variant; action consumers must
handle both the clipboard and value-change effects when adopting this revision.
Workspace crate versions are `0.0.1` (`#[non_exhaustive]` is applied to public
extensible enums and structs ahead of `0.1.0`; use `Layout::new()`, `Element`
builders, `Semantics::new()`, `InteractionState::default()`, and `CollectionItem::new()`
for forward-compatible construction). No desktop API, configuration schema, compositor
protocol or persisted data changes. Production bar/overview projections are
not migrated by this change. Reverting the toolkit and renderer changes
together restores the prior path without data migration.

## Verification

Interaction regressions cover capture, cancellation, modal restoration,
clipping, menu navigation, disabled hit targets, atomic insertion, Unicode
editing and invalidation. GPU readback covers paint order, real text and stable
instance-buffer allocation after warmup. A 1440x900 offscreen mixed interaction
sample on the development machine measured 48/600 cards at 75/212 microseconds
p95 CPU scene preparation and about 2.14 milliseconds p95 including GPU wait.
Both samples reused one shape and one image instance buffer over 2,100 frames.
Peak RSS was approximately 215/216 MiB, with three threads and 50 FDs. These are
initial baselines, not a measured improvement over the previous implementation
or a compositor presentation-latency guarantee.
