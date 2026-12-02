//! WinUI 3 `SplitView` layout with inline, compact, overlay, and compact-overlay modes.

use std::rc::Rc;

use rune::{Edge, El, Transition, el, row};
use winui_tokens::{ElevationLevel, WinUiMotion, WinUiTheme};

use winui_controls_core::primitives::apply_elevation_shadow;

type DismissCallback<S> = Rc<dyn Fn(&mut S) + 'static>;

/// How a [`SplitView`] pane interacts with its content.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum SplitViewDisplayMode {
    /// Opening the pane takes width away from the content.
    Inline,
    /// The compact strip remains inline while opening expands the inline pane.
    CompactInline,
    /// The pane floats above content and does not reserve content width. This is WinUI's
    /// documented `SplitView.DisplayMode` default.
    #[default]
    Overlay,
    /// A compact strip always reserves width; the expanded portion overlays content.
    CompactOverlay,
}

/// Side of the content on which the pane appears.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum SplitViewPanePlacement {
    #[default]
    Left,
    Right,
}

/// Inner pane-edge border widths in Rune's `[top, right, bottom, left]` order.
pub(super) fn split_view_inner_border_widths(placement: SplitViewPanePlacement) -> [f32; 4] {
    match placement {
        SplitViewPanePlacement::Left => [0.0, 1.0, 0.0, 0.0],
        SplitViewPanePlacement::Right => [0.0, 0.0, 0.0, 1.0],
    }
}

/// Width of the inline pane for a mode/state pair.
pub fn split_view_pane_width(
    mode: SplitViewDisplayMode,
    open: bool,
    open_pane_length: f32,
    compact_pane_length: f32,
) -> f32 {
    match mode {
        SplitViewDisplayMode::Inline => {
            if open {
                open_pane_length
            } else {
                0.0
            }
        }
        SplitViewDisplayMode::CompactInline => {
            if open {
                open_pane_length
            } else {
                compact_pane_length
            }
        }
        // CompactOverlay permanently reserves only its compact strip; the expanded pane overlays.
        SplitViewDisplayMode::CompactOverlay => compact_pane_length,
        SplitViewDisplayMode::Overlay => 0.0,
    }
}

/// A controlled WinUI 3 `SplitView`.
///
/// Inline width changes animate with WinUI's 167 ms fast-invoke token. Overlay panes use the
/// flyout elevation ladder and can be light-dismissed through `on_light_dismiss`.
pub struct SplitView<S: 'static> {
    key: String,
    display_mode: SplitViewDisplayMode,
    placement: SplitViewPanePlacement,
    open_pane_length: f32,
    compact_pane_length: f32,
    is_pane_open: bool,
    pane: Option<El>,
    content: Option<El>,
    light_dismiss: bool,
    on_light_dismiss: Option<DismissCallback<S>>,
}

