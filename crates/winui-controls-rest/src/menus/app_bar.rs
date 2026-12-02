//! WinUI 3 app-bar buttons and separators.

use std::rc::Rc;

use rune::{Color, Cursor, El, col, row};
use winui_tokens::{WinUiRadii, WinUiTheme};

use winui_controls_core::primitives::apply_control_state_instant;
use winui_controls_core::{ControlState, IconSource, apply_control_state, apply_focus_visual};

type Press<S> = Rc<dyn Fn(&mut S) + 'static>;
type TogglePress<S> = Rc<dyn Fn(&mut S, bool) + 'static>;

/// Label placement used by WinUI 3 app-bar buttons.
///
/// This matches `CommandBar.DefaultLabelPosition`: labels are normally shown to the right in a
/// compact command bar, below the icon in a large app bar, or hidden for an icon-only compact
/// presentation.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum LabelPosition {
    /// 16 px icon followed by 14 px body text in a 36 px-high horizontal button.
    #[default]
    Right,
    /// 16 px icon over a 12 px caption label in a minimum 64 x 48 px vertical button.
    Bottom,
    /// Icon-only 40 x 36 px compact button. The text label remains the accessible name.
    Collapsed,
}

fn effective_state(state: ControlState, disabled: bool) -> ControlState {
    if disabled {
        ControlState::Disabled
    } else {
        state
    }
}

fn is_disabled(state: ControlState) -> bool {
    state == ControlState::Disabled
}

fn normal_text_color(theme: &WinUiTheme, state: ControlState) -> Color {
    if is_disabled(state) {
        theme.colors.text_disabled
    } else {
        theme.colors.text_primary
    }
}

fn on_accent_text_color(theme: &WinUiTheme, state: ControlState) -> Color {
    match state {
        ControlState::Rest | ControlState::Hover => theme.colors.text_on_accent_primary,
        ControlState::Pressed => theme.colors.text_on_accent_secondary,
        ControlState::Disabled => theme.colors.text_on_accent_disabled,
    }
}

fn subtle_high_contrast_border(
    element: El,
    theme: &WinUiTheme,
    state: ControlState,
    radius: f32,
) -> El {
    if theme.mode.is_high_contrast() {
        let stroke = if is_disabled(state) {
            theme.colors.control_strong_stroke_disabled
        } else {
            theme.colors.control_stroke_default
        };
        element.border(1.0, stroke).clip_rounded(radius)
    } else {
        element
    }
}

fn base_button(key: String, label: String, position: LabelPosition, state: ControlState) -> El {
    let radii = WinUiRadii::default();
    let disabled = is_disabled(state);
    let element = match position {
        LabelPosition::Right => row().w_fit().min_h(36.0).px(10.0).center_y().gap(8.0),
        LabelPosition::Bottom => col()
            .w_fit()
            .min_w(64.0)
            .min_h(48.0)
            .px(6.0)
            .py(3.0)
            .center()
            .gap(2.0),
        LabelPosition::Collapsed => row().size(40.0, 36.0).center(),
    };

    element
        .key(key)
        .role("button")
        .label(label)
        .focusable(!disabled)
        .press_on_return()
        .hit()
        .cursor(Cursor::Pointer)
        .radius(radii.control)
}

fn push_content(
    button: &mut El,
    label: &str,
    icon: Option<IconSource>,
    shortcut: Option<&str>,
    position: LabelPosition,
    foreground: Color,
    shortcut_color: Color,
    theme: &WinUiTheme,
) {
    let typeface = theme.typeface();
    match position {
        LabelPosition::Right => {
            if let Some(icon) = icon {
                button.push_child(icon.el(16.0, foreground).a11y_hidden());
            }
            button.push_child(
                winui_controls_core::winui_text(label, typeface.body, foreground).a11y_hidden(),
            );
            if let Some(shortcut) = shortcut {
                button.push_child(
                    winui_controls_core::winui_text(shortcut, typeface.caption, shortcut_color)
                        .a11y_hidden(),
                );
            }
        }
        LabelPosition::Bottom => {
            if let Some(icon) = icon {
                button.push_child(icon.el(16.0, foreground).a11y_hidden());
            }
            button.push_child(
                winui_controls_core::winui_text(label, typeface.caption, foreground).a11y_hidden(),
            );
            if let Some(shortcut) = shortcut {
                button.push_child(
                    winui_controls_core::winui_text(shortcut, typeface.caption, shortcut_color)
                        .a11y_hidden(),
                );
            }
        }
        LabelPosition::Collapsed => {
            if let Some(icon) = icon {
                button.push_child(icon.el(16.0, foreground).a11y_hidden());
            }
        }
    }
}

