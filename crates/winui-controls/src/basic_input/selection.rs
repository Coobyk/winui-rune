use std::cell::Cell;
use std::rc::Rc;

use rune::{Color, Cursor, Drag, El, Phase, Shape, Tx, canvas_with, col, el, row};
use winui_icons::FluentIcon;
use winui_tokens::{WinUiMetrics, WinUiMotion, WinUiRadii, WinUiTheme};

use crate::ControlState;
use crate::primitives::apply_focus_visual;

use super::shared::{body_text, effective_state, is_disabled, key_suffix, normal_text_color};

/// The three-state value of a WinUI `CheckBox`.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum CheckState {
    #[default]
    Unchecked,
    Checked,
    Indeterminate,
}

impl CheckState {
    pub const fn is_checked(self) -> bool {
        matches!(self, Self::Checked)
    }

    /// WinUI's click cycle: unchecked and indeterminate become checked; checked becomes unchecked.
    pub const fn toggled(self) -> Self {
        match self {
            Self::Unchecked | Self::Indeterminate => Self::Checked,
            Self::Checked => Self::Unchecked,
        }
    }
}

fn unchecked_box_colors(theme: &WinUiTheme, state: ControlState) -> (Color, Color, Color, Color) {
    let c = &theme.colors;
    match state {
        ControlState::Rest => (
            c.control_alt_fill_secondary,
            c.control_strong_stroke_default,
            c.control_alt_fill_secondary,
            c.control_strong_stroke_default,
        ),
        ControlState::Hover => (
            c.control_alt_fill_tertiary,
            c.control_strong_stroke_default,
            c.control_alt_fill_tertiary,
            c.control_strong_stroke_default,
        ),
        ControlState::Pressed => (
            c.control_alt_fill_quarternary,
            c.control_strong_stroke_default,
            c.control_alt_fill_quarternary,
            c.control_strong_stroke_default,
        ),
        ControlState::Disabled => (
            c.control_alt_fill_disabled,
            c.control_strong_stroke_disabled,
            c.control_alt_fill_disabled,
            c.control_strong_stroke_disabled,
        ),
    }
}

fn checked_fill(theme: &WinUiTheme, state: ControlState) -> Color {
    match state {
        ControlState::Rest => theme.colors.accent_fill_default,
        ControlState::Hover => theme.colors.accent_fill_secondary,
        ControlState::Pressed => theme.colors.accent_fill_tertiary,
        ControlState::Disabled => theme.colors.accent_fill_disabled,
    }
}

fn on_accent_glyph(theme: &WinUiTheme, state: ControlState) -> Color {
    match state {
        ControlState::Rest | ControlState::Hover => theme.colors.text_on_accent_primary,
        ControlState::Pressed => theme.colors.text_on_accent_secondary,
        ControlState::Disabled => theme.colors.text_on_accent_disabled,
    }
}

/// WinUI `CheckBox`: a 20 x 20 rounded box in a 32 px hit row with an optional body label.
pub struct CheckBox<S> {
    key: String,
    label: Option<String>,
    state_value: CheckState,
    visual_state: ControlState,
    disabled: bool,
    on_change: Option<Rc<dyn Fn(&mut S, CheckState) + 'static>>,
}

