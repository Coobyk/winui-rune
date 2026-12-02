//! WinUI-style layout panels implemented as small ergonomic wrappers over Rune layout.

use rune::{Color, El, col, el, row};
use winui_tokens::{EdgeInsets, ElevationLevel, WinUiRadii, WinUiTheme};

use winui_controls_core::Orientation;
use winui_controls_core::primitives::apply_elevation_shadow;

fn apply_insets(mut element: El, insets: EdgeInsets) -> El {
    element = element
        .pl(insets.left)
        .pr(insets.right)
        .pt(insets.top)
        .pb(insets.bottom);
    element
}

/// Converts XAML `Thickness` edges (`left, top, right, bottom`) to Rune's
/// `[top, right, bottom, left]` border-side order.
pub(super) fn rune_border_widths(insets: EdgeInsets) -> [f32; 4] {
    [insets.top, insets.right, insets.bottom, insets.left]
}

/// A WinUI-style Border container.
///
/// Unlike XAML's dependency-property-heavy Border, this builder has lightweight concrete color,
/// thickness, padding, radius, and elevation properties. The default is transparent and borderless.
pub struct Border {
    key: Option<String>,
    background: Option<Color>,
    border_brush: Option<Color>,
    border_thickness: EdgeInsets,
    corner_radius: f32,
    padding: EdgeInsets,
    elevation: Option<ElevationLevel>,
    child: Option<El>,
}

impl Border {
    pub fn new() -> Self {
        Self {
            key: None,
            background: None,
            border_brush: None,
            border_thickness: EdgeInsets::uniform(0.0),
            corner_radius: 0.0,
            padding: EdgeInsets::uniform(0.0),
            elevation: None,
            child: None,
        }
    }

    pub fn key(mut self, key: impl Into<String>) -> Self {
        self.key = Some(key.into());
        self
    }

    pub fn background(mut self, background: Color) -> Self {
        self.background = Some(background);
        self
    }

    pub fn border_brush(mut self, border_brush: Color) -> Self {
        self.border_brush = Some(border_brush);
        self
    }

    pub fn border_thickness(mut self, thickness: f32) -> Self {
        self.border_thickness = EdgeInsets::uniform(thickness);
        self
    }

    pub fn border_thickness_edges(mut self, thickness: EdgeInsets) -> Self {
        self.border_thickness = thickness;
        self
    }

    pub fn corner_radius(mut self, corner_radius: f32) -> Self {
        self.corner_radius = corner_radius.max(0.0);
        self
    }

    pub fn padding(mut self, padding: f32) -> Self {
        self.padding = EdgeInsets::uniform(padding);
        self
    }

    pub fn padding_edges(mut self, padding: EdgeInsets) -> Self {
        self.padding = padding;
        self
    }

    pub fn elevation(mut self, elevation: Option<ElevationLevel>) -> Self {
        self.elevation = elevation;
        self
    }

    pub fn child(mut self, child: El) -> Self {
        self.child = Some(child);
        self
    }

    pub fn build(self, theme: &WinUiTheme) -> El {
        let mut element = el();
        if let Some(key) = self.key {
            element = element.key(key);
        }
        element = apply_insets(element, self.padding)
            .radius(self.corner_radius)
            .clip_rounded(self.corner_radius);
        if let Some(background) = self.background {
            element = element.fill(background);
        }
        if let Some(brush) = self.border_brush {
            let t = self.border_thickness;
            if (t.left - t.top).abs() < f32::EPSILON
                && (t.left - t.right).abs() < f32::EPSILON
                && (t.left - t.bottom).abs() < f32::EPSILON
            {
                element = element.border(t.left, brush);
            } else {
                element = element.border_sides(rune_border_widths(t), brush);
            }
        }
        if let Some(level) = self.elevation {
            element = apply_elevation_shadow(element, theme, level);
        }
        element.child(self.child.unwrap_or_else(el))
    }

    pub fn el(self, theme: &WinUiTheme) -> El {
        self.build(theme)
    }
}

impl Default for Border {
    fn default() -> Self {
        Self::new()
    }
}