fn finish_button<S: 'static>(
    mut button: El,
    theme: &WinUiTheme,
    state: ControlState,
    width: Option<f32>,
    min_width: Option<f32>,
    shortcut: Option<&str>,
    on_press: Option<Press<S>>,
) -> El {
    let radii = WinUiRadii::default();
    if let Some(width) = width {
        button = button.w(width);
    }
    if let Some(min_width) = min_width {
        button = button.min_w(min_width);
    }
    if let Some(shortcut) = shortcut {
        button = button.shortcut_hint(shortcut);
    }
    button = subtle_high_contrast_border(button, theme, state, radii.control);
    button = apply_focus_visual(button, theme, radii.control);
    if !is_disabled(state) {
        if let Some(on_press) = on_press {
            button = button.on_press(move |s: &mut S| on_press(s));
        }
    }
    button
}

/// WinUI 3 `AppBarButton`.
///
/// The rest visual is transparent, hover uses `SubtleFillColorSecondary`, and press uses
/// `SubtleFillColorTertiary`, matching the compact `+ Add / Edit / Share` command-bar treatment
/// in the North Star capture. High contrast adds the required visible control stroke.
pub struct AppBarButton<S: 'static> {
    key: String,
    icon: Option<IconSource>,
    label: String,
    label_position: LabelPosition,
    shortcut: Option<String>,
    width: Option<f32>,
    min_width: Option<f32>,
    state: ControlState,
    disabled: bool,
    on_press: Option<Press<S>>,
}

impl<S: 'static> AppBarButton<S> {
    /// Creates a button with a leading icon and text label.
    pub fn new(key: impl Into<String>, icon: IconSource, label: impl Into<String>) -> Self {
        Self {
            key: key.into(),
            icon: Some(icon),
            label: label.into(),
            label_position: LabelPosition::Right,
            shortcut: None,
            width: None,
            min_width: None,
            state: ControlState::Rest,
            disabled: false,
            on_press: None,
        }
    }

    /// Creates a text-only app-bar button. This is uncommon in WinUI but useful for overflow
    /// or custom command presentations.
    pub fn without_icon(key: impl Into<String>, label: impl Into<String>) -> Self {
        Self {
            key: key.into(),
            icon: None,
            label: label.into(),
            label_position: LabelPosition::Right,
            shortcut: None,
            width: None,
            min_width: None,
            state: ControlState::Rest,
            disabled: false,
            on_press: None,
        }
    }

    pub fn label_position(mut self, position: LabelPosition) -> Self {
        self.label_position = position;
        self
    }

    /// Adds a visual keyboard-accelerator hint and exposes it to assistive technology.
    pub fn shortcut(mut self, shortcut: impl Into<String>) -> Self {
        self.shortcut = Some(shortcut.into());
        self
    }

    pub fn width(mut self, width: f32) -> Self {
        self.width = Some(width);
        self
    }

    pub fn min_width(mut self, width: f32) -> Self {
        self.min_width = Some(width);
        self
    }

    /// Forces a visual state for gallery snapshots. Live controls should normally keep `Rest`.
    pub fn state(mut self, state: ControlState) -> Self {
        self.state = state;
        self
    }

    pub fn disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }

    pub fn on_press(mut self, on_press: impl Fn(&mut S) + 'static) -> Self {
        self.on_press = Some(Rc::new(on_press));
        self
    }

    pub fn build(self, theme: &WinUiTheme) -> El {
        let state = effective_state(self.state, self.disabled);
        let foreground = normal_text_color(theme, state);
        let mut button = base_button(self.key, self.label.clone(), self.label_position, state);
        button = apply_control_state(
            button,
            state,
            theme.colors.subtle_fill_transparent,
            theme.colors.subtle_fill_secondary,
            theme.colors.subtle_fill_tertiary,
            theme.colors.subtle_fill_transparent,
        );
        push_content(
            &mut button,
            &self.label,
            self.icon,
            self.shortcut.as_deref(),
            self.label_position,
            foreground,
            theme.colors.text_secondary,
            theme,
        );
        finish_button(
            button,
            theme,
            state,
            self.width,
            self.min_width,
            self.shortcut.as_deref(),
            self.on_press,
        )
    }

    pub fn el(self, theme: &WinUiTheme) -> El {
        self.build(theme)
    }
}

/// WinUI 3 `AppBarToggleButton`.
///
/// Unchecked it uses the same subtle transparent visual as [`AppBarButton`]. Checked it uses
/// WinUI's accent fill ramp and on-accent foreground, matching ToggleButton's checked visual,
/// while preserving compact app-bar geometry and the `checked` accessibility state.
pub struct AppBarToggleButton<S: 'static> {
    key: String,
    icon: Option<IconSource>,
    label: String,
    label_position: LabelPosition,
    shortcut: Option<String>,
    checked: bool,
    width: Option<f32>,
    min_width: Option<f32>,
    state: ControlState,
    disabled: bool,
    on_press: Option<Press<S>>,
    on_toggle: Option<TogglePress<S>>,
}

