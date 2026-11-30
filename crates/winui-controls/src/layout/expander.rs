//! WinUI 3 `Expander`: a card header with a subtle chevron button and an attached
//! expanding content body.

use std::rc::Rc;

use rune::{col, el, row, Cursor, El, Transition};
use winui_icons::FluentIcon;
use winui_tokens::{WinUiMetrics, WinUiMotion, WinUiRadii, WinUiTheme, WinUiType};

use crate::primitives::{apply_control_state, apply_focus_visual, divider_h, winui_text};
use crate::ControlState;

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
        let secondary = if disabled {
            theme.colors.text_disabled
        } else {
            theme.colors.text_secondary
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
            .hit()
            .focusable(!disabled)
            .press_on_return()
            .cursor(Cursor::Pointer);
        heading = apply_control_state(
            heading,
            state,
            theme.colors.card_bg_default,
            theme.colors.control_fill_secondary,
            theme.colors.control_fill_tertiary,
            theme.colors.control_fill_disabled,
        );
        heading = if expanded {
            heading.border_sides([1.0, 1.0, 0.0, 1.0], theme.colors.card_stroke_default)
        } else {
            heading.border(1.0, theme.colors.card_stroke_default)
        };
        heading = apply_focus_visual(heading, theme, radius);
        if disabled {
            heading = heading.disabled(true);
        }

        let header_content = self.header_content.unwrap_or_else(|| {
            winui_text(self.header.clone(), WinUiType::medeo().body, ink).truncate()
        });
        heading.push_child(el().grow(1.0).min_w(0.0).center_y().child(header_content));
        heading.push_child(
            el().key(chevron_key)
                .size(
                    metrics.expander_chevron_button_size,
                    metrics.expander_chevron_button_size,
                )
                .ml(metrics.expander_chevron_margin.left)
                .center()
                .radius(radii.control)
                .fill(theme.colors.subtle_fill_transparent)
                .a11y_hidden()
                .child(
                    Self::chevron_icon(self.direction, expanded)
                        .el(metrics.expander_chevron_glyph_size, secondary),
                ),
        );
        if let Some(toggle) = self.on_toggle {
            heading = heading.on_press(move |s: &mut S| toggle(s, !expanded));
        }

        let mut root = col()
            .key(root_key)
            .w_full()
            .clip_corners([radius, radius, radius, radius]);
        let body_content = self.content.unwrap_or_else(el);
        if expanded {
            let body = col()
                .key(content_key)
                .w_full()
                .padding(metrics.expander_content_padding)
                .corners(body_corners)
                .clip_corners(body_corners)
                .fill(theme.colors.card_bg_secondary)
                .border_sides([0.0, 1.0, 1.0, 1.0], theme.colors.card_stroke_default)
                .motion(WinUiMotion::expander())
                .transition(Transition::opacity().combined(Transition::scale(0.98)))
                .child(body_content);
            let separator = divider_h(theme);
            if up {
                root.push_child(body);
                root.push_child(separator);
                root.push_child(heading);
            } else {
                root.push_child(heading);
                root.push_child(separator);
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
