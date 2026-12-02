//! Signature Windows 11 Settings cards and expanding settings rows.

use std::rc::Rc;

use rune::{Color, Cursor, El, Transition, col, el, row};
use winui_icons::FluentIcon;
use winui_tokens::{WinUiMotion, WinUiRadii, WinUiTheme, control_elevation_border};

use winui_controls_core::primitives::{
    apply_control_state, apply_focus_visual, apply_interactive_elevation_border, winui_text,
};
use winui_controls_core::{ControlState, IconSource};

type PressCallback<S> = Rc<dyn Fn(&mut S) + 'static>;
type ToggleCallback<S> = Rc<dyn Fn(&mut S, bool) + 'static>;

/// Icon shown at the end of a clickable [`SettingsCard`].
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum SettingsCardActionIcon {
    /// Use the default forward chevron for clickable cards.
    #[default]
    Default,
    None,
    ChevronRight,
    OpenInNewWindow,
}

impl SettingsCardActionIcon {
    fn resolve(self, clickable: bool) -> Option<FluentIcon> {
        match self {
            Self::Default if clickable => Some(FluentIcon::ChevronRight),
            Self::Default | Self::None => None,
            Self::ChevronRight => Some(FluentIcon::ChevronRight),
            Self::OpenInNewWindow => Some(FluentIcon::OpenInNewWindow),
        }
    }
}

fn action_icon(icon: FluentIcon, color: Color) -> El {
    // Both glyphs are visual affordances rather than independently focusable buttons.
    icon.el(12.0, color).a11y_hidden()
}

fn settings_expander_item(key: String, item: El, theme: &WinUiTheme) -> El {
    el().key(key)
        .w_full()
        .min_h(52.0)
        .pl(58.0)
        .pr(44.0)
        .py(12.0)
        .radius(0.0)
        .border_sides([1.0, 0.0, 0.0, 0.0], theme.colors.card_stroke_default)
        .child(item)
}

fn settings_text_column(
    header: &str,
    description: Option<&str>,
    ink: Color,
    secondary: Color,
    theme: &WinUiTheme,
) -> El {
    let mut text_col = col()
        .grow(1.0)
        .min_w(0.0)
        .self_center()
        .child(winui_text(header, theme.typeface().body, ink).wrap());
    if let Some(description) = description {
        text_col.push_child(winui_text(description, theme.typeface().caption, secondary).wrap());
    }
    text_col
}

#[allow(clippy::too_many_arguments)]
fn settings_header_surface<S: 'static>(
    key: String,
    header: String,
    description: Option<String>,
    leading_icon: Option<IconSource>,
    trailing: Option<El>,
    compact: bool,
    clickable: bool,
    state: ControlState,
    corners: [f32; 4],
    expanded_border: bool,
    action_icon_kind: SettingsCardActionIcon,
    on_press: Option<PressCallback<S>>,
    theme: &WinUiTheme,
) -> El {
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
    let radii = WinUiRadii::default();
    let mut surface = row()
        .key(key)
        .w_full()
        .min_w(148.0)
        .min_h(if compact { 52.0 } else { 68.0 })
        .center_y()
        .padding(16.0)
        .corners(corners)
        .clip_corners(corners)
        .role(if clickable { "button" } else { "group" })
        .label(header.clone());
    let (hover_fill, pressed_fill) = if clickable {
        (
            theme.colors.subtle_fill_secondary,
            theme.colors.subtle_fill_tertiary,
        )
    } else {
        (
            theme.colors.control_fill_secondary,
            theme.colors.control_fill_tertiary,
        )
    };
    surface = apply_control_state(
        surface,
        state,
        theme.colors.card_bg_default,
        hover_fill,
        pressed_fill,
        theme.colors.control_fill_disabled,
    );
    surface = if clickable && !expanded_border {
        apply_interactive_elevation_border(
            surface,
            control_elevation_border(theme.mode, &theme.colors),
            1.0,
            theme.colors.control_stroke_default,
        )
    } else if expanded_border {
        surface.border_sides([1.0, 1.0, 0.0, 1.0], theme.colors.card_stroke_default)
    } else {
        surface.border(1.0, theme.colors.card_stroke_default)
    };
    if clickable {
        surface = surface
            .hit()
            .focusable(!disabled)
            .press_on_return()
            .cursor(Cursor::Pointer);
        surface = apply_focus_visual(surface, theme, radii.control);
        if !disabled && let Some(on_press) = on_press {
            surface = surface.on_press(move |s: &mut S| on_press(s));
        }
    }
    if disabled {
        surface = surface.disabled(true);
    }

    if let Some(icon) = leading_icon {
        surface.push_child(
            el().size(20.0, 20.0)
                .mr(20.0)
                .center()
                .a11y_hidden()
                .child(icon.el(20.0, secondary)),
        );
    }
    surface.push_child(settings_text_column(
        &header,
        description.as_deref(),
        ink,
        secondary,
        theme,
    ));
    if trailing.is_some() || action_icon_kind.resolve(clickable).is_some() {
        let mut end = row().ml(16.0).center_y().gap(12.0);
        if let Some(trailing) = trailing {
            end.push_child(trailing);
        }
        if let Some(icon) = action_icon_kind.resolve(clickable) {
            end.push_child(action_icon(icon, secondary));
        }
        surface.push_child(end);
    }
    surface
}