/// The standard outlined Windows 11 card surface: card background, 1 px card stroke, 8 px
/// corner radius, and 16 px padding. `ElevationLevel::Card` is enabled by default; pass
/// `.elevation(None)` for a purely outlined card.
pub struct Card {
    key: Option<String>,
    padding: EdgeInsets,
    corner_radius: Option<f32>,
    elevation: Option<ElevationLevel>,
    child: Option<El>,
}

impl Card {
    pub fn new() -> Self {
        Self {
            key: None,
            padding: EdgeInsets::uniform(16.0),
            corner_radius: None,
            elevation: Some(ElevationLevel::Card),
            child: None,
        }
    }

    pub fn key(mut self, key: impl Into<String>) -> Self {
        self.key = Some(key.into());
        self
    }

    pub fn padding(mut self, padding: f32) -> Self {
        self.padding = EdgeInsets::uniform(padding);
        self
    }

    pub fn padding_edges(mut self, padding: EdgeInsets) -> Self {
        self.padding = padding;
        self
    }

    pub fn corner_radius(mut self, corner_radius: f32) -> Self {
        self.corner_radius = Some(corner_radius.max(0.0));
        self
    }

    pub fn elevation(mut self, elevation: Option<ElevationLevel>) -> Self {
        self.elevation = elevation;
        self
    }

    /// Makes the card purely outlined, matching many Windows 11 settings surfaces.
    pub fn outlined(mut self) -> Self {
        self.elevation = None;
        self
    }

    pub fn child(mut self, child: El) -> Self {
        self.child = Some(child);
        self
    }

    pub fn build(self, theme: &WinUiTheme) -> El {
        let radius = self
            .corner_radius
            .unwrap_or_else(|| WinUiRadii::default().card);
        let mut border = Border::new();
        if let Some(key) = self.key {
            border = border.key(key);
        }
        border
            .background(theme.colors.card_bg_default)
            .border_brush(theme.colors.card_stroke_default)
            .border_thickness(1.0)
            .corner_radius(radius)
            .padding_edges(self.padding)
            .elevation(self.elevation)
            .child(self.child.unwrap_or_else(el))
            .build(theme)
    }

    pub fn el(self, theme: &WinUiTheme) -> El {
        self.build(theme)
    }
}

impl Default for Card {
    fn default() -> Self {
        Self::new()
    }
}

/// Vertical or horizontal stack with uniform spacing and optional padding.
pub struct StackPanel {
    key: Option<String>,
    orientation: Orientation,
    spacing: f32,
    padding: EdgeInsets,
    children: Vec<El>,
}

impl StackPanel {
    pub fn new() -> Self {
        Self {
            key: None,
            orientation: Orientation::Vertical,
            spacing: 0.0,
            padding: EdgeInsets::uniform(0.0),
            children: Vec::new(),
        }
    }

    pub fn horizontal() -> Self {
        Self::new().orientation(Orientation::Horizontal)
    }

    pub fn vertical() -> Self {
        Self::new().orientation(Orientation::Vertical)
    }

    pub fn key(mut self, key: impl Into<String>) -> Self {
        self.key = Some(key.into());
        self
    }

    pub fn orientation(mut self, orientation: Orientation) -> Self {
        self.orientation = orientation;
        self
    }

    pub fn spacing(mut self, spacing: f32) -> Self {
        self.spacing = spacing.max(0.0);
        self
    }

    pub fn padding(mut self, padding: f32) -> Self {
        self.padding = EdgeInsets::uniform(padding);
        self
    }

    pub fn padding_edges(mut self, padding: EdgeInsets) -> Self {
        self.padding = padding;
        self
    }

    pub fn child(mut self, child: El) -> Self {
        self.children.push(child);
        self
    }

    pub fn children(mut self, children: Vec<El>) -> Self {
        self.children = children;
        self
    }

    pub fn build(self) -> El {
        let mut element = match self.orientation {
            Orientation::Horizontal => row(),
            Orientation::Vertical => col(),
        }
        .gap(self.spacing);
        if let Some(key) = self.key {
            element = element.key(key);
        }
        element = apply_insets(element, self.padding);
        for child in self.children {
            element.push_child(child);
        }
        element
    }

    pub fn el(self) -> El {
        self.build()
    }
}

impl Default for StackPanel {
    fn default() -> Self {
        Self::new()
    }
}

