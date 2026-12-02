use std::rc::Rc;

use rune::{Color, Cursor, Curve, Easing, El, col, el, row};
use winui_tokens::{WinUiMetrics, WinUiMotion, WinUiTheme};

use winui_controls_core::ControlState;
use winui_controls_core::primitives::apply_focus_visual;

use winui_controls_core::shared::{
    body_text, effective_state, is_disabled, key_suffix, normal_text_color,
};

use crate::paint::centered_stroke;
use crate::sel_fill::{SelFillMode, bind_sel_fill, selection_fill, wire_sel_fill};

/// ToggleSwitch's knob travel is a `RepositionThemeAnimation` on
/// `ControlFastOutSlowInKeySpline` cubic-bezier(0,0,0,1) — a decelerating curve, not a spring.
/// Frame measurements of the native template show the visible center reaching its final position
/// over roughly 200 ms after pointer release, slower than the nominal 167 ms FastInvoke token.
fn toggle_reposition_motion() -> Curve {
    Curve::tween(0.2, Easing::cubic(0.0, 0.0, 0.0, 1.0))
}

/// WinUI `ToggleSwitch` with the exact 40 x 20 pill track and spring-positioned circular knob.
pub struct ToggleSwitch<S> {
    key: String,
    header: Option<String>,
    on: bool,
    on_content: Option<String>,
    off_content: Option<String>,
    visual_state: ControlState,
    disabled: bool,
    on_change: Option<Rc<dyn Fn(&mut S, bool) + 'static>>,
}

