use crate::{Color, ImageStyle, ShapePaint, TextStyle, UiImage};

pub const MAX_ELEMENTS: usize = 2048;
pub const MAX_DEPTH: usize = 48;
pub const MAX_TEXT_BYTES: usize = 16 * 1024;
pub const MAX_MENU_ITEMS: usize = 1024;
/// Upper bound for payload IDs accepted by one drop target.
pub const MAX_DROP_PAYLOADS: usize = 1024;
/// Upper bound for caller supplied layout dimensions, in logical pixels.
/// This keeps layout arithmetic finite and bounds renderer inputs.
pub const MAX_LAYOUT_METRIC: f32 = 1_000_000.0;

#[derive(Clone, Copy, Debug, Eq, Hash, Ord, PartialEq, PartialOrd)]
pub struct ElementId(pub u64);

#[non_exhaustive]
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub enum Length {
    Px(f32),
    /// Fraction of the available parent dimension.
    Percent(f32),
    #[default]
    Fill,
    Auto,
}
#[non_exhaustive]
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub enum Flow {
    Row,
    #[default]
    Column,
    Grid {
        columns: usize,
    },
    Overlay,
}
#[non_exhaustive]
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub enum Align {
    #[default]
    Start,
    Center,
    End,
    Stretch,
}

/// Main-axis distribution of children in [`Flow::Row`] and [`Flow::Column`]
/// containers when children do not consume all available space with [`Length::Fill`].
#[non_exhaustive]
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub enum Justify {
    #[default]
    Start,
    Center,
    End,
    SpaceBetween,
}