impl<S: 'static> CheckBox<S> {
    pub fn new(key: impl Into<String>, label: impl Into<String>) -> Self {
        let label = label.into();
        Self {
            key: key.into(),
            label: (!label.is_empty()).then_some(label),
            state_value: CheckState::Unchecked,
            visual_state: ControlState::Rest,
            disabled: false,
            on_change: None,
        }
    }

    pub fn unlabeled(key: impl Into<String>) -> Self {
        Self::new(key, "")
    }

    pub fn label(mut self, label: impl Into<String>) -> Self {
        let label = label.into();
        self.label = (!label.is_empty()).then_some(label);
        self
    }

    pub fn check_state(mut self, state: CheckState) -> Self {
        self.state_value = state;
        self
    }

    pub fn checked(mut self, checked: bool) -> Self {
        self.state_value = if checked {
            CheckState::Checked
        } else {
            CheckState::Unchecked
        };
        self
    }

    pub fn indeterminate(mut self) -> Self {
        self.state_value = CheckState::Indeterminate;
        self
    }

    pub fn state(mut self, state: ControlState) -> Self {
        self.visual_state = state;
        self
    }

    pub fn disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }

    pub fn on_change(mut self, f: impl Fn(&mut S, CheckState) + 'static) -> Self {
        self.on_change = Some(Rc::new(f));
        self
    }

    pub fn build(self, theme: &WinUiTheme) -> El {
        let metrics = WinUiMetrics::default();
        let radii = WinUiRadii::default();
        let state = effective_state(self.visual_state, self.disabled);
        let disabled = is_disabled(state);
        let checked = self.state_value != CheckState::Unchecked;
        let (fill, stroke) = if checked {
            let stroke = if theme.mode.is_high_contrast() {
                if disabled {
                    theme.colors.control_strong_stroke_disabled
                } else {
                    theme.colors.control_strong_stroke_default
                }
            } else {
                Color::TRANSPARENT
            };
            (checked_fill(theme, state), stroke)
        } else {
            let (fill, stroke, _, _) = unchecked_box_colors(theme, state);
            (fill, stroke)
        };

        let mut box_el = el()
            .key(key_suffix(&self.key, "box"))
            .size(metrics.checkbox_size, metrics.checkbox_size)
            .radius(radii.control)
            .fill(fill)
            .border(metrics.checkbox_border_thickness, stroke)
            .center()
            .a11y_hidden();
        if state == ControlState::Rest {
            let hover_fill = if checked {
                checked_fill(theme, ControlState::Hover)
            } else {
                unchecked_box_colors(theme, ControlState::Hover).0
            };
            let press_fill = if checked {
                checked_fill(theme, ControlState::Pressed)
            } else {
                unchecked_box_colors(theme, ControlState::Pressed).0
            };
            let hover_stroke = if checked {
                stroke
            } else {
                unchecked_box_colors(theme, ControlState::Hover).1
            };
            let press_stroke = if checked {
                stroke
            } else {
                unchecked_box_colors(theme, ControlState::Pressed).1
            };
            box_el = box_el
                .hover_fill(hover_fill)
                .press_fill(press_fill)
                .hover_border(hover_stroke)
                .press_border(press_stroke);
        }
        if checked {
            let icon = if self.state_value == CheckState::Indeterminate {
                FluentIcon::IndeterminateDash
            } else {
                FluentIcon::Checkmark
            };
            box_el =
                box_el.child(icon.el(metrics.checkbox_glyph_size, on_accent_glyph(theme, state)));
        }

        let mut root = row()
            .key(self.key)
            .role("checkbox")
            .min_w(metrics.checkbox_min_width)
            .min_h(metrics.checkbox_height)
            .center_y()
            .gap(8.0)
            .hit()
            .focusable(!disabled)
            .press_on_return()
            .cursor(Cursor::Pointer)
            .child(box_el);
        if self.state_value == CheckState::Indeterminate {
            root = root.checked_mixed();
        } else {
            root = root.checked(self.state_value == CheckState::Checked);
        }
        let accessible_label = self.label.clone().unwrap_or_else(|| "CheckBox".to_string());
        root = root.label(accessible_label);
        if let Some(label) = self.label {
            root = root.child(body_text(label, normal_text_color(theme, state)).a11y_hidden());
        }
        root = apply_focus_visual(root, theme, radii.control);
        if !disabled {
            if let Some(change) = self.on_change {
                let next = self.state_value.toggled();
                root = root.on_press(move |s: &mut S| change(s, next));
            }
        }
        root.disabled(disabled)
    }
}