impl<S: 'static> AppBarToggleButton<S> {
    pub fn new(key: impl Into<String>, icon: IconSource, label: impl Into<String>) -> Self {
        Self {
            key: key.into(),
            icon: Some(icon),
            label: label.into(),
            label_position: LabelPosition::Right,
            shortcut: None,
            checked: false,
            width: None,
            min_width: None,
            state: ControlState::Rest,
            disabled: false,
            on_press: None,
            on_toggle: None,
        }
    }

    pub fn without_icon(key: impl Into<String>, label: impl Into<String>) -> Self {
        Self {
            key: key.into(),
            icon: None,
            label: label.into(),
            label_position: LabelPosition::Right,
            shortcut: None,
            checked: false,
            width: None,
            min_width: None,
            state: ControlState::Rest,
            disabled: false,
            on_press: None,
            on_toggle: None,
        }
    }

    pub fn label_position(mut self, position: LabelPosition) -> Self {
        self.label_position = position;
        self
    }

    pub fn shortcut(mut self, shortcut: impl Into<String>) -> Self {
        self.shortcut = Some(shortcut.into());
        self
    }

    pub fn checked(mut self, checked: bool) -> Self {
        self.checked = checked;
        self
    }

    pub fn width(mut self, width: f32) -> Self {
        self.width = Some(width);
        self
    }

    pub fn min_width(mut self, width: f32) -> Self {
        self.min_width = Some(width);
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

    /// Called after the primary toggle callback with no argument, for simple command handlers.
    pub fn on_press(mut self, on_press: impl Fn(&mut S) + 'static) -> Self {
        self.on_press = Some(Rc::new(on_press));
        self
    }

    /// Called with the requested next checked value (`!checked` at press time). Because WinUI
    /// state is controlled by the application, update the source state in this callback.
    pub fn on_toggle(mut self, on_toggle: impl Fn(&mut S, bool) + 'static) -> Self {
        self.on_toggle = Some(Rc::new(on_toggle));
        self
    }

    pub fn build(self, theme: &WinUiTheme) -> El {
        let state = effective_state(self.state, self.disabled);
        let foreground = if self.checked {
            on_accent_text_color(theme, state)
        } else {
            normal_text_color(theme, state)
        };
        let (rest, hover, pressed, disabled) = if self.checked {
            (
                theme.colors.accent_fill_default,
                theme.colors.accent_fill_secondary,
                theme.colors.accent_fill_tertiary,
                theme.colors.accent_fill_disabled,
            )
        } else {
            (
                theme.colors.subtle_fill_transparent,
                theme.colors.subtle_fill_secondary,
                theme.colors.subtle_fill_tertiary,
                theme.colors.subtle_fill_transparent,
            )
        };

        let mut button = base_button(self.key, self.label.clone(), self.label_position, state)
            .checked(self.checked);
        button = if self.checked {
            apply_control_state_instant(button, state, rest, hover, pressed, disabled)
        } else {
            apply_control_state(button, state, rest, hover, pressed, disabled)
        };
        push_content(
            &mut button,
            &self.label,
            self.icon,
            self.shortcut.as_deref(),
            self.label_position,
            foreground,
            if self.checked {
                theme.colors.text_on_accent_secondary
            } else {
                theme.colors.text_secondary
            },
            theme,
        );

        let checked = self.checked;
        let on_toggle = self.on_toggle;
        let on_press = self.on_press;
        let invoke: Option<Press<S>> = if on_toggle.is_some() || on_press.is_some() {
            Some(Rc::new(move |s: &mut S| {
                if let Some(callback) = &on_toggle {
                    callback(s, !checked);
                }
                if let Some(callback) = &on_press {
                    callback(s);
                }
            }))
        } else {
            None
        };

        finish_button(
            button,
            theme,
            state,
            self.width,
            self.min_width,
            self.shortcut.as_deref(),
            invoke,
        )
    }

    pub fn el(self, theme: &WinUiTheme) -> El {
        self.build(theme)
    }
}

/// Vertical WinUI 3 `AppBarSeparator`: a 1 x 20 px divider with 4 px horizontal margin.
pub struct AppBarSeparator {
    key: String,
}

impl AppBarSeparator {
    pub fn new() -> Self {
        Self {
            key: "winui-app-bar-separator".into(),
        }
    }

    pub fn key(mut self, key: impl Into<String>) -> Self {
        self.key = key.into();
        self
    }

    pub fn build(self, theme: &WinUiTheme) -> El {
        rune::el()
            .key(self.key)
            .role("separator")
            .w(1.0)
            .h(20.0)
            .mx(4.0)
            .fill(theme.colors.divider_stroke_default)
    }

    pub fn el(self, theme: &WinUiTheme) -> El {
        self.build(theme)
    }
}

impl Default for AppBarSeparator {
    fn default() -> Self {
        Self::new()
    }
}

/// Convenience constructor for an [`AppBarSeparator`] element.
pub fn app_bar_separator(theme: &WinUiTheme) -> El {
    AppBarSeparator::new().build(theme)
}