/// Equal-width column grid, backed by Rune's native `equal_columns` flow.
pub struct UniformGrid {
    key: Option<String>,
    columns: usize,
    row_gap: f32,
    column_gap: f32,
    padding: EdgeInsets,
    children: Vec<El>,
}

impl UniformGrid {
    pub fn new(columns: usize) -> Self {
        Self {
            key: None,
            columns: columns.max(1),
            row_gap: 0.0,
            column_gap: 0.0,
            padding: EdgeInsets::uniform(0.0),
            children: Vec::new(),
        }
    }

    pub fn key(mut self, key: impl Into<String>) -> Self {
        self.key = Some(key.into());
        self
    }

    pub fn gap(mut self, gap: f32) -> Self {
        self.row_gap = gap.max(0.0);
        self.column_gap = gap.max(0.0);
        self
    }

    pub fn gaps(mut self, row_gap: f32, column_gap: f32) -> Self {
        self.row_gap = row_gap.max(0.0);
        self.column_gap = column_gap.max(0.0);
        self
    }

    pub fn padding(mut self, padding: f32) -> Self {
        self.padding = EdgeInsets::uniform(padding);
        self
    }

    pub fn padding_edges(mut self, padding: EdgeInsets) -> Self {
        self.padding = padding;
        self
    }

    pub fn child(mut self, child: El) -> Self {
        self.children.push(child);
        self
    }

    pub fn children(mut self, children: Vec<El>) -> Self {
        self.children = children;
        self
    }

    pub fn build(self) -> El {
        let mut element = el()
            .equal_columns(self.columns)
            .gaps(self.row_gap, self.column_gap);
        if let Some(key) = self.key {
            element = element.key(key);
        }
        element = apply_insets(element, self.padding);
        for child in self.children {
            element.push_child(child);
        }
        element
    }

    pub fn el(self) -> El {
        self.build()
    }
}

/// Responsive auto-fill grid for variable-sized cards/tiles. Rune computes as many columns as
/// fit at `min_tile_width`, then stretches columns equally to use the row width.
pub struct VariableSizedWrapGrid {
    key: Option<String>,
    min_tile_width: f32,
    row_gap: f32,
    column_gap: f32,
    padding: EdgeInsets,
    children: Vec<El>,
}

impl VariableSizedWrapGrid {
    pub fn new(min_tile_width: f32) -> Self {
        Self {
            key: None,
            min_tile_width: min_tile_width.max(1.0),
            row_gap: 0.0,
            column_gap: 0.0,
            padding: EdgeInsets::uniform(0.0),
            children: Vec::new(),
        }
    }

    pub fn key(mut self, key: impl Into<String>) -> Self {
        self.key = Some(key.into());
        self
    }

    pub fn gap(mut self, gap: f32) -> Self {
        self.row_gap = gap.max(0.0);
        self.column_gap = gap.max(0.0);
        self
    }

    pub fn gaps(mut self, row_gap: f32, column_gap: f32) -> Self {
        self.row_gap = row_gap.max(0.0);
        self.column_gap = column_gap.max(0.0);
        self
    }

    pub fn padding(mut self, padding: f32) -> Self {
        self.padding = EdgeInsets::uniform(padding);
        self
    }

    pub fn padding_edges(mut self, padding: EdgeInsets) -> Self {
        self.padding = padding;
        self
    }

    pub fn child(mut self, child: El) -> Self {
        self.children.push(child);
        self
    }

    pub fn children(mut self, children: Vec<El>) -> Self {
        self.children = children;
        self
    }

    pub fn build(self) -> El {
        let mut element = el()
            .auto_fill_columns(self.min_tile_width)
            .gaps(self.row_gap, self.column_gap);
        if let Some(key) = self.key {
            element = element.key(key);
        }
        element = apply_insets(element, self.padding);
        for child in self.children {
            element.push_child(child);
        }
        element
    }

    pub fn el(self) -> El {
        self.build()
    }
}

/// Named child slot in a [`RelativePanel`].
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum RelativePanelSlot {
    TopLeft,
    TopCenter,
    TopRight,
    CenterLeft,
    #[default]
    Center,
    CenterRight,
    BottomLeft,
    BottomCenter,
    BottomRight,
    Fill,
}

