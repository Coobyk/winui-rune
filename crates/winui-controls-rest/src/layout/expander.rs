//! WinUI 3 `Expander`: a card header with a subtle chevron button and an attached
//! expanding content body.

use std::rc::Rc;

use rune::{Cursor, El, Transition, col, el, row};
use winui_icons::FluentIcon;
use winui_tokens::{ThemeMode, WinUiMetrics, WinUiMotion, WinUiRadii, WinUiTheme, rgb8};

use winui_controls_core::ControlState;
use winui_controls_core::primitives::{apply_focus_visual, control_micro_motion, winui_text};

type ToggleCallback<S> = Rc<dyn Fn(&mut S, bool) + 'static>;

/// Direction in which an [`Expander`]'s content opens.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum ExpandDirection {
    /// Content opens below the header. This is the normal Windows 11 direction.
    #[default]
    Down,
    /// Content opens above the header.
    Up,
}

fn expander_stroke(theme: &WinUiTheme) -> rune::Color {
    match theme.mode {
        ThemeMode::Dark => rgb8(0x27, 0x27, 0x27),
        ThemeMode::Light => rgb8(0xEC, 0xEC, 0xEC),
        ThemeMode::HighContrast(_) => theme.colors.card_stroke_default,
    }
}

/// Header border widths in Rune's `[top, right, bottom, left]` order.
pub(super) fn expander_header_border_widths(
    direction: ExpandDirection,
    expanded: bool,
) -> [f32; 4] {
    if !expanded {
        [1.0, 1.0, 1.0, 1.0]
    } else if direction == ExpandDirection::Up {
        [0.0, 1.0, 1.0, 1.0]
    } else {
        [1.0, 1.0, 1.0, 1.0]
    }
}

/// Expanded-body border widths in Rune's `[top, right, bottom, left]` order.
pub(super) fn expander_body_border_widths(direction: ExpandDirection) -> [f32; 4] {
    if direction == ExpandDirection::Up {
        [1.0, 1.0, 1.0, 1.0]
    } else {
        [0.0, 1.0, 1.0, 1.0]
    }
}

/// A Windows 11 `Expander`.
///
/// The control is controlled: pass the current expansion state and update application state in
/// `on_toggle`. Geometry follows Windows App SDK 1.8 exactly: 48 px minimum header height,
/// 16 px left header padding, a 32 px chevron target with a 12 px glyph, and 16 px content
/// padding. The card uses the 4 px control radius; expanded corners are squared where the
/// header and body attach.
pub struct Expander<S: 'static> {
    key: String,
    header: String,
    header_content: Option<El>,
    content: Option<El>,
    expanded: bool,
    direction: ExpandDirection,
    state: ControlState,
    disabled: bool,
    on_toggle: Option<ToggleCallback<S>>,
}