/// WinUI `RadioButton`: a 20 px circular control with WinUI's exact inner-dot sizing.
pub struct RadioButton<S> {
    key: String,
    label: Option<String>,
    checked: bool,
    visual_state: ControlState,
    disabled: bool,
    on_change: Option<Rc<dyn Fn(&mut S, bool) + 'static>>,
}

impl<S: 'static> RadioButton<S> {
    pub fn new(key: impl Into<String>, label: impl Into<String>) -> Self {
        let label = label.into();
        Self {
            key: key.into(),
            label: (!label.is_empty()).then_some(label),
            checked: false,
            visual_state: ControlState::Rest,
            disabled: false,
            on_change: None,
        }
    }

    pub fn unlabeled(key: impl Into<String>) -> Self {
        Self::new(key, "")
    }

    pub fn label(mut self, label: impl Into<String>) -> Self {
        let label = label.into();
        self.label = (!label.is_empty()).then_some(label);
        self
    }

    pub fn checked(mut self, checked: bool) -> Self {
        self.checked = checked;
        self
    }

    pub fn state(mut self, state: ControlState) -> Self {
        self.visual_state = state;
        self
    }

    pub fn disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }

    pub fn on_change(mut self, f: impl Fn(&mut S, bool) + 'static) -> Self {
        self.on_change = Some(Rc::new(f));
        self
    }

    pub fn build(self, theme: &WinUiTheme) -> El {
        let metrics = WinUiMetrics::default();
        let state = effective_state(self.visual_state, self.disabled);
        let disabled = is_disabled(state);
        let (fill, stroke) = if self.checked {
            let stroke = if theme.mode.is_high_contrast() {
                if disabled {
                    theme.colors.control_strong_stroke_disabled
                } else {
                    theme.colors.control_strong_stroke_default
                }
            } else {
                Color::TRANSPARENT
            };
            (checked_fill(theme, state), stroke)
        } else {
            let (fill, stroke, _, _) = unchecked_box_colors(theme, state);
            (fill, stroke)
        };

        let mut circle = el()
            .key(key_suffix(&self.key, "circle"))
            .size(metrics.radio_size, metrics.radio_size)
            .radius(metrics.radio_size * 0.5)
            .fill(fill)
            .border(metrics.radio_border_thickness, stroke)
            .a11y_hidden();
        if state == ControlState::Rest {
            let hover_fill = if self.checked {
                checked_fill(theme, ControlState::Hover)
            } else {
                unchecked_box_colors(theme, ControlState::Hover).0
            };
            let press_fill = if self.checked {
                checked_fill(theme, ControlState::Pressed)
            } else {
                unchecked_box_colors(theme, ControlState::Pressed).0
            };
            let hover_stroke = if self.checked {
                stroke
            } else {
                unchecked_box_colors(theme, ControlState::Hover).1
            };
            let press_stroke = if self.checked {
                stroke
            } else {
                unchecked_box_colors(theme, ControlState::Pressed).1
            };
            circle = circle
                .hover_fill(hover_fill)
                .press_fill(press_fill)
                .hover_border(hover_stroke)
                .press_border(press_stroke);
        }
        let hovered_dot = Rc::new(Cell::new(false));
        let pressed_dot = Rc::new(Cell::new(false));
        if self.checked {
            let hover_shape = Rc::clone(&hovered_dot);
            let press_shape = Rc::clone(&pressed_dot);
            let dot_fill = on_accent_glyph(theme, state);
            let dot_visual = canvas_with(move |_size, _scale| {
                let live_state = match state {
                    ControlState::Rest if press_shape.get() => ControlState::Pressed,
                    ControlState::Rest if hover_shape.get() => ControlState::Hover,
                    fixed => fixed,
                };
                let size = match live_state {
                    ControlState::Hover => metrics.radio_glyph_pointer_over_size,
                    ControlState::Pressed => metrics.radio_glyph_pressed_size,
                    _ => metrics.radio_glyph_size,
                };
                Shape::new().rounded_rect(
                    [(14.0 - size) * 0.5, (14.0 - size) * 0.5, size, size],
                    size * 0.5,
                    dot_fill,
                )
            })
            .key(key_suffix(&self.key, "dot-visual"))
            .size(14.0, 14.0)
            .absolute(-1.0, -1.0)
            .motion(WinUiMotion::fast_invoke())
            .a11y_hidden();
            let dot_size = metrics.radio_glyph_size;
            let inset = (metrics.radio_size - dot_size) * 0.5;
            circle = circle.child(
                el().key(key_suffix(&self.key, "dot"))
                    .size(dot_size, dot_size)
                    .absolute(inset, inset)
                    .motion(WinUiMotion::fast_invoke())
                    .child(dot_visual),
            );
        }

        let mut root = row()
            .key(self.key)
            .role("radio")
            .checked(self.checked)
            .min_w(metrics.radio_min_width)
            .min_h(metrics.radio_layout_height)
            .center_y()
            .gap(8.0)
            .hit()
            .focusable(!disabled)
            .press_on_return()
            .cursor(Cursor::Pointer)
            .hover_group()
            .child(circle);
        let accessible_label = self
            .label
            .clone()
            .unwrap_or_else(|| "RadioButton".to_string());
        root = root.label(accessible_label);
        if let Some(label) = self.label {
            root = root.child(body_text(label, normal_text_color(theme, state)).a11y_hidden());
        }
        root = apply_focus_visual(root, theme, metrics.radio_size * 0.5);
        if !disabled {
            let hover_event = Rc::clone(&hovered_dot);
            root = root.on_hover_change(move |_s: &mut S, hovering, tx: &mut Tx| {
                hover_event.set(hovering);
                tx.live_only();
            });
            let press_event = Rc::clone(&pressed_dot);
            root = root.on_drag(move |_s: &mut S, d: &mut Drag, tx: &mut Tx| {
                press_event.set(d.phase != Phase::Up);
                tx.live_only();
            });
            if let Some(change) = self.on_change {
                root = root.on_press(move |s: &mut S| change(s, true));
            }
        }
        root.disabled(disabled)
    }
}