/// The Windows 11 Settings app's standard card row.
///
/// The standard row is 68 px minimum high with 16 px horizontal and 14 px vertical padding;
/// `compact()` uses the 52 px compact height. A leading icon is 20 px. Descriptions use the
/// caption ramp and secondary text color.
pub struct SettingsCard<S: 'static> {
    key: String,
    header: String,
    description: Option<String>,
    leading_icon: Option<IconSource>,
    trailing: Option<El>,
    compact: bool,
    clickable: bool,
    action_icon: SettingsCardActionIcon,
    state: ControlState,
    disabled: bool,
    on_press: Option<PressCallback<S>>,
}

impl<S: 'static> SettingsCard<S> {
    pub fn new(key: impl Into<String>, header: impl Into<String>) -> Self {
        Self {
            key: key.into(),
            header: header.into(),
            description: None,
            leading_icon: None,
            trailing: None,
            compact: false,
            clickable: false,
            action_icon: SettingsCardActionIcon::Default,
            state: ControlState::Rest,
            disabled: false,
            on_press: None,
        }
    }

    pub fn description(mut self, description: impl Into<String>) -> Self {
        self.description = Some(description.into());
        self
    }

    pub fn leading_icon(mut self, icon: IconSource) -> Self {
        self.leading_icon = Some(icon);
        self
    }

    /// A trailing control such as a ToggleSwitch, ComboBox, or Button. It stays independently
    /// hit-testable and is not swallowed by a clickable card.
    pub fn trailing(mut self, trailing: El) -> Self {
        self.trailing = Some(trailing);
        self
    }

    pub fn compact(mut self) -> Self {
        self.compact = true;
        self
    }

    pub fn clickable(mut self, clickable: bool) -> Self {
        self.clickable = clickable;
        self
    }

    pub fn action_icon(mut self, action_icon: SettingsCardActionIcon) -> Self {
        self.action_icon = action_icon;
        self
    }

    pub fn state(mut self, state: ControlState) -> Self {
        self.state = state;
        self
    }

    pub fn disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }

    pub fn on_press(mut self, f: impl Fn(&mut S) + 'static) -> Self {
        self.on_press = Some(Rc::new(f));
        self.clickable = true;
        self
    }

    pub fn build(self, theme: &WinUiTheme) -> El {
        let state = if self.disabled {
            ControlState::Disabled
        } else {
            self.state
        };
        let radius = WinUiRadii::default().control;
        settings_header_surface(
            self.key,
            self.header,
            self.description,
            self.leading_icon,
            self.trailing,
            self.compact,
            self.clickable,
            state,
            [radius, radius, radius, radius],
            false,
            self.action_icon,
            self.on_press,
            theme,
        )
    }

    pub fn el(self, theme: &WinUiTheme) -> El {
        self.build(theme)
    }
}

