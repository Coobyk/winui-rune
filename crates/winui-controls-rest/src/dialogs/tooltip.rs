//! WinUI 3 Tooltip surface and anchored mounting.

use rune::{Align, El, Side, Transition, el};
use winui_tokens::{BackdropMaterial, ElevationLevel, WinUiMetrics, WinUiTheme};

use winui_controls_core::{OverlayLayer, apply_elevation_shadow};

use super::pad_insets;

/// Pixel-faithful WinUI 3 Tooltip.
///
/// The tooltip uses 4 px overlay corners, acrylic/fallback surface fill, a 1 px flyout stroke,
/// tooltip elevation (depth 16), exact `9,6,9,8` padding, Caption typography, and a 320 px
/// maximum width. It is non-modal and does not install a dismissal scrim.
pub struct Tooltip {
    theme: WinUiTheme,
    key: String,
    text: Option<String>,
    content: Option<El>,
    solid: bool,
    gap: f32,
}

impl Tooltip {
    pub fn new(theme: WinUiTheme) -> Self {
        Self {
            theme,
            key: "winui-tooltip".into(),
            text: None,
            content: None,
            solid: false,
            gap: 4.0,
        }
    }

    pub fn with_text(theme: WinUiTheme, text: impl Into<String>) -> Self {
        Self::new(theme).text(text)
    }

    pub fn key(mut self, key: impl Into<String>) -> Self {
        self.key = key.into();
        self
    }

    pub fn text(mut self, text: impl Into<String>) -> Self {
        self.text = Some(text.into());
        self.content = None;
        self
    }

    /// Uses custom content instead of simple Caption text. The caller owns custom content styling.
    pub fn content(mut self, content: El) -> Self {
        self.content = Some(content);
        self.text = None;
        self
    }

    /// Uses the opaque solid tertiary fallback instead of in-app acrylic. Useful for inline
    /// documentation cards and high-contrast-like forced-color previews.
    pub fn solid(mut self, solid: bool) -> Self {
        self.solid = solid;
        self
    }

    pub fn gap(mut self, gap: f32) -> Self {
        self.gap = gap;
        self
    }

    /// Builds the unpositioned tooltip surface for inline previews.
    pub fn build_surface(self) -> El {
        let metrics = WinUiMetrics::default();
        let high_contrast = self.theme.mode.is_high_contrast();
        let fill = if self.solid || high_contrast {
            self.theme.colors.solid_bg_tertiary
        } else if self.theme.mode.is_dark() {
            self.theme.colors.acrylic_default_fallback.alpha(0.88)
        } else {
            self.theme.colors.acrylic_default_fallback.alpha(0.92)
        };
        let blur = BackdropMaterial::Acrylic
            .spec(self.theme.mode, &self.theme.colors)
            .blur_sigma;

        let mut surface = el()
            .key(self.key)
            .role("tooltip")
            .max_w(metrics.tooltip_max_width)
            .self_start()
            .radius(4.0)
            .fill(fill)
            .border(1.0, self.theme.colors.surface_stroke_flyout)
            .hit()
            .transition(Transition::opacity().combined(Transition::scale(0.98)));
        surface = pad_insets(surface, metrics.tooltip_border_padding);
        if !high_contrast && !self.solid {
            surface = surface.backdrop_blur(blur);
        }
        surface = apply_elevation_shadow(surface, &self.theme, ElevationLevel::Tooltip);

        let content = if let Some(content) = self.content {
            content
        } else {
            winui_controls_core::winui_text(
                self.text.unwrap_or_default(),
                self.theme.typeface().caption,
                self.theme.colors.text_primary,
            )
            .wrap()
        };
        surface.child(content)
    }

    /// Mounts the tooltip centered on `side` of the keyed anchor.
    pub fn mount(self, anchor_key: impl Into<String>, side: Side, overlays: &mut OverlayLayer) {
        let gap = self.gap;
        overlays.push(self.build_surface().anchored_fit(
            anchor_key.into(),
            side,
            Align::Center,
            gap,
        ));
    }
}
