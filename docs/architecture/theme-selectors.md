# Theme selector reference

> **Note:** User-facing CSS documentation lives on the [Knave documentation site](https://knave-de.github.io/css/selectors/).

Knave UI implements a bounded CSS subset, not a web browser. Named themes are
loaded from `$XDG_DATA_HOME/knave/themes/<theme-name>/light.css` or `dark.css`
(`$XDG_DATA_HOME` defaults to `~/.local/share`). Changes are applied live.
CSS block comments (`/* ... */`) are supported. Selectors can use a type, `.class`, `#style-id`, descendant spaces, commas and
these states: `:hover`, `:focus`, `:focus-visible`, `:pressed` (also `:active`), `:selected`,
`:checked`, `:indeterminate`, `:expanded`, `:invalid`, `:busy`, `:enabled`,
`:disabled`, `:dragging`, `:drop` (also `:drop-target`) and `:root`. `*` matches
retained elements. Custom properties and `var(--name)` are inherited;
`var(--name, fallback)` is supported.
Stylesheets cascade in five ordered layers: scheme defaults, shell/component
styles, the selected named theme, the high-contrast or monochrome policy, then
application overrides. A later layer always takes precedence over an earlier
layer, even when its selector is less specific. Within one layer, normal
specificity and later-rule ordering apply.
Missing theme files act as an empty named-theme layer. Theme files are limited
to 64 KiB; invalid replacements leave the last valid styles active.
An unknown type, unsupported selector or unsupported declaration rejects the
new stylesheet; the last valid stylesheet remains active.

```css
:root { --accent: #cba6f7; }
h1, h2, h3 { color: var(--accent); }
subtitle { color: #a6adc8; }
button.primary:hover { background: #585b70; }
slider slider-thumb { background: var(--accent); }
table-cell:selected { color: white; }
```

## Elements

Every retained widget has a type selector:

- `panel`, `text`, `paragraph`, `icon`, `image`, `scene-snapshot`,
  `pagination`, `color-swatch`, `collection`, `progress`, `spinner`, `toast`;
- `button`, `link`, `checkbox`, `mixed-checkbox`, `toggle` (also `switch`),
  `slider`, `splitter`, `disclosure`, `text-input`, `combo-box`, `dropdown`,
  `context-menu`, `menu`, `selectable`, `draggable`, `separator`, `scroll`,
  `popup` (also `dialog` for modal popups).

More specific selectors match the same element as well as its underlying type:

- `heading`, `h1`, `h2`, `h3`; `subtitle`, `caption`, `badge`, `alert`,
  `section`, `card`, `empty-state`, `split-button`, `breadcrumbs`,
  `command-palette`, `expander`, `accordion`, `split-view`, `color-picker`;
- `button.primary`, `button.secondary`, `button.ghost`, `button.destructive`,
  `button.icon`; use `button:busy` for loading buttons;
- `password-input`, `multiline-input`, `search-input`, `numeric-input`;
- `tabs`, `sidebar`, `radio-group`, `segmented-control`, `chip-group`, `list`,
  `icon-grid`, `tree`, `table`; group children can match `tab`, `sidebar-item`,
  `radio`, `segment`, `chip`, `list-item`, `grid-item`; sidebar section labels
  match `sidebar-heading`;
- `row`, `column`, `grid`, `overlay` for corresponding panel layouts;
  `navigation`, `status` and `alert` for matching semantic roles.

Use `Element::heading`, `Element::subtitle` and `Element::caption` to mark
text for the respective semantic selectors. Inline `Element::span(id, text)`
children of `Widget::Paragraph` are selectable as `span` and can carry classes
and IDs; `Scene::set_text(id, text)` updates them without rebuilding the
paragraph. Span color, family, size, style and weight are rendered inline.
Inline backgrounds, borders, dimensions and independent hit targets are not
supported. Composed constructors retain their
component identity, and applications can mark custom compositions with
`Element::component(ComponentKind::...)`. Ordinary text without that metadata
continues to match `text`, but does not automatically become a subtitle. Classes
and style IDs are supplied by the application on individual elements.

`:hover` on retained elements follows the toolkit's interactive hit testing;
painted parts below use their own hit area. State selectors match applicable
widget state, so for example `:checked` applies to checkboxes, switches and
selected selectable items; `:invalid` applies to invalid input.

## Painted parts

These selectors address pieces painted inside a widget. They can be scoped to an
owner with a descendant selector, such as `slider slider-thumb` or
`dropdown menu-surface menu-item`:

- `checkbox-indicator`, `checkbox-mark`, `switch-track`, `switch-thumb`;
- `slider-track`, `slider-fill`, `slider-thumb`, `progress-track`,
  `progress-fill`, `spinner-dot`;
- `text-selection`, `text-caret`, `text-placeholder`, `scrollbar-thumb`;
- `menu-surface`, `menu-item`, `menu-separator`, `collection-item`,
  `table-header`, `table-cell`.

Parts accept `background`/`background-color`, `color`, `opacity`, border
widths/colors and corner radii. `menu-surface`, `slider-thumb` and
`switch-thumb` also accept `box-shadow`. Text-bearing parts (`checkbox-mark`,
`text-placeholder`, `menu-item`, `collection-item`, `table-header`, `table-cell`)
also accept typography. Part
geometry is fixed by the control: padding, margin, gap and outline are not
supported on parts. Their text is clipped to the existing row/cell geometry.
`checkbox-mark` also accepts CSS `content` with a quoted string or `none`
to replace or hide its generated glyph. Parts have no individual class or ID.
Menu and collection item states describe
individual rows; a part's hover is its painted hit area. Wildcard selectors
match retained elements, not the parts.

`canvas`, `surface`, `modal-overlay` and `tooltip` are global auxiliary
selectors, without classes, IDs, ancestors or state selectors. All support a
background; tooltip also supports text properties, padding, corner radii and
`box-shadow`.

## Values and scope

Retained elements support `width`, `height`, `min-width`, `max-width`,
`min-height`, and `max-height` in logical pixels (`width`/`height` also support
percentages, `auto`, and `fit-content`; `max-width`/`max-height` support `none`).
CSS dimensions override the element's Rust layout dimensions, and live changes
remeasure the scene. Height percentages resolve against the available parent height.
The root fills the viewport unless CSS explicitly sets its dimensions.

Retained elements support color, background, opacity, padding, margin, gap,
fonts, text alignment/wrapping, borders, corner radii, outlines and box shadows.
`box-shadow` accepts `none` or one shadow as `offset-x offset-y blur [spread] color`, with pixel lengths and a color supported by the theme parser.
A shadow is painted outside its box and is not cut off by ordinary content
clipping; the nearest scroll view or `ClipMode::Bounds` ancestor still clips it.
Declare a background with the shadow, because a shadow alone gives the element a
transparent fill. `opacity`
accepts a number (`0` to `1`) or percentage (`0%` to `100%`); values outside
that range are clamped. It affects the element's shapes, text (including rich
text spans), images and descendants. `font-style`
supports `normal`, `italic` and `oblique`; `font-weight` supports `normal`,
`bold`, and numeric weights from 1 to 1000. Lengths are logical
pixels. Colors support `#RGB`, `#RRGGBB`, `#RRGGBBAA`, `transparent`, `white`,
`black`, `accent`, `warning`, `danger`, `text` and `background`. See
[component coverage](widget-catalog.md) for border and layout details. The
bundled defaults preserve explicit Rust background paint; a custom stylesheet
can override it. Application-defined CSS may override the selected named theme.