/// A Settings-card header that expands downward into a group of stacked sub-settings.
pub struct SettingsExpander<S: 'static> {
    key: String,
    header: String,
    description: Option<String>,
    leading_icon: Option<IconSource>,
    trailing: Option<El>,
    items: Vec<El>,
    compact: bool,
    expanded: bool,
    state: ControlState,
    disabled: bool,
    on_toggle: Option<ToggleCallback<S>>,
}

impl<S: 'static> SettingsExpander<S> {
    pub fn new(key: impl Into<String>, header: impl Into<String>) -> Self {
        Self {
            key: key.into(),
            header: header.into(),
            description: None,
            leading_icon: None,
            trailing: None,
            items: Vec::new(),
            compact: false,
            expanded: false,
            state: ControlState::Rest,
            disabled: false,
            on_toggle: None,
        }
    }

    pub fn description(mut self, description: impl Into<String>) -> Self {
        self.description = Some(description.into());
        self
    }

    pub fn leading_icon(mut self, icon: IconSource) -> Self {
        self.leading_icon = Some(icon);
        self
    }

    pub fn trailing(mut self, trailing: El) -> Self {
        self.trailing = Some(trailing);
        self
    }

    pub fn items(mut self, items: Vec<El>) -> Self {
        self.items = items;
        self
    }

    pub fn item(mut self, item: El) -> Self {
        self.items.push(item);
        self
    }

    pub fn compact(mut self) -> Self {
        self.compact = true;
        self
    }

    pub fn expanded(mut self, expanded: bool) -> Self {
        self.expanded = expanded;
        self
    }

    pub fn state(mut self, state: ControlState) -> Self {
        self.state = state;
        self
    }

    pub fn disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }

    pub fn on_toggle(mut self, f: impl Fn(&mut S, bool) + 'static) -> Self {
        self.on_toggle = Some(Rc::new(f));
        self
    }

    pub fn build(self, theme: &WinUiTheme) -> El {
        let state = if self.disabled {
            ControlState::Disabled
        } else {
            self.state
        };
        let radius = WinUiRadii::default().control;
        let expanded = self.expanded;
        let root_key = self.key;
        let content_key = format!("{root_key}-content");
        let corners = if expanded {
            [radius, radius, 0.0, 0.0]
        } else {
            [radius, radius, radius, radius]
        };
        let secondary = if state == ControlState::Disabled {
            theme.colors.text_disabled
        } else {
            theme.colors.text_secondary
        };

        let expanded_next = !expanded;
        let press: Option<PressCallback<S>> = self
            .on_toggle
            .map(|toggle| Rc::new(move |s: &mut S| toggle(s, expanded_next)) as PressCallback<S>);
        let mut header = settings_header_surface(
            format!("{root_key}-header"),
            self.header,
            self.description,
            self.leading_icon,
            self.trailing,
            self.compact,
            true,
            state,
            corners,
            expanded,
            SettingsCardActionIcon::None,
            press,
            theme,
        );
        header = header.expanded(expanded).controls(content_key.clone());
        header.push_child(
            el().size(32.0, 32.0).ml(8.0).center().a11y_hidden().child(
                if expanded {
                    FluentIcon::ChevronUp
                } else {
                    FluentIcon::ChevronDown
                }
                .el(12.0, secondary),
            ),
        );

        let mut root = col()
            .key(root_key)
            .w_full()
            .items_stretch()
            .clip_corners([radius, radius, radius, radius]);
        root.push_child(header);
        if expanded {
            let mut body = col()
                .key(content_key.clone())
                .w_full()
                .items_stretch()
                .corners([0.0, 0.0, radius, radius])
                .clip_corners([0.0, 0.0, radius, radius])
                .fill(theme.colors.card_bg_secondary)
                .border_sides([0.0, 1.0, 1.0, 1.0], theme.colors.card_stroke_default)
                .motion(WinUiMotion::expander())
                .transition(Transition::opacity().combined(Transition::scale(0.98)));
            for (index, item) in self.items.into_iter().enumerate() {
                body.push_child(settings_expander_item(
                    format!("{content_key}-item-{index}"),
                    item,
                    theme,
                ));
            }
            root.push_child(body);
        }
        root
    }

    pub fn el(self, theme: &WinUiTheme) -> El {
        self.build(theme)
    }
}
