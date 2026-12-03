use std::rc::Rc;

use rune::{Color, Cursor, El, col, el, row};
use winui_tokens::{WinUiMetrics, WinUiMotion, WinUiRadii, WinUiTheme};

use winui_controls_core::ControlState;
use winui_controls_core::primitives::{
    FOCUS_VISUAL_PRIMARY_THICKNESS, FOCUS_VISUAL_SECONDARY_THICKNESS, apply_focus_visual,
};

use winui_controls_core::shared::{
    body_text, effective_state, is_disabled, key_suffix, normal_text_color,
};

use crate::paint::{centered_stroke, check_glyph, circle_fill, indeterminate_glyph};
use crate::sel_fill::{SelFillMode, bind_sel_fill, selection_fill, wire_sel_fill};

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

pub(crate) fn unchecked_box_colors(
    theme: &WinUiTheme,
    state: ControlState,
) -> (Color, Color, Color, Color) {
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
            // WinUI's unchecked pressed CheckBox/RadioButton stroke drops to the
            // quiet disabled-strength strong stroke rather than keeping full emphasis.
            // (ToggleSwitch is intentionally different: its pressed off stroke remains
            // ControlStrongStrokeColorDefault in the native theme resources.)
            c.control_strong_stroke_disabled,
            c.control_alt_fill_quarternary,
            c.control_strong_stroke_disabled,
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

fn focus_overlay(key: String, margins: [f32; 4], width: f32, radius: f32, color: Color) -> El {
    el().key(key)
        .pin(
            Some(-margins[0]),
            Some(-margins[1]),
            Some(-margins[2]),
            Some(-margins[3]),
        )
        .radius(radius)
        .border(width, Color::TRANSPARENT)
        .focus_border(color)
        .a11y_hidden()
}

/// CheckBox's native `FocusVisualMargin="-7,-3,-7,-3"`. Rune's shared helper only
/// accepts a uniform margin, so compose the two keyboard-gated strokes locally with
/// per-side pinned overlays. Margins are positive outward magnitudes here.
fn apply_checkbox_focus_visual(host: El, theme: &WinUiTheme, radius: f32, key: &str) -> El {
    const OUTER: [f32; 4] = [7.0, 3.0, 7.0, 3.0];
    let inner = OUTER.map(|v| (v - FOCUS_VISUAL_PRIMARY_THICKNESS).max(0.0));
    let mut host = host;
    host.push_child(focus_overlay(
        key_suffix(key, "focus-primary"),
        OUTER,
        FOCUS_VISUAL_PRIMARY_THICKNESS,
        radius + OUTER[1],
        theme.colors.focus_stroke_outer,
    ));
    host.push_child(focus_overlay(
        key_suffix(key, "focus-secondary"),
        inner,
        FOCUS_VISUAL_SECONDARY_THICKNESS,
        radius + inner[1],
        theme.colors.focus_stroke_inner,
    ));
    host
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
            // generic.xaml gives checked/indeterminate boxes an accent-colored stroke that
            // matches the fill (invisible), except when disabled, where
            // ControlStrongStrokeColorDisabledBrush remains visible.
            let stroke = if disabled {
                theme.colors.control_strong_stroke_disabled
            } else if theme.mode.is_high_contrast() {
                theme.colors.control_strong_stroke_default
            } else {
                Color::TRANSPARENT
            };
            (checked_fill(theme, state), stroke)
        } else {
            let (fill, stroke, _, _) = unchecked_box_colors(theme, state);
            (fill, stroke)
        };

        let sel_fill = if state == ControlState::Rest {
            let (hover_fill, press_fill) = if checked {
                (
                    checked_fill(theme, ControlState::Hover),
                    checked_fill(theme, ControlState::Pressed),
                )
            } else {
                (
                    unchecked_box_colors(theme, ControlState::Hover).0,
                    unchecked_box_colors(theme, ControlState::Pressed).0,
                )
            };
            Some(selection_fill(
                &key_suffix(&self.key, "box"),
                fill,
                hover_fill,
                press_fill,
                if checked {
                    SelFillMode::Accent
                } else {
                    SelFillMode::Neutral
                },
            ))
        } else {
            None
        };

        let mut box_el = el()
            .key(key_suffix(&self.key, "box"))
            .size(metrics.checkbox_size, metrics.checkbox_size)
            .radius(radii.control)
            .center()
            .a11y_hidden();
        if let Some(interaction) = &sel_fill {
            box_el = bind_sel_fill(box_el.fill(fill), interaction);
        } else {
            box_el = box_el.fill(fill);
        }
        if stroke.a > 0.0 {
            let t = metrics.checkbox_border_thickness;
            box_el = box_el.child(
                centered_stroke(t, radii.control, stroke)
                    .size(metrics.checkbox_size + t, metrics.checkbox_size + t)
                    .absolute(-t * 0.5, -t * 0.5),
            );
        }
        if checked {
            let glyph = if self.state_value == CheckState::Indeterminate {
                indeterminate_glyph(on_accent_glyph(theme, state))
            } else {
                check_glyph(on_accent_glyph(theme, state))
            };
            box_el = box_el.child(glyph.size(metrics.checkbox_size, metrics.checkbox_size));
        }

        let mut root = row()
            .key(self.key.clone())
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
            root =
                root.child(body_text(theme, label, normal_text_color(theme, state)).a11y_hidden());
        }
        root = apply_checkbox_focus_visual(root, theme, radii.control, &self.key);
        if let Some(interaction) = sel_fill {
            root = wire_sel_fill::<S>(root, interaction);
        }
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

        let sel_fill = if state == ControlState::Rest {
            let (hover_fill, press_fill) = if self.checked {
                (
                    checked_fill(theme, ControlState::Hover),
                    checked_fill(theme, ControlState::Pressed),
                )
            } else {
                (
                    unchecked_box_colors(theme, ControlState::Hover).0,
                    unchecked_box_colors(theme, ControlState::Pressed).0,
                )
            };
            Some(selection_fill(
                &key_suffix(&self.key, "circle"),
                fill,
                hover_fill,
                press_fill,
                if self.checked {
                    SelFillMode::Accent
                } else {
                    SelFillMode::Neutral
                },
            ))
        } else {
            None
        };

        let mut circle = el()
            .key(key_suffix(&self.key, "circle"))
            .size(metrics.radio_size, metrics.radio_size)
            .radius(metrics.radio_size * 0.5)
            .a11y_hidden();
        if let Some(interaction) = &sel_fill {
            circle = bind_sel_fill(circle.fill(fill), interaction);
        } else {
            circle = circle.fill(fill);
        }
        if stroke.a > 0.0 {
            let t = metrics.radio_border_thickness;
            circle = circle.child(
                centered_stroke(t, metrics.radio_size * 0.5, stroke)
                    .size(metrics.radio_size + t, metrics.radio_size + t)
                    .absolute(-t * 0.5, -t * 0.5),
            );
        }
        if self.checked {
            let fast = WinUiMotion::fast_invoke();
            let dot_fill = on_accent_glyph(theme, state);
            // WinUI's RadioButtonCheckGlyphSize tokens are the actual ellipse extents:
            // 12 dip rest, 14 dip pointer-over and 10 dip pressed. The darker core of
            // the anti-aliased native raster is smaller than those vector extents.
            let dot_size = metrics.radio_glyph_size;
            let hover_dot_size = metrics.radio_glyph_pointer_over_size;
            let inset = (metrics.radio_size - dot_size) * 0.5;
            let rest_dot = circle_fill(dot_fill)
                .key(key_suffix(&self.key, "dot-rest"))
                .size(dot_size, dot_size)
                .group_opacity(1.0, 0.0)
                .group_motion(fast, fast)
                .a11y_hidden();
            let hover_dot = circle_fill(dot_fill)
                .key(key_suffix(&self.key, "dot-hover"))
                .size(hover_dot_size, hover_dot_size)
                .absolute(-1.0, -1.0)
                .group_opacity(0.0, 1.0)
                .group_motion(fast, fast)
                .press_scale(metrics.radio_glyph_pressed_size / hover_dot_size)
                .press_motion(fast, fast)
                .a11y_hidden();
            circle = circle.child(
                el().key(key_suffix(&self.key, "dot"))
                    .size(dot_size, dot_size)
                    .absolute(inset, inset)
                    .child(rest_dot)
                    .child(hover_dot)
                    .a11y_hidden(),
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
            root =
                root.child(body_text(theme, label, normal_text_color(theme, state)).a11y_hidden());
        }
        root = apply_focus_visual(root, theme, metrics.radio_size * 0.5);
        if let Some(interaction) = sel_fill {
            root = wire_sel_fill::<S>(root, interaction);
        }
        if !disabled {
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
                .child(body_text(theme, header.clone(), theme.colors.text_primary).a11y_hidden());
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