#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Insets {
    pub top: f32,
    pub right: f32,
    pub bottom: f32,
    pub left: f32,
}
impl Insets {
    pub const fn all(value: f32) -> Self {
        Self {
            top: value,
            right: value,
            bottom: value,
            left: value,
        }
    }
    pub const fn symmetric(vertical: f32, horizontal: f32) -> Self {
        Self {
            top: vertical,
            right: horizontal,
            bottom: vertical,
            left: horizontal,
        }
    }
    pub(super) fn horizontal(self) -> f32 {
        self.left + self.right
    }
    pub(super) fn vertical(self) -> f32 {
        self.top + self.bottom
    }
    pub(super) fn apply(self, r: crate::Rect) -> crate::Rect {
        crate::Rect::new(
            r.x + self.left,
            r.y + self.top,
            (r.width - self.horizontal()).max(0.0),
            (r.height - self.vertical()).max(0.0),
        )
    }
    pub(super) fn valid(self) -> bool {
        [self.top, self.right, self.bottom, self.left]
            .iter()
            .all(|v| v.is_finite() && (0.0..=MAX_LAYOUT_METRIC).contains(v))
    }
}
/// Controls child overflow. Scroll containers always clip to their content area.
#[non_exhaustive]
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub enum ClipMode {
    #[default]
    Content,
    Bounds,
    Visible,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Layout {
    pub width: Length,
    pub height: Length,
    pub min_width: Option<f32>,
    pub max_width: Option<f32>,
    pub min_height: Option<f32>,
    pub max_height: Option<f32>,
    pub flow: Flow,
    pub padding: f32,
    /// Overrides uniform padding when present.
    pub padding_edges: Option<Insets>,
    /// Layout space reserved for the element border.
    pub border_edges: Insets,
    pub margin: Insets,
    pub clip: ClipMode,
    pub gap: f32,
    pub align: Align,
    pub justify: Justify,
    pub offset: [f32; 2],
}
impl Default for Layout {
    fn default() -> Self {
        Self {
            width: Length::Fill,
            height: Length::Auto,
            min_width: None,
            max_width: None,
            min_height: None,
            max_height: None,
            flow: Flow::Column,
            padding: 0.0,
            padding_edges: None,
            border_edges: Insets::default(),
            margin: Insets::default(),
            clip: ClipMode::Content,
            gap: 8.0,
            align: Align::Stretch,
            justify: Justify::Start,
            offset: [0.0; 2],
        }
    }
}

impl Layout {
    /// Construct a default layout ready for fluent builder customization.
    pub fn new() -> Self {
        Self::default()
    }
    pub fn width(mut self, width: Length) -> Self {
        self.width = width;
        self
    }
    pub fn height(mut self, height: Length) -> Self {
        self.height = height;
        self
    }
    pub fn min_width(mut self, min_width: f32) -> Self {
        self.min_width = Some(min_width);
        self
    }
    pub fn max_width(mut self, max_width: f32) -> Self {
        self.max_width = Some(max_width);
        self
    }
    pub fn min_height(mut self, min_height: f32) -> Self {
        self.min_height = Some(min_height);
        self
    }
    pub fn max_height(mut self, max_height: f32) -> Self {
        self.max_height = Some(max_height);
        self
    }
    pub fn flow(mut self, flow: Flow) -> Self {
        self.flow = flow;
        self
    }
    pub fn padding(mut self, padding: f32) -> Self {
        self.padding = padding;
        self.padding_edges = None;
        self
    }
    pub fn clip(mut self, clip: ClipMode) -> Self {
        self.clip = clip;
        self
    }
    pub fn gap(mut self, gap: f32) -> Self {
        self.gap = gap;
        self
    }
    pub fn align(mut self, align: Align) -> Self {
        self.align = align;
        self
    }
    pub fn justify(mut self, justify: Justify) -> Self {
        self.justify = justify;
        self
    }
    pub fn offset(mut self, offset: [f32; 2]) -> Self {
        self.offset = offset;
        self
    }
    pub fn with_padding(mut self, padding: Insets) -> Self {
        self.padding_edges = Some(padding);
        self
    }
    pub fn with_margin(mut self, margin: Insets) -> Self {
        self.margin = margin;
        self
    }
    pub fn insets(self) -> Insets {
        let p = self.padding_edges.unwrap_or(Insets::all(self.padding));
        Insets {
            top: p.top + self.border_edges.top,
            right: p.right + self.border_edges.right,
            bottom: p.bottom + self.border_edges.bottom,
            left: p.left + self.border_edges.left,
        }
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct Style {
    /// Opacity applied to this element and its descendants as one painted group.
    pub opacity: f32,
    pub background: Option<ShapePaint>,
    pub text: TextStyle,
    pub hover: Color,
    pub pressed: Color,
    pub selected: Color,
    pub focus: Color,
    pub radius: f32,
    pub radii: Option<crate::CornerRadii>,
}
impl Default for Style {
    fn default() -> Self {
        Self {
            opacity: 1.0,
            background: None,
            text: TextStyle::default(),
            hover: Color::rgba(49, 64, 83, 255),
            pressed: Color::rgba(28, 40, 58, 255),
            selected: Color::rgba(42, 88, 112, 255),
            focus: Color::ACCENT,
            radius: 6.0,
            radii: None,
        }
    }
}

#[cfg(test)]
mod layout_metric_tests {
    use super::*;

    #[test]
    fn inset_metrics_are_bounded_before_layout_arithmetic() {
        assert!(Insets::all(MAX_LAYOUT_METRIC).valid());
        assert!(!Insets::all(MAX_LAYOUT_METRIC + 1.0).valid());
        let paired = Insets::symmetric(MAX_LAYOUT_METRIC, MAX_LAYOUT_METRIC);
        assert!(paired.valid());
        assert!(paired.horizontal().is_finite());
        assert!(paired.vertical().is_finite());
    }
}

#[non_exhaustive]
#[derive(Clone, Debug, PartialEq)]
pub enum MenuItem {
    Option {
        id: u64,
        label: String,
        enabled: bool,
    },
    Separator,
}
impl MenuItem {
    pub fn option(id: u64, label: impl Into<String>) -> Self {
        Self::Option {
            id,
            label: label.into(),
            enabled: true,
        }
    }
    pub fn selectable(&self) -> bool {
        matches!(self, Self::Option { enabled: true, .. })
    }
}

#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub enum Orientation {
    #[default]
    Horizontal,
    Vertical,
}

/// Pixels of wheel/trackpad delta per keyboard-sized increment. Disabled by default.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct SliderScroll {
    pub pixels_per_step: f64,
    pub inverted: bool,
}
impl Default for SliderScroll {
    fn default() -> Self {
        Self {
            pixels_per_step: 40.0,
            inverted: false,
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Slider {
    min: f64,
    max: f64,
    value: f64,
    step: Option<f64>,
    scroll: Option<SliderScroll>,
    scroll_remainder: f64,
    pub orientation: Orientation,
}
impl Slider {
    pub fn new(min: f64, max: f64, value: f64, step: Option<f64>) -> Result<Self, UiError> {
        if !min.is_finite()
            || !max.is_finite()
            || !(max - min).is_finite()
            || max <= min
            || !value.is_finite()
            || step.is_some_and(|s| !s.is_finite() || s <= 0.0)
        {
            return Err(UiError::InvalidRange);
        }
        let mut result = Self {
            min,
            max,
            value: min,
            step,
            scroll: None,
            scroll_remainder: 0.0,
            orientation: Orientation::Horizontal,
        };
        result.set(value);
        Ok(result)
    }
    pub fn with_scroll(mut self, options: Option<SliderScroll>) -> Result<Self, UiError> {
        if options.is_some_and(|o| !o.pixels_per_step.is_finite() || o.pixels_per_step <= 0.0) {
            return Err(UiError::InvalidRange);
        }
        self.scroll = options;
        self.scroll_remainder = 0.0;
        Ok(self)
    }
    pub(super) fn scroll_by(&mut self, delta: f32) -> Option<bool> {
        let options = self.scroll?;
        let direction = if options.inverted { 1.0 } else { -1.0 };
        let units = (f64::from(delta) * direction / options.pixels_per_step).clamp(-1e6, 1e6);
        if self.step.is_some() {
            if self.scroll_remainder.signum() != units.signum() {
                self.scroll_remainder = 0.0;
            }
            self.scroll_remainder += units;
            let whole = self.scroll_remainder.trunc();
            self.scroll_remainder -= whole;
            Some(self.increment(whole))
        } else {
            Some(self.increment(units))
        }
    }
    pub fn value(&self) -> f64 {
        self.value
    }
    pub fn fraction(&self) -> f32 {
        ((self.value - self.min) / (self.max - self.min)) as f32
    }
    pub fn set(&mut self, value: f64) -> bool {
        if !value.is_finite() {
            return false;
        }
        let mut next = value.clamp(self.min, self.max);
        if next != self.max
            && next != self.min
            && let Some(step) = self.step
        {
            let units = (next - self.min) / step;
            if units.is_finite() {
                next = (self.min + units.round() * step).clamp(self.min, self.max);
            }
        }
        let changed = next != self.value;
        self.value = next;
        changed
    }
    pub fn set_fraction(&mut self, fraction: f32) -> bool {
        self.set(self.min + f64::from(fraction.clamp(0.0, 1.0)) * (self.max - self.min))
    }
    pub fn increment(&mut self, direction: f64) -> bool {
        self.set(self.value + direction * self.step.unwrap_or((self.max - self.min) / 100.0))
    }
}

#[non_exhaustive]
#[derive(Clone, Debug, PartialEq)]
pub enum Widget {
    Panel,
    Icon(super::Icon),
    TablerIcon(super::TablerIcon),
    SceneSnapshot(super::SceneSnapshot),
    Pagination {
        page: usize,
        pages: usize,
    },
    ColorSwatch(Color),
    Collection(super::Collection),
    Progress {
        value: Option<f64>,
    },
    Spinner,
    Toast {
        label: String,
        lifetime: std::time::Duration,
    },
    Text(String),
    Paragraph(Vec<crate::TextSpan>),
    Image(UiImage, ImageStyle),
    Button(String),
    Link {
        label: String,
        target: String,
    },
    MixedCheckbox {
        label: String,
        state: super::CheckState,
    },
    Toggle {
        label: String,
        checked: bool,
    },
    Checkbox {
        label: String,
        checked: bool,
    },
    Slider(Slider),
    Splitter(Slider),
    Disclosure {
        label: String,
        content: ElementId,
        expanded: bool,
        accordion: Option<ElementId>,
    },
    TextInput(super::TextEdit),
    ComboBox {
        edit: super::TextEdit,
        items: Vec<MenuItem>,
        suggestions: Vec<MenuItem>,
    },
    Dropdown {
        label: String,
        items: Vec<MenuItem>,
        selected: Option<u64>,
    },
    ContextMenu {
        label: String,
        items: Vec<MenuItem>,
    },
    Menu {
        label: String,
        items: Vec<MenuItem>,
    },
    Selectable {
        label: String,
        selected: bool,
    },
    Draggable(String),
    Separator,
    Scroll,
    Popup {
        modal: bool,
    },
}
impl Widget {
    pub(crate) fn focusable(&self) -> bool {
        matches!(
            self,
            Self::Collection(_)
                | Self::Pagination { .. }
                | Self::Button(_)
                | Self::Link { .. }
                | Self::MixedCheckbox { .. }
                | Self::Toggle { .. }
                | Self::Checkbox { .. }
                | Self::Slider(_)
                | Self::Splitter(_)
                | Self::Disclosure { .. }
                | Self::TextInput(_)
                | Self::ComboBox { .. }
                | Self::Dropdown { .. }
                | Self::Menu { .. }
                | Self::ContextMenu { .. }
                | Self::Selectable { .. }
                | Self::Draggable(_)
        )
    }
    pub(crate) fn label(&self) -> &str {
        match self {
            Self::Text(s) | Self::Button(s) | Self::Draggable(s) => s,
            Self::Icon(icon) => &icon.name,
            Self::Toast { label, .. }
            | Self::Disclosure { label, .. }
            | Self::Link { label, .. }
            | Self::MixedCheckbox { label, .. }
            | Self::Toggle { label, .. }
            | Self::Checkbox { label, .. }
            | Self::Dropdown { label, .. }
            | Self::Menu { label, .. }
            | Self::ContextMenu { label, .. }
            | Self::Selectable { label, .. } => label,
            Self::TextInput(edit) | Self::ComboBox { edit, .. } => edit.text(),
            _ => "",
        }
    }
    pub(crate) fn display_label(&self) -> &str {
        if let Self::Dropdown {
            items, selected, ..
        } = self
        {
            items
                .iter()
                .find_map(|item| match item {
                    MenuItem::Option { id, label, .. } if Some(*id) == *selected => {
                        Some(label.as_str())
                    }
                    _ => None,
                })
                .unwrap_or_else(|| self.label())
        } else {
            self.label()
        }
    }
    pub(crate) fn label_reserve(&self) -> f32 {
        match self {
            Self::Checkbox { .. } | Self::MixedCheckbox { .. } => 26.0,
            Self::Toggle { .. } => 40.0,
            _ => 0.0,
        }
    }
    pub(crate) fn menu(&self) -> Option<&[MenuItem]> {
        match self {
            Self::Dropdown { items, .. }
            | Self::Menu { items, .. }
            | Self::ContextMenu { items, .. } => Some(items),
            Self::ComboBox { suggestions, .. } => Some(suggestions),
            _ => None,
        }
    }
}

/// Application-defined payload moved by pointer drag and drop.
///
/// The scene never interprets the identifier. Applications attach a source to
/// an element, accept the same identifier on one or more targets, and apply
/// their own state change when `Action::Drop` names a target.
#[derive(Clone, Debug, PartialEq)]
pub struct DragSource {
    pub payload: u64,
    /// Short label painted beside the pointer while dragging.
    pub label: String,
}
impl DragSource {
    pub fn new(payload: u64, label: impl Into<String>) -> Self {
        Self {
            payload,
            label: label.into(),
        }
    }
}

/// A region that accepts drag payloads. `accept: None` accepts every payload.
#[derive(Clone, Debug, PartialEq)]
pub struct DropTarget {
    pub accept: Option<Vec<u64>>,
}
impl DropTarget {
    pub fn any() -> Self {
        Self { accept: None }
    }
    pub fn accepting(payloads: impl IntoIterator<Item = u64>) -> Self {
        let mut accept: Vec<u64> = payloads.into_iter().collect();
        accept.sort_unstable();
        accept.dedup();
        Self {
            accept: Some(accept),
        }
    }
    pub fn accepts(&self, payload: u64) -> bool {
        self.accept
            .as_ref()
            .is_none_or(|accept| accept.contains(&payload))
    }
}

/// Semantic pointer appearance; the platform host supplies the cursor image.
#[non_exhaustive]
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub enum CursorShape {
    #[default]
    Default,
    Pointer,
    Text,
    Grab,
    Grabbing,
    Move,
    EwResize,
    NsResize,
    NwseResize,
    NeswResize,
    Crosshair,
    Wait,
    Progress,
    NotAllowed,
    Hidden,
}

#[non_exhaustive]
#[derive(Clone, Debug, PartialEq)]
pub struct Element {
    pub command_target: Option<ElementId>,
    pub color_picker: Option<super::ColorPickerState>,
    pub color_channel: Option<super::ColorChannel>,
    pub split_layout: Option<super::SplitLayout>,
    pub button_variant: Option<super::ButtonVariant>,
    /// Semantic identity for composed elements and text roles.
    pub component: Option<super::ComponentKind>,
    pub semantics: super::Semantics,
    pub selection_group: Option<super::SelectionGroup>,
    pub id: ElementId,
    /// CSS class names used by the scene stylesheet.
    pub classes: Vec<String>,
    /// CSS style ID, independent of the retained scene ElementId.
    pub style_id: Option<String>,
    pub widget: Widget,
    pub layout: Layout,
    pub style: Style,
    pub enabled: bool,
    pub visible: bool,
    /// Whether this element paints its own background, border and outline.
    /// Structural host surfaces can disable box painting while retaining layout and content.
    pub paint_surface: bool,
    pub children: Vec<Element>,
    pub tooltip: Option<String>,
    /// Fit a text label to its box with a trailing ellipsis when it overflows.
    pub ellipsize: bool,
    /// None selects the widget default; explicit shapes also apply to its passive children.
    pub cursor: Option<CursorShape>,
    /// Pointer drags from this element start an application drag-and-drop gesture.
    pub drag_source: Option<DragSource>,
    /// The nearest visible, enabled ancestor with a target accepts compatible drops.
    pub drop_target: Option<DropTarget>,
}
impl Element {
    pub fn new(id: u64, widget: Widget) -> Self {
        let mut style = Style::default();
        if matches!(
            widget,
            Widget::Button(_)
                | Widget::Draggable(_)
                | Widget::Selectable { .. }
                | Widget::Dropdown { .. }
                | Widget::Menu { .. }
        ) {
            style.text.wrap = crate::TextWrap::None;
        }
        Self {
            command_target: None,
            color_picker: None,
            color_channel: None,
            split_layout: None,
            button_variant: None,
            component: None,
            semantics: super::Semantics::default(),
            selection_group: None,
            id: ElementId(id),
            classes: Vec::new(),
            style_id: None,
            widget,
            layout: Layout::default(),
            style,
            enabled: true,
            visible: true,
            paint_surface: true,
            children: Vec::new(),
            tooltip: None,
            ellipsize: false,
            cursor: None,
            drag_source: None,
            drop_target: None,
        }
    }
    /// Create text with the shared H1, H2 or H3 typography and automatic height.
    /// Colors, font family and other style properties can be customized afterward.
    ///
    /// ```
    /// use knave_ui::{HeadingLevel, toolkit::Element};
    /// let title = Element::heading(1, "Preferences", HeadingLevel::H1);
    /// ```
    pub fn heading(id: u64, text: impl Into<String>, level: crate::HeadingLevel) -> Self {
        let mut element = Self::new(id, Widget::Text(text.into()));
        element.style.text = TextStyle::heading(level);
        element.semantics.role = Some(super::Role::Heading);
        element.semantics.heading_level = Some(level);
        element
    }
    /// An inline text element for use as a direct child of a paragraph.
    pub fn span(id: u64, text: impl Into<String>) -> Self {
        Self::new(id, Widget::Text(text.into())).component(super::ComponentKind::Span)
    }
    /// Create text with a subtitle identity that can be styled using `subtitle`.
    pub fn subtitle(id: u64, text: impl Into<String>) -> Self {
        Self::new(id, Widget::Text(text.into())).component(super::ComponentKind::Subtitle)
    }
    /// Create text with a caption identity that can be styled using `caption`.
    pub fn caption(id: u64, text: impl Into<String>) -> Self {
        Self::new(id, Widget::Text(text.into())).component(super::ComponentKind::Caption)
    }
    /// Mark a composed element with a stable semantic CSS identity.
    pub fn component(mut self, component: super::ComponentKind) -> Self {
        self.component = Some(component);
        self
    }
    /// Wrapping for text, paragraphs and control labels. Use Auto height to grow with the text.
    /// Text inputs and popup menu rows remain single-line.
    pub fn text_wrap(mut self, wrap: crate::TextWrap) -> Self {
        self.style.text.wrap = wrap;
        self
    }
    pub fn cursor(mut self, cursor: CursorShape) -> Self {
        self.cursor = Some(cursor);
        self
    }
    /// Suppress this element's decorative box while preserving its layout, content and children.
    pub fn without_surface(mut self) -> Self {
        self.paint_surface = false;
        self
    }
    /// Begin an application drag-and-drop gesture from this element after the
    /// shared four-logical-pixel threshold. `label` is painted beside the pointer.
    pub fn drag_source(mut self, payload: u64, label: impl Into<String>) -> Self {
        self.drag_source = Some(DragSource::new(payload, label));
        self
    }
    /// Accept every application payload in this element and its passive descendants.
    pub fn drop_target(mut self) -> Self {
        self.drop_target = Some(DropTarget::any());
        self
    }
    /// Accept only these payload IDs in this element and its passive descendants.
    pub fn drop_target_accepting(mut self, payloads: impl IntoIterator<Item = u64>) -> Self {
        self.drop_target = Some(DropTarget::accepting(payloads));
        self
    }
    pub fn class(mut self, name: impl Into<String>) -> Self {
        self.classes.push(name.into());
        self
    }
    pub fn style_id(mut self, name: impl Into<String>) -> Self {
        self.style_id = Some(name.into());
        self
    }
    pub fn children(mut self, children: Vec<Self>) -> Self {
        self.children = children;
        self
    }
    /// Create an expanding transparent spacer that consumes remaining row or column space.
    pub fn spacer(id: u64) -> Self {
        Self::new(id, Widget::Panel)
            .without_surface()
            .layout(Layout::new().width(Length::Fill).height(Length::Fill))
    }
    pub fn style(mut self, style: Style) -> Self {
        self.style = style;
        self
    }
    pub fn enabled(mut self, enabled: bool) -> Self {
        self.enabled = enabled;
        self
    }
    pub fn visible(mut self, visible: bool) -> Self {
        self.visible = visible;
        self
    }
    pub fn tooltip(mut self, tooltip: impl Into<String>) -> Self {
        self.tooltip = Some(tooltip.into());
        self
    }
    pub fn ellipsize(mut self, ellipsize: bool) -> Self {
        self.ellipsize = ellipsize;
        self
    }
    pub fn semantics(mut self, semantics: super::Semantics) -> Self {
        self.semantics = semantics;
        self
    }
    pub fn classes<I, S>(mut self, classes: I) -> Self
    where
        I: IntoIterator<Item = S>,
        S: Into<String>,
    {
        self.classes.extend(classes.into_iter().map(Into::into));
        self
    }
    pub fn layout(mut self, layout: Layout) -> Self {
        self.layout = layout;
        self
    }
}

#[non_exhaustive]
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum UiError {
    DuplicateId(ElementId),
    TooManyElements,
    TooDeep,
    InvalidLayout,
    InvalidRange,
    TextTooLong,
    TooManyMenuItems,
    TooManyPayloads,
    MissingElement(ElementId),
}
impl std::fmt::Display for UiError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "UI validation failed: {self:?}")
    }
}
impl std::error::Error for UiError {}

#[non_exhaustive]
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct InteractionState {
    pub hovered: bool,
    pub focused: bool,
    pub pressed: bool,
    pub captured: bool,
    pub disabled: bool,
    pub selected: bool,
    pub expanded: bool,
    /// This element is the source of the active pointer drag.
    pub dragging: bool,
    /// This element is the compatible drop target under the active pointer drag.
    pub drop_hovered: bool,
}
impl InteractionState {
    pub fn hovered(mut self, hovered: bool) -> Self {
        self.hovered = hovered;
        self
    }
    pub fn focused(mut self, focused: bool) -> Self {
        self.focused = focused;
        self
    }
    pub fn pressed(mut self, pressed: bool) -> Self {
        self.pressed = pressed;
        self
    }
    pub fn captured(mut self, captured: bool) -> Self {
        self.captured = captured;
        self
    }
    pub fn disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }
    pub fn selected(mut self, selected: bool) -> Self {
        self.selected = selected;
        self
    }
    pub fn expanded(mut self, expanded: bool) -> Self {
        self.expanded = expanded;
        self
    }
    pub fn dragging(mut self, dragging: bool) -> Self {
        self.dragging = dragging;
        self
    }
    pub fn drop_hovered(mut self, drop_hovered: bool) -> Self {
        self.drop_hovered = drop_hovered;
        self
    }
}

