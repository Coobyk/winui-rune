//! Anchored WinUI 3 Flyout surface.

use rune::{Align, El, ScrollSpec, Side, col, el};
use winui_tokens::{WinUiMetrics, WinUiTheme};

use winui_controls_core::OverlayLayer;

use crate::menus::flyout_transition;

use super::{
    Action, action, escape_dismiss, light_dismiss_layer, pad_insets, surface_flyout_column,
};

/// WinUI 3 Flyout builder.
///
/// The surface uses in-app acrylic with a fallback-filled backdrop blur, an 8 px overlay radius,
/// 1 px flyout stroke, flyout elevation, scale/fade entrance motion, exact `16,15,16,17`
/// content padding, and the 96–456 x 40–758 px size constraints.
pub struct Flyout<S: 'static> {
    theme: WinUiTheme,
    key: String,
    content: El,
    label: Option<String>,
    side: Side,
    align: Align,
    gap: f32,
    light_dismiss: bool,
    on_dismiss: Option<Action<S>>,
}

impl<S: 'static> Flyout<S> {
    pub fn new(theme: WinUiTheme) -> Self {
        Self {
            theme,
            key: "winui-flyout".into(),
            content: el(),
            label: None,
            side: Side::Bottom,
            align: Align::Center,
            gap: 4.0,
            light_dismiss: true,
            on_dismiss: None,
        }
    }

    pub fn key(mut self, key: impl Into<String>) -> Self {
        self.key = key.into();
        self
    }

    pub fn content(mut self, content: El) -> Self {
        self.content = content;
        self
    }

    pub fn label(mut self, label: impl Into<String>) -> Self {
        self.label = Some(label.into());
        self
    }

    pub fn placement(mut self, side: Side, align: Align) -> Self {
        self.side = side;
        self.align = align;
        self
    }

    pub fn gap(mut self, gap: f32) -> Self {
        self.gap = gap;
        self
    }

    pub fn light_dismiss(mut self, enabled: bool) -> Self {
        self.light_dismiss = enabled;
        self
    }

    pub fn on_dismiss(mut self, on_dismiss: impl Fn(&mut S) + 'static) -> Self {
        self.on_dismiss = Some(action(on_dismiss));
        self
    }

    /// Builds the flyout surface without positioning it, for inline gallery previews.
    pub fn build_surface(self) -> El {
        let metrics = WinUiMetrics::default();
        let mut surface = surface_flyout_column(&self.theme)
            .key(self.key.clone())
            .transition(flyout_transition(self.side))
            .hit()
            .on_press(|_: &mut S| {})
            .self_start()
            .min_w(metrics.flyout_min_width)
            .max_w(metrics.flyout_max_width)
            .min_h(metrics.flyout_min_height)
            .max_h(metrics.flyout_max_height)
            .role("dialog");
        surface = pad_insets(surface, metrics.flyout_content_padding);
        if let Some(label) = self.label {
            surface = surface.label(label);
        }
        let content_scroll = col()
            .key(format!("{}-content-scroll", self.key))
            .shrink()
            .min_h(0.0)
            .scroll(ScrollSpec::default())
            .child(self.content);
        escape_dismiss(surface.child(content_scroll), self.on_dismiss)
    }

    /// Mounts a transparent light-dismiss layer and the anchored flyout above it.
    pub fn mount(self, anchor_key: impl Into<String>, overlays: &mut OverlayLayer) {
        let key = self.key.clone();
        let side = self.side;
        let align = self.align;
        let gap = self.gap;
        let light_dismiss = self.light_dismiss;
        let on_dismiss = self.on_dismiss.clone();
        let surface = self.build_surface();

        let positioned = surface.anchored_fit(anchor_key.into(), side, align, gap);
        if light_dismiss {
            overlays
                .push(light_dismiss_layer(format!("{key}-scrim"), on_dismiss).child(positioned));
        } else {
            overlays.push(positioned);
        }
    }
}