impl<S: 'static> ToggleSwitch<S> {
    pub fn new(key: impl Into<String>) -> Self {
        Self {
            key: key.into(),
            header: None,
            on: false,
            on_content: Some("On".into()),
            off_content: Some("Off".into()),
            visual_state: ControlState::Rest,
            disabled: false,
            on_change: None,
        }
    }

    pub fn header(mut self, header: impl Into<String>) -> Self {
        self.header = Some(header.into());
        self
    }

    pub fn on(mut self, on: bool) -> Self {
        self.on = on;
        self
    }

    pub fn checked(self, on: bool) -> Self {
        self.on(on)
    }

    pub fn on_content(mut self, content: impl Into<String>) -> Self {
        self.on_content = Some(content.into());
        self
    }

    pub fn off_content(mut self, content: impl Into<String>) -> Self {
        self.off_content = Some(content.into());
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
        let fast = WinUiMotion::fast_invoke();

        let (rest, hover, pressed, disabled_fill) = if self.on {
            (
                theme.colors.accent_fill_default,
                theme.colors.accent_fill_secondary,
                theme.colors.accent_fill_tertiary,
                theme.colors.accent_fill_disabled,
            )
        } else {
            (
                theme.colors.control_alt_fill_secondary,
                theme.colors.control_alt_fill_tertiary,
                theme.colors.control_alt_fill_quarternary,
                theme.colors.control_alt_fill_disabled,
            )
        };
        let stroke = if self.on && !theme.mode.is_high_contrast() {
            Color::TRANSPARENT
        } else if disabled {
            theme.colors.control_strong_stroke_disabled
        } else {
            theme.colors.control_strong_stroke_default
        };
        let knob_fill = if self.on {
            match state {
                ControlState::Rest | ControlState::Hover => theme.colors.text_on_accent_primary,
                ControlState::Pressed => theme.colors.text_on_accent_secondary,
                ControlState::Disabled => theme.colors.text_on_accent_disabled,
            }
        } else if disabled {
            theme.colors.control_strong_fill_disabled
        } else {
            // ToggleSwitchKnobFillOff is TextFillColorSecondary, not the translucent
            // ControlStrongFill used for glyphs and pressed surfaces. Over the dark
            // track this is the visibly light gray (#cecece) native off-state knob.
            theme.colors.text_secondary
        };

        let knob_size = metrics.toggle_knob_size;
        let knob_center_x = if self.on {
            metrics.toggle_track_width - metrics.toggle_track_height * 0.5
        } else {
            metrics.toggle_track_height * 0.5
        };
        let knob_x = knob_center_x - knob_size * 0.5;
        let knob_y = (metrics.toggle_track_height - knob_size) * 0.5;
        let knob = if state == ControlState::Rest {
            let rest_circle = el()
                .key(key_suffix(&self.key, "knob-rest"))
                .size(12.0, 12.0)
                .radius(6.0)
                .fill(knob_fill)
                .group_opacity(1.0, 0.0)
                .group_motion(fast, fast)
                .a11y_hidden();
            let hover_circle = el()
                .key(key_suffix(&self.key, "knob-hover"))
                .size(14.0, 14.0)
                .absolute(-1.0, -1.0)
                .radius(7.0)
                .fill(knob_fill)
                .group_opacity(0.0, 1.0)
                .group_motion(fast, fast)
                .press_scale(1.12)
                .press_motion(fast, fast)
                .a11y_hidden();
            el().key(key_suffix(&self.key, "knob"))
                .size(knob_size, knob_size)
                .absolute(knob_x, knob_y)
                .frame_motion(toggle_reposition_motion())
                .child(rest_circle)
                .child(hover_circle)
                .a11y_hidden()
        } else {
            let (w, h) = match state {
                ControlState::Pressed => (17.0, 14.0),
                ControlState::Hover => (14.0, 14.0),
                _ => (12.0, 12.0),
            };
            el().key(key_suffix(&self.key, "knob"))
                .size(w, h)
                .absolute(
                    knob_center_x - w * 0.5,
                    metrics.toggle_track_height * 0.5 - h * 0.5,
                )
                .radius(h * 0.5)
                .fill(knob_fill)
                .frame_motion(toggle_reposition_motion())
                .a11y_hidden()
        };
        // The off→on rest-colour flip eases over the 83 ms control micro-transition while
        // hover/press tints snap, matching frame captures of the native track.
        let sel_fill = if state == ControlState::Rest {
            Some(selection_fill(
                &key_suffix(&self.key, "track"),
                rest,
                hover,
                pressed,
                if self.on {
                    SelFillMode::ToggleOn
                } else {
                    SelFillMode::Neutral
                },
            ))
        } else {
            None
        };
        let mut track_el = el()
            .key(key_suffix(&self.key, "track"))
            .size(metrics.toggle_track_width, metrics.toggle_track_height)
            .radius(metrics.toggle_track_radius)
            .a11y_hidden();
        if stroke.a > 0.0 {
            let t = 1.0;
            track_el = track_el.child(
                centered_stroke(t, metrics.toggle_track_radius, stroke)
                    .size(
                        metrics.toggle_track_width + t,
                        metrics.toggle_track_height + t,
                    )
                    .absolute(-t * 0.5, -t * 0.5),
            );
        }
        track_el = track_el.child(knob);
        let track = match state {
            ControlState::Rest => {
                bind_sel_fill(track_el.fill(rest), sel_fill.as_ref().expect("rest fill"))
            }
            ControlState::Hover => track_el.fill(hover),
            ControlState::Pressed => track_el.fill(pressed),
            ControlState::Disabled => track_el.fill(disabled_fill),
        };

        let mut control_row = row()
            .key(key_suffix(&self.key, "control"))
            .min_h(32.0)
            .center_y()
            .gap(10.0)
            .child(track);
        let content = if self.on {
            self.on_content.clone()
        } else {
            self.off_content.clone()
        };
        if let Some(content) = content.filter(|s| !s.is_empty()) {
            control_row = control_row
                .child(body_text(theme, content, normal_text_color(theme, state)).a11y_hidden());
        }

        let accessible = self
            .header
            .clone()
            .unwrap_or_else(|| "ToggleSwitch".to_string());
        let mut root = col()
            .key(self.key)
            .role("switch")
            .label(accessible)
            .checked(self.on)
            .min_w(metrics.toggle_min_width)
            .gap(8.0)
            .hit()
            .focusable(!disabled)
            .press_on_return()
            .cursor(Cursor::Pointer)
            .hover_group();
        if let Some(header) = self.header {
            root =
                root.child(body_text(theme, header, normal_text_color(theme, state)).a11y_hidden());
        }
        root = root.child(control_row);
        root = apply_focus_visual(root, theme, metrics.toggle_track_radius);
        if let Some(interaction) = sel_fill {
            root = wire_sel_fill::<S>(root, interaction);
        }
        if !disabled {
            if let Some(change) = self.on_change {
                let next = !self.on;
                root = root.on_press(move |s: &mut S| change(s, next));
            }
        }
        root.disabled(disabled)
    }
}