/// A keyboard-navigable WinUI radio group with an optional body header and column wrapping.
pub struct RadioButtons<S> {
    key: String,
    header: Option<String>,
    max_columns: usize,
    items: Vec<RadioButton<S>>,
    disabled: bool,
}

impl<S: 'static> RadioButtons<S> {
    pub fn new(key: impl Into<String>) -> Self {
        Self {
            key: key.into(),
            header: None,
            max_columns: 1,
            items: Vec::new(),
            disabled: false,
        }
    }

    pub fn header(mut self, header: impl Into<String>) -> Self {
        self.header = Some(header.into());
        self
    }

    pub fn max_columns(mut self, columns: usize) -> Self {
        self.max_columns = columns.max(1);
        self
    }

    pub fn item(mut self, item: RadioButton<S>) -> Self {
        self.items.push(item);
        self
    }

    pub fn items(mut self, items: impl IntoIterator<Item = RadioButton<S>>) -> Self {
        self.items.extend(items);
        self
    }

    pub fn disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }

    pub fn build(self, theme: &WinUiTheme) -> El {
        let mut root = col()
            .key(self.key)
            .role("radiogroup")
            .focus_group()
            .gap(8.0)
            .disabled(self.disabled);
        if let Some(header) = &self.header {
            root = root
                .label(header.clone())
                .child(body_text(header.clone(), theme.colors.text_primary).a11y_hidden());
        }

        let columns = self.max_columns.max(1);
        let mut rows = col().key("items").gap(8.0);
        let mut current = row().gap(8.0);
        let mut count = 0usize;
        for item in self.items {
            let item = if self.disabled {
                item.disabled(true)
            } else {
                item
            };
            current = current.child(item.build(theme));
            count += 1;
            if count == columns {
                rows = rows.child(current);
                current = row().gap(8.0);
                count = 0;
            }
        }
        if count != 0 {
            rows = rows.child(current);
        }
        root.child(rows)
    }
}