/// Simple positioning panel for common relative placement cases.
///
/// Slot children are out-of-flow overlays, so they do not affect each other's layout. `Fill`
/// children stretch to the panel bounds; all other slots preserve their natural size.
pub struct RelativePanel {
    key: Option<String>,
    children: Vec<(RelativePanelSlot, El)>,
}

impl RelativePanel {
    pub fn new() -> Self {
        Self {
            key: None,
            children: Vec::new(),
        }
    }

    pub fn key(mut self, key: impl Into<String>) -> Self {
        self.key = Some(key.into());
        self
    }

    pub fn child(mut self, slot: RelativePanelSlot, child: El) -> Self {
        self.children.push((slot, child));
        self
    }

    fn positioned(slot: RelativePanelSlot, child: El) -> El {
        let pinned = || el().pin(Some(0.0), Some(0.0), Some(0.0), Some(0.0));
        match slot {
            RelativePanelSlot::TopLeft => child.absolute(0.0, 0.0),
            RelativePanelSlot::TopCenter => pinned().justify_center().child(child),
            RelativePanelSlot::TopRight => pinned().justify_end().child(child),
            RelativePanelSlot::CenterLeft => pinned().items_center().child(child),
            RelativePanelSlot::Center => pinned().center().child(child),
            RelativePanelSlot::CenterRight => pinned().items_center().justify_end().child(child),
            RelativePanelSlot::BottomLeft => pinned().items_end().child(child),
            RelativePanelSlot::BottomCenter => pinned().items_end().justify_center().child(child),
            RelativePanelSlot::BottomRight => pinned().items_end().justify_end().child(child),
            RelativePanelSlot::Fill => child
                .pin(Some(0.0), Some(0.0), Some(0.0), Some(0.0))
                .w_full()
                .h_full(),
        }
    }

    pub fn build(self) -> El {
        let mut root = el();
        if let Some(key) = self.key {
            root = root.key(key);
        }
        for (slot, child) in self.children {
            root.push_child(Self::positioned(slot, child));
        }
        root
    }

    pub fn el(self) -> El {
        self.build()
    }
}

impl Default for RelativePanel {
    fn default() -> Self {
        Self::new()
    }
}

/// Aspect-ratio-constrained child container, backed by Rune's `.aspect_fit(ratio)`.
pub struct Viewbox {
    key: Option<String>,
    ratio: f32,
    width: Option<f32>,
    height: Option<f32>,
    max_width: Option<f32>,
    max_height: Option<f32>,
    child: Option<El>,
}

impl Viewbox {
    pub fn new(ratio: f32) -> Self {
        Self {
            key: None,
            ratio: if ratio.is_finite() && ratio > 0.0 {
                ratio
            } else {
                1.0
            },
            width: None,
            height: None,
            max_width: None,
            max_height: None,
            child: None,
        }
    }

    pub fn key(mut self, key: impl Into<String>) -> Self {
        self.key = Some(key.into());
        self
    }

    /// Convenience upper width bound for the fitted box. Rune's aspect-fit layout derives the
    /// other side rather than honoring exact independent width and height.
    pub fn width(mut self, width: f32) -> Self {
        self.width = Some(width);
        self
    }

    /// Convenience upper height bound for the fitted box.
    pub fn height(mut self, height: f32) -> Self {
        self.height = Some(height);
        self
    }

    pub fn max_width(mut self, max_width: f32) -> Self {
        self.max_width = Some(max_width);
        self
    }

    pub fn max_height(mut self, max_height: f32) -> Self {
        self.max_height = Some(max_height);
        self
    }

    pub fn child(mut self, child: El) -> Self {
        self.child = Some(child);
        self
    }

    pub fn build(self) -> El {
        let mut element = el().aspect_fit(self.ratio);
        if let Some(key) = self.key {
            element = element.key(key);
        }
        if let Some(width) = self.width {
            element = element.max_w(width);
        }
        if let Some(height) = self.height {
            element = element.max_h(height);
        }
        if let Some(max_width) = self.max_width {
            element = element.max_w(max_width);
        }
        if let Some(max_height) = self.max_height {
            element = element.max_h(max_height);
        }
        element.child(self.child.unwrap_or_else(el).w_full().h_full())
    }

    pub fn el(self) -> El {
        self.build()
    }
}