`opacity` accepts a finite number from `0` through `1`. It is paint-only and
applies to the element and its retained descendants as one isolated group, so
overlapping opaque children are composited before the group alpha is applied.
It is not inherited as a computed style. Menus are painted as scene-level
overlays after the retained tree, but use their owner's cumulative opacity.
Tooltips are painted without that group, so ancestor opacity does not dim them.
Group nesting is limited to the scene depth (48); the
renderer also bounds all cached and active opacity targets to 128 MiB and
returns a typed frame error when a viewport/depth combination exceeds that
budget. At 3840x2160, each RGBA8 target is about 31.6 MiB, so five simultaneously
nested groups exceed the budget.

Layout length, spacing and text metrics accept values up to 1,000,000 logical
pixels. Values outside that range are rejected atomically; computed extents and
measurer output are clamped to finite non-negative values within the same
bound. These limits prevent overflow and unbounded coordinates, not a promise
that every admitted size is inexpensive to rasterize.

Images and swatch values are content, and explicitly colored rich-text spans
retain their own color. A `SceneSnapshot` is a frozen display list: recapture
it to reflect a later theme change.

Both bundled themes publish elevation tokens for application CSS:
`--shadow-low` (currently `none` in standard profiles), `--shadow-raised` (cards
and tooltips) and `--shadow-floating` (menus, dialogs, command palette and
toasts). Other action tokens are `--on-danger`, `--danger-hover`,
`--danger-pressed` for solid destructive buttons and `--nav-surface` for
unselected tabs, radios, segments and chips. Secondary buttons use `--surface`;
text inputs use `--surface-sunken` with a subtle `--edge-control` border;
placeholders default to `--text-disabled`. Selected collection rows default to
`--surface-selected`.

Contrast and chroma are independent of the dark/light scheme. High contrast
raises text, border and focus distinctions. Monochrome maps the UI chrome
palette to grayscales; image, color-swatch and explicitly colored rich-text
content keeps its own colors. The policy overrides palette tokens supplied by
a named theme. Explicit per-widget color declarations in named or application
CSS can still override policy tokens; app-specific CSS must follow the selected
accessibility preferences when it sets colors directly.

## Built-in desktop appearance profiles

`ThemePolicy::new(scheme, contrast, chroma)` independently selects color scheme,
standard or high contrast, and full color or monochrome. All eight combinations
are bundled with the toolkit and remain available when no user theme file is
selected. Policy changes replace only the policy layer; application CSS remains
last in the cascade.

The bundled profiles expose `--window-border-color` and
`--shadow-active-window` to desktop chrome. `Scene::theme_color` resolves color
tokens and `Scene::theme_value` resolves other CSS custom properties such as
shadow declarations. High contrast profiles use visible borders and no shadows;
their primary text colors meet a 7:1 contrast ratio against the application
canvas. The toolkit does not define desktop wallpaper or wallpaper patterns.