impl<S: 'static> Expander<S> {
    pub fn new(key: impl Into<String>, header: impl Into<String>) -> Self {
        Self {
            key: key.into(),
            header: header.into(),
            header_content: None,
            content: None,
            expanded: false,
            direction: ExpandDirection::Down,
            state: ControlState::Rest,
            disabled: false,
            on_toggle: None,
        }
    }

    /// Replaces the default body-text header with arbitrary header content.
    pub fn header_content(mut self, content: El) -> Self {
        self.header_content = Some(content);
        self
    }

    pub fn content(mut self, content: El) -> Self {
        self.content = Some(content);
        self
    }

    pub fn expanded(mut self, expanded: bool) -> Self {
        self.expanded = expanded;
        self
    }

    pub fn direction(mut self, direction: ExpandDirection) -> Self {
        self.direction = direction;
        self
    }

    /// Forces a visual state for gallery snapshots. Normal interactive controls should use
    /// `ControlState::Rest`.
    pub fn state(mut self, state: ControlState) -> Self {
        self.state = state;
        self
    }

    pub fn disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }

    /// Called with the requested expansion state when the header is activated.
    pub fn on_toggle(mut self, f: impl Fn(&mut S, bool) + 'static) -> Self {
        self.on_toggle = Some(Rc::new(f));
        self
    }

    /// The icon WinUI shows for an expansion state. As in WinUI, the chevron communicates
    /// expanded/collapsed state rather than the direction in which the body is placed.
    pub fn chevron_icon(_direction: ExpandDirection, expanded: bool) -> FluentIcon {
        if expanded {
            FluentIcon::ChevronUp
        } else {
            FluentIcon::ChevronDown
        }
    }

    pub fn build(self, theme: &WinUiTheme) -> El {
        let metrics = WinUiMetrics::default();
        let radii = WinUiRadii::default();
        let state = if self.disabled {
            ControlState::Disabled
        } else {
            self.state
        };
        let disabled = state == ControlState::Disabled;
        let ink = if disabled {
            theme.colors.text_disabled
        } else {
            theme.colors.text_primary
        };
        let root_key = self.key;
        let header_key = format!("{root_key}-header");
        let content_key = format!("{root_key}-content");
        let chevron_key = format!("{root_key}-chevron");
        let radius = radii.control;
        let up = self.direction == ExpandDirection::Up;
        let expanded = self.expanded;

        let header_corners = if !expanded {
            [radius, radius, radius, radius]
        } else if up {
            [0.0, 0.0, radius, radius]
        } else {
            [radius, radius, 0.0, 0.0]
        };
        let body_corners = if up {
            [radius, radius, 0.0, 0.0]
        } else {
            [0.0, 0.0, radius, radius]
        };

        let mut heading = row()
            .key(header_key)
            .role("button")
            .label(self.header.clone())
            .expanded(expanded)
            .controls(content_key.clone())
            .w_full()
            .min_h(metrics.expander_min_height)
            .center_y()
            .pl(metrics.expander_header_padding.left)
            .pr(metrics.expander_chevron_margin.right)
            .corners(header_corners)
            .clip_corners(header_corners)
            .fill(theme.colors.card_bg_default)
            .hit()
            .focusable(!disabled)
            .press_on_return()
            .cursor(Cursor::Pointer);
        heading = if expanded {
            heading.border_sides(
                expander_header_border_widths(self.direction, true),
                expander_stroke(&theme),
            )
        } else {
            heading.border(1.0, expander_stroke(&theme))
        };
        heading = apply_focus_visual(heading, theme, radius);
        if disabled {
            heading = heading.disabled(true);
        }

        let toggle = if disabled { None } else { self.on_toggle };
        let header_content = self.header_content.unwrap_or_else(|| {
            winui_text(self.header.clone(), theme.typeface().body, ink).truncate()
        });
        heading.push_child(el().grow(1.0).min_w(0.0).center_y().child(header_content));

        let chevron_fill = match state {
            ControlState::Hover => theme.colors.subtle_fill_secondary,
            ControlState::Pressed => theme.colors.subtle_fill_tertiary,
            ControlState::Rest | ControlState::Disabled => theme.colors.subtle_fill_transparent,
        };
        let mut chevron_well = el()
            .key(chevron_key)
            .size(
                metrics.expander_chevron_button_size,
                metrics.expander_chevron_button_size,
            )
            .ml(metrics.expander_chevron_margin.left)
            .center()
            .radius(radii.control)
            .fill(chevron_fill)
            .hover_alone()
            .a11y_hidden();
        if state == ControlState::Rest {
            chevron_well = chevron_well
                .hover_fill(theme.colors.subtle_fill_secondary)
                .press_fill(theme.colors.subtle_fill_tertiary);
            chevron_well = control_micro_motion(chevron_well);
        }
        if let Some(toggle) = toggle.clone() {
            chevron_well = chevron_well
                .hit()
                .cursor(Cursor::Pointer)
                .on_press(move |s: &mut S| toggle(s, !expanded));
        }
        chevron_well.push_child(
            Self::chevron_icon(self.direction, expanded)
                .el(metrics.expander_chevron_glyph_size, ink),
        );
        heading.push_child(chevron_well);
        if let Some(toggle) = toggle {
            heading = heading.on_press(move |s: &mut S| toggle(s, !expanded));
        }

        let mut root = col()
            .key(root_key)
            .w_full()
            .clip_corners([radius, radius, radius, radius]);
        let body_content = self.content.unwrap_or_else(el);
        if expanded {
            let mut body = col()
                .key(content_key)
                .w_full()
                .min_h(48.0)
                .padding(metrics.expander_content_padding)
                .corners(body_corners)
                .clip_corners(body_corners)
                .fill(theme.colors.card_bg_secondary)
                .border_sides(
                    expander_body_border_widths(self.direction),
                    expander_stroke(&theme),
                )
                .motion(WinUiMotion::expander())
                .transition(Transition::opacity().combined(Transition::scale(0.98)));
            body.push_child(body_content);
            if up {
                root.push_child(body);
                root.push_child(heading);
            } else {
                root.push_child(heading);
                root.push_child(body);
            }
        } else {
            root.push_child(heading);
        }
        root
    }

    pub fn el(self, theme: &WinUiTheme) -> El {
        self.build(theme)
    }
}
