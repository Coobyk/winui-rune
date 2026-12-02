#![forbid(unsafe_code)]

//! Core architecture and primitives for Windows 11 / WinUI 3 controls in Rune.

use rune::tok::type_;
use rune::{Color, El, TextStyle, el};
use winui_icons::FluentIcon;
use winui_tokens::{WinUiTheme, radii, spacing};

pub mod chrome;
pub mod primitives;
#[doc(hidden)]
pub mod shared;

pub use chrome::{ChromeStyle, TitleBar, WindowShell, title_bar, window_backdrop, window_shell};
pub use primitives::{
    FOCUS_VISUAL_MARGIN, FOCUS_VISUAL_PRIMARY_THICKNESS, FOCUS_VISUAL_SECONDARY_THICKNESS,
    apply_control_state, apply_elevation_border, apply_elevation_shadow, apply_focus_visual,
    apply_focus_visual_margin, control_state_fill, divider_h, divider_v,
    focus_visual_secondary_stroke, focus_visual_wrapper, focus_visual_wrapper_margin, modal_host,
    modal_scrim, selection_pill_horizontal, selection_pill_vertical,
    selection_pill_vertical_with_radius, surface_card, surface_flyout, surface_layer, winui_text,
};
pub use winui_icons::FluentIcon as WinUiFluentIcon;

/// Full-window overlay mounting stack, in paint and hit order.
///
/// Push anchored flyouts, tooltips, dialogs, scrims, and toast regions here, then mount the
/// layer at the application root with [`winui_root`]. Later items draw and hit-test above
/// earlier items.
pub struct OverlayLayer {
    items: Vec<El>,
}

impl OverlayLayer {
    pub fn new() -> Self {
        Self { items: Vec::new() }
    }

    pub fn push(&mut self, item: El) -> &mut Self {
        self.items.push(item);
        self
    }

    pub fn is_empty(&self) -> bool {
        self.items.is_empty()
    }

    pub fn len(&self) -> usize {
        self.items.len()
    }

    pub fn into_vec(self) -> Vec<El> {
        self.items
    }
}

impl Default for OverlayLayer {
    fn default() -> Self {
        Self::new()
    }
}

impl From<Vec<El>> for OverlayLayer {
    fn from(items: Vec<El>) -> Self {
        Self { items }
    }
}

impl IntoIterator for OverlayLayer {
    type Item = El;
    type IntoIter = std::vec::IntoIter<El>;

    fn into_iter(self) -> Self::IntoIter {
        self.items.into_iter()
    }
}

/// Mounts the base window content and every overlay above it in one full-window root.
///
/// Anchored overlays should be pushed into [`OverlayLayer`] rather than embedded beside their
/// triggers so they can escape clipping ancestors. Overlay order is preserved.
pub fn winui_root(theme: &WinUiTheme, content: El, overlays: OverlayLayer) -> El {
    el().key("winui-root")
        .w_full()
        .h_full()
        .fill(theme.colors.solid_bg_base)
        .children(std::iter::once(content.w_full().h_full()).chain(overlays.into_vec()))
}

/// Interaction visual state. `Rest` is the normal live control path: controls use Rune's
/// native hover and press replacements. `Hover`, `Pressed`, and `Disabled` force a static
/// visual for galleries, documentation, and deterministic headless snapshots.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum ControlState {
    #[default]
    Rest,
    Hover,
    Pressed,
    Disabled,
}

/// Layout orientation shared by controls such as separators, sliders, and navigation surfaces.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum Orientation {
    #[default]
    Horizontal,
    Vertical,
}

/// Standard Windows status severity.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum Severity {
    #[default]
    Informational,
    Success,
    Warning,
    Error,
}

/// Icon input accepted by chrome and future controls.
///
/// `Fluent` uses the vector-backed [`FluentIcon`] catalog. `Glyph` is a compatibility escape
/// hatch for glyph fonts or Unicode placeholders. `Path` draws custom SVG path data in the
/// control color, either filled or as a round-capped stroke.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum IconSource {
    Fluent(FluentIcon),
    Glyph(char),
    Path {
        d: &'static str,
        view_box: f32,
        filled: bool,
    },
}

impl IconSource {
    pub fn el(self, size: f32, color: Color) -> El {
        match self {
            IconSource::Fluent(icon) => icon.el(size, color),
            IconSource::Glyph(glyph) => rune::text(glyph.to_string())
                .font(TextStyle::new(size, 400.0))
                .color(color)
                .a11y_hidden(),
            IconSource::Path {
                d,
                view_box,
                filled,
            } => winui_icons::path_icon(d, view_box, size, color, filled),
        }
    }
}

/// Wave 1 compatibility helper: render a Fluent icon as a text glyph.
pub fn icon_glyph(icon: FluentIcon, size: f32, weight: f32, color: Color) -> El {
    rune::text(icon.glyph().to_string())
        .font(TextStyle::new(size, weight))
        .color(color)
}

/// Wave 1 compatibility primary button retained for the smoke-test gallery.
pub fn primary_button<S: 'static>(
    key: impl Into<String>,
    label: impl Into<String>,
    accent: Color,
    on_press: impl Fn(&mut S) + 'static,
) -> El {
    let label = label.into();
    el().key(key)
        .role("button")
        .label(label.clone())
        .focusable(true)
        .hit()
        .h(32.0)
        .px(spacing::LG)
        .center()
        .radius(radii::CONTROL)
        .fill(accent)
        .press(Color::BLACK.alpha(0.12))
        .focus_ring(2.0, 2.0, Color::WHITE)
        .on_press(on_press)
        .child(
            rune::text(label)
                .font(type_::LABEL)
                .color(Color::BLACK)
                .a11y_hidden(),
        )
}

/// Alias used by newer gallery code for the Wave 1 accent button.
pub fn accent_button<S: 'static>(
    key: impl Into<String>,
    label: impl Into<String>,
    accent: Color,
    on_press: impl Fn(&mut S) + 'static,
) -> El {
    primary_button(key, label, accent, on_press)
}

/// Wave 1 compatibility subtle badge retained for the smoke-test gallery.
pub fn subtle_badge(label: impl Into<String>, foreground: Color, background: Color) -> El {
    let label = label.into();
    el().h(24.0)
        .px(spacing::SM)
        .center()
        .radius(radii::CONTROL)
        .fill(background)
        .child(rune::text(label).font(type_::LABEL).color(foreground))
}

#[cfg(test)]
mod tests;