/// Glyph-derived caret positions in logical coordinates. Byte offsets are UTF-8 boundaries.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Caret {
    pub byte: usize,
    pub x: f32,
    pub y: f32,
    pub height: f32,
}
#[derive(Clone, Debug, Default, PartialEq)]
pub struct TextLayout {
    pub size: [f32; 2],
    pub carets: Vec<Caret>,
}
impl TextLayout {
    pub fn caret(&self, byte: usize) -> Option<Caret> {
        self.carets.iter().find(|c| c.byte == byte).copied()
    }
    pub fn hit_at(&self, x: f32, y: f32) -> usize {
        self.carets
            .iter()
            .min_by(|a, b| {
                let distance = |c: &Caret| {
                    let dy = if y < c.y {
                        c.y - y
                    } else if y > c.y + c.height {
                        y - c.y - c.height
                    } else {
                        0.0
                    };
                    (dy, (c.x - x).abs())
                };
                let a = distance(a);
                let b = distance(b);
                a.0.total_cmp(&b.0).then(a.1.total_cmp(&b.1))
            })
            .map_or(0, |c| c.byte)
    }
    pub fn hit(&self, x: f32) -> usize {
        self.carets
            .iter()
            .min_by(|a, b| (a.x - x).abs().total_cmp(&(b.x - x).abs()))
            .map_or(0, |c| c.byte)
    }
}
/// Implemented by the renderer's text engine; layout and painting use the same fonts.
pub trait TextMeasurer {
    fn measure(&mut self, text: &str, style: &TextStyle, width: f32) -> TextLayout;
    fn measure_spans(
        &mut self,
        spans: &[crate::TextSpan],
        style: &TextStyle,
        width: f32,
    ) -> TextLayout;
}

#[non_exhaustive]
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub enum TextPurpose {
    #[default]
    Normal,
    Password,
    Multiline,
    Search,
    Number,
}

#[non_exhaustive]
#[derive(Clone, Debug, PartialEq)]
pub struct TextInputState {
    pub purpose: TextPurpose,
    pub id: ElementId,
    pub text: String,
    pub cursor: usize,
    pub anchor: usize,
    pub cursor_rectangle: crate::Rect,
}