impl<S: 'static> SplitView<S> {
    pub fn new(key: impl Into<String>) -> Self {
        Self {
            key: key.into(),
            display_mode: SplitViewDisplayMode::default(),
            placement: SplitViewPanePlacement::default(),
            open_pane_length: 320.0,
            compact_pane_length: 48.0,
            is_pane_open: false,
            pane: None,
            content: None,
            light_dismiss: true,
            on_light_dismiss: None,
        }
    }

    pub fn display_mode(mut self, display_mode: SplitViewDisplayMode) -> Self {
        self.display_mode = display_mode;
        self
    }

    pub fn pane_placement(mut self, placement: SplitViewPanePlacement) -> Self {
        self.placement = placement;
        self
    }

    pub fn open_pane_length(mut self, open_pane_length: f32) -> Self {
        self.open_pane_length = open_pane_length.max(0.0);
        self
    }

    pub fn compact_pane_length(mut self, compact_pane_length: f32) -> Self {
        self.compact_pane_length = compact_pane_length.max(0.0);
        self
    }

    pub fn is_pane_open(mut self, is_pane_open: bool) -> Self {
        self.is_pane_open = is_pane_open;
        self
    }

    pub fn pane(mut self, pane: El) -> Self {
        self.pane = Some(pane);
        self
    }

    pub fn content(mut self, content: El) -> Self {
        self.content = Some(content);
        self
    }

    pub fn light_dismiss(mut self, light_dismiss: bool) -> Self {
        self.light_dismiss = light_dismiss;
        self
    }

    /// Called when the translucent light-dismiss area is pressed. Update `is_pane_open` in the
    /// callback; the split view itself remains controlled.
    pub fn on_light_dismiss(mut self, f: impl Fn(&mut S) + 'static) -> Self {
        self.on_light_dismiss = Some(Rc::new(f));
        self
    }

    fn pane_chrome(
        key: String,
        pane: El,
        width: f32,
        placement: SplitViewPanePlacement,
        elevated: bool,
        theme: &WinUiTheme,
    ) -> El {
        // Divider is on the edge touching content. High contrast token resolution is already
        // handled in WinUiColors.
        let border = split_view_inner_border_widths(placement);
        let fill = if elevated {
            if theme.mode.is_high_contrast() {
                theme.colors.card_bg_solid
            } else {
                theme.colors.solid_bg_tertiary
            }
        } else {
            theme.colors.solid_bg_base_alt
        };
        let mut pane_el = el()
            .key(key)
            .role("navigation")
            .w(width)
            .h_full()
            .clip_rounded(0.0)
            .fill(fill)
            .border_sides(border, theme.colors.divider_stroke_default)
            .motion(WinUiMotion::fast_invoke())
            .animate_layout()
            .child(pane.w_full().h_full());
        if elevated {
            pane_el = apply_elevation_shadow(pane_el, theme, ElevationLevel::Tooltip);
        }
        pane_el
    }

    pub fn build(self, theme: &WinUiTheme) -> El {
        let key = self.key;
        let pane = self.pane.unwrap_or_else(el);
        let content = self
            .content
            .unwrap_or_else(el)
            .grow(1.0)
            .min_w(0.0)
            .min_h(0.0)
            .h_full();
        let left = self.placement == SplitViewPanePlacement::Left;
        let inline_width = split_view_pane_width(
            self.display_mode,
            self.is_pane_open,
            self.open_pane_length,
            self.compact_pane_length,
        );

        let inline_pane = Self::pane_chrome(
            format!("{key}-pane"),
            pane.clone(),
            inline_width,
            self.placement,
            false,
            theme,
        );
        let mut root = row()
            .key(key.clone())
            .w_full()
            .h_full()
            .motion(WinUiMotion::fast_invoke())
            .animate_layout();

        let overlaying = matches!(
            self.display_mode,
            SplitViewDisplayMode::Overlay | SplitViewDisplayMode::CompactOverlay
        ) && self.is_pane_open;

        // CompactOverlay keeps a compact strip inline even while its expanded pane is floating.
        let strip_needed = self.display_mode == SplitViewDisplayMode::CompactOverlay && overlaying;
        if overlaying {
            if strip_needed {
                let strip = Self::pane_chrome(
                    format!("{key}-compact-strip"),
                    el(),
                    self.compact_pane_length,
                    self.placement,
                    false,
                    theme,
                );
                if left {
                    root.push_child(strip.clone());
                }
                root.push_child(content);
                if !left {
                    root.push_child(strip);
                }
            } else {
                root.push_child(content);
            }

            if self.light_dismiss {
                let mut scrim = el()
                    .key(format!("{key}-light-dismiss"))
                    .pin(Some(0.0), Some(0.0), Some(0.0), Some(0.0))
                    .fill(theme.colors.smoke_fill_default.alpha(0.01))
                    .hit()
                    .a11y_hidden();
                if let Some(on_dismiss) = self.on_light_dismiss {
                    scrim = scrim.on_press(move |s: &mut S| on_dismiss(s));
                }
                root.push_child(scrim);
            }

            let edge = if left { Edge::Leading } else { Edge::Trailing };
            let mut floating = Self::pane_chrome(
                format!("{key}-overlay-pane"),
                pane,
                self.open_pane_length,
                self.placement,
                true,
                theme,
            )
            .transition(Transition::move_edge(edge).combined(Transition::opacity()))
            .motion(WinUiMotion::fast_invoke());
            floating = if left {
                floating.pin(Some(0.0), Some(0.0), None, Some(0.0))
            } else {
                floating.pin(None, Some(0.0), Some(0.0), Some(0.0))
            };
            root.push_child(floating);
        } else {
            let inline_visible = inline_width > 0.0;
            if left {
                if inline_visible {
                    root.push_child(inline_pane);
                }
                root.push_child(content);
            } else {
                root.push_child(content);
                if inline_visible {
                    root.push_child(inline_pane);
                }
            }
        }
        root
    }

    pub fn el(self, theme: &WinUiTheme) -> El {
        self.build(theme)
    }
}
