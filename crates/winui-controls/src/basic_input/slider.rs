use std::rc::Rc;

use rune::{Color, Cursor, Drag, El, Key, KeyEvent, Shape, Tx, canvas_with, col, el};
use winui_tokens::{ThemeMode, WinUiMetrics, WinUiRadii, WinUiTheme, circle_elevation_border};

use crate::primitives::apply_focus_visual;
use crate::{ControlState, Orientation};

use super::shared::{body_text, clamp01, effective_state, is_disabled, normal_text_color};

/// WinUI slider tick placement.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum TickPlacement {
    #[default]
    None,
    /// Above a horizontal slider, or left of a vertical slider.
    TopLeft,
    /// Below a horizontal slider, or right of a vertical slider.
    BottomRight,
    /// Both outer sides of the track.
    Outside,
    /// Crisply over the track itself.
    Inline,
}

#[derive(Clone, Copy, Debug)]
pub(crate) struct SliderMath {
    pub min: f32,
    pub max: f32,
    pub step: f32,
}

impl SliderMath {
    pub(crate) fn new(min: f32, max: f32, step: f32) -> Self {
        let (mut min, mut max) = if min.is_finite() && max.is_finite() {
            (min, max)
        } else {
            (0.0, 100.0)
        };
        if min > max {
            std::mem::swap(&mut min, &mut max);
        }
        let step = if step.is_finite() && step > 0.0 {
            step
        } else {
            1.0
        };
        Self { min, max, step }
    }

    pub(crate) fn clamp(self, value: f32) -> f32 {
        if value.is_finite() {
            value.clamp(self.min, self.max)
        } else {
            self.min
        }
    }

    pub(crate) fn snap(self, value: f32) -> f32 {
        let value = self.clamp(value);
        let span = self.max - self.min;
        if span <= 0.0 {
            return self.min;
        }
        let steps = ((value - self.min) / self.step).round();
        self.clamp(self.min + steps * self.step)
    }

    pub(crate) fn fraction(self, value: f32) -> f32 {
        let span = self.max - self.min;
        if span <= 0.0 {
            0.0
        } else {
            clamp01((self.clamp(value) - self.min) / span)
        }
    }

    pub(crate) fn value_from_fraction(self, fraction: f32) -> f32 {
        self.snap(self.min + clamp01(fraction) * (self.max - self.min))
    }
}

fn fraction_from_drag(orientation: Orientation, d: &Drag, thumb: f32) -> f32 {
    match orientation {
        Orientation::Horizontal => {
            let travel = (d.w - thumb).max(1.0);
            (d.x - d.data - thumb * 0.5) / travel
        }
        Orientation::Vertical => {
            let travel = (d.h - thumb).max(1.0);
            1.0 - (d.y - d.data - thumb * 0.5) / travel
        }
    }
}

fn thumb_center(orientation: Orientation, d: &Drag, thumb: f32, fraction: f32) -> f32 {
    match orientation {
        Orientation::Horizontal => thumb * 0.5 + fraction * (d.w - thumb).max(0.0),
        Orientation::Vertical => thumb * 0.5 + (1.0 - fraction) * (d.h - thumb).max(0.0),
    }
}

fn drag_position(d: &Drag, orientation: Orientation) -> f32 {
    match orientation {
        Orientation::Horizontal => d.x,
        Orientation::Vertical => d.y,
    }
}

fn prepare_drag_grab(
    orientation: Orientation,
    d: &mut Drag,
    thumb: f32,
    math: SliderMath,
    value: f32,
) -> bool {
    let position = drag_position(d, orientation);
    let center = thumb_center(orientation, d, thumb, math.fraction(value));
    if (position - center).abs() <= thumb * 0.5 {
        d.data = position - center;
        false
    } else {
        d.data = 0.0;
        true
    }
}

fn add_tick(
    shape: Shape,
    orientation: Orientation,
    position: f32,
    center: f32,
    color: Color,
) -> Shape {
    match orientation {
        Orientation::Horizontal => {
            shape.rounded_rect([position - 0.5, center - 2.0, 1.0, 4.0], 0.5, color)
        }
        Orientation::Vertical => {
            shape.rounded_rect([center - 2.0, position - 0.5, 4.0, 1.0], 0.5, color)
        }
    }
}

fn push_tick(
    mut shape: Shape,
    orientation: Orientation,
    position: f32,
    track_center: f32,
    placement: TickPlacement,
    color: Color,
) -> Shape {
    match placement {
        TickPlacement::None => shape,
        TickPlacement::Inline => add_tick(shape, orientation, position, track_center, color),
        TickPlacement::TopLeft => add_tick(shape, orientation, position, track_center - 6.0, color),
        TickPlacement::BottomRight => {
            add_tick(shape, orientation, position, track_center + 6.0, color)
        }
        TickPlacement::Outside => {
            shape = add_tick(shape, orientation, position, track_center - 6.0, color);
            add_tick(shape, orientation, position, track_center + 6.0, color)
        }
    }
}

pub(crate) fn slider_track_active_colors(
    theme: &WinUiTheme,
    state: ControlState,
) -> (Color, Color) {
    let disabled = is_disabled(state);
    if let ThemeMode::HighContrast(scheme) = theme.mode {
        let colors = scheme.colors();
        if disabled {
            return (colors.gray_text, colors.gray_text);
        }
        return (colors.button_text, colors.highlight);
    }

    let track = if disabled {
        theme.colors.control_strong_fill_disabled
    } else {
        theme.colors.control_strong_fill_default
    };
    let active = if disabled {
        theme.colors.accent_fill_disabled
    } else {
        theme.colors.accent_fill_default
    };
    (track, active)
}

#[allow(clippy::too_many_arguments)]
pub(crate) fn slider_shape(
    size: [f32; 2],
    theme: &WinUiTheme,
    orientation: Orientation,
    math: SliderMath,
    value: f32,
    tick_placement: TickPlacement,
    tick_frequency: Option<f32>,
    state: ControlState,
) -> Shape {
    let metrics = WinUiMetrics::default();
    let radii = WinUiRadii::default();
    let disabled = is_disabled(state);
    let fraction = math.fraction(value);
    let thumb = metrics.slider_thumb_width;
    let track = metrics.slider_track_height;
    let (track_color, active_color) = slider_track_active_colors(theme, state);
    let mut shape = Shape::new();

    let (width, height) = (size[0].max(0.0), size[1].max(0.0));
    let (_center, travel, track_rect, active_rect) = match orientation {
        Orientation::Horizontal => {
            let track_y = (height - track) * 0.5;
            let travel = (width - thumb).max(0.0);
            let center = thumb * 0.5 + fraction * travel;
            (
                center,
                travel,
                [0.0, track_y, width, track],
                [0.0, track_y, center, track],
            )
        }
        Orientation::Vertical => {
            let track_x = (width - track) * 0.5;
            let travel = (height - thumb).max(0.0);
            let center = thumb * 0.5 + (1.0 - fraction) * travel;
            (
                center,
                travel,
                [track_x, 0.0, track, height],
                [track_x, center, track, height - center],
            )
        }
    };

    shape = shape.rounded_rect(track_rect, radii.slider_track, track_color);
    shape = shape.rounded_rect(active_rect, radii.slider_track, active_color);

    if let Some(frequency) = tick_frequency.filter(|f| f.is_finite() && *f > 0.0) {
        let mut tick_value = math.min;
        let mut guard = 0usize;
        while tick_value <= math.max + f32::EPSILON && guard < 1024 {
            let tick_fraction = math.fraction(tick_value);
            let position = match orientation {
                Orientation::Horizontal => thumb * 0.5 + tick_fraction * travel,
                Orientation::Vertical => thumb * 0.5 + (1.0 - tick_fraction) * travel,
            };
            let track_center = match orientation {
                Orientation::Horizontal => height * 0.5,
                Orientation::Vertical => width * 0.5,
            };
            shape = push_tick(
                shape,
                orientation,
                position,
                track_center,
                tick_placement,
                track_color,
            );
            tick_value += frequency;
            guard += 1;
        }
    }

    let _border = circle_elevation_border(theme.mode, &theme.colors).top;
    let thumb_scale = match state {
        ControlState::Rest | ControlState::Disabled => 1.0,
        ControlState::Hover => metrics.slider_thumb_hover_scale,
        ControlState::Pressed => metrics.slider_thumb_pressed_scale,
    };
    let _inner = metrics.slider_inner_thumb_width * thumb_scale;
    let _solid = if disabled {
        theme.colors.control_fill_disabled
    } else {
        theme.colors.control_solid_fill_default
    };
    shape
}

fn slider_thumb(
    key: String,
    theme: &WinUiTheme,
    orientation: Orientation,
    center: f32,
    track_cross: f32,
    value: f32,
    enabled: bool,
) -> El {
    use winui_tokens::WinUiMotion;
    let fast = WinUiMotion::fast_invoke();
    let active_color = if enabled {
        theme.colors.accent_fill_default
    } else {
        theme.colors.accent_fill_disabled
    };
    let solid = if theme.mode.is_dark() {
        theme.colors.control_fill_input_active
    } else {
        theme.colors.control_fill_default
    };
    let border = circle_elevation_border(theme.mode, &theme.colors);
    let (x, y) = match orientation {
        Orientation::Horizontal => (center - 9.0, track_cross * 0.5 - 9.0),
        Orientation::Vertical => (track_cross * 0.5 - 9.0, center - 9.0),
    };
    let inner = el()
        .key(format!("{key}-inner-rest"))
        .size(12.0, 12.0)
        .absolute(3.0, 3.0)
        .radius(6.0)
        .fill(active_color)
        .group_opacity(1.0, 0.0)
        .group_motion(fast, fast)
        .a11y_hidden();
    let inner_hover = el()
        .key(format!("{key}-inner-hover"))
        .size(14.0, 14.0)
        .absolute(2.0, 2.0)
        .radius(7.0)
        .fill(active_color)
        .group_opacity(0.0, 1.0)
        .group_motion(fast, fast)
        .press_scale(10.0 / 14.0)
        .press_motion(fast, fast)
        .a11y_hidden();
    let formatted = if (value.fract()).abs() < 0.001 {
        format!("{value:.0}")
    } else {
        format!("{value:.1}")
    };
    let tooltip = el()
        .key(format!("{key}-tooltip"))
        .absolute(-13.0, -30.0)
        .min_w(32.0)
        .h(24.0)
        .center()
        .radius(4.0)
        .fill(theme.colors.acrylic_default_fallback)
        .border(1.0, theme.colors.surface_stroke_flyout)
        .group_opacity(0.0, 1.0)
        .group_motion(fast, fast)
        .a11y_hidden()
        .child(
            super::shared::caption_text(theme, formatted, theme.colors.text_primary).a11y_hidden(),
        );
    el().key(key)
        .size(18.0, 18.0)
        .absolute(x, y)
        .radius(9.0)
        .fill(solid)
        .border(1.0, border.bottom)
        .shadow(
            0.0,
            1.0,
            Color::BLACK.alpha(if theme.mode.is_dark() { 0.35 } else { 0.16 }),
        )
        .a11y_hidden()
        .child(inner)
        .child(inner_hover)
        .child(tooltip)
}

/// WinUI `Slider` with exact track, tick, elevation-thumb geometry, pointer dragging, keyboard
/// stepping, and assistive range metadata.
pub struct Slider<S> {
    key: String,
    header: Option<String>,
    orientation: Orientation,
    min: f32,
    max: f32,
    value: f32,
    step: f32,
    small_change: Option<f32>,
    large_change: f32,
    width: Option<f32>,
    height: Option<f32>,
    tick_placement: TickPlacement,
    tick_frequency: Option<f32>,
    visual_state: ControlState,
    disabled: bool,
    on_change: Option<Rc<dyn Fn(&mut S, f32) + 'static>>,
}

impl<S: 'static> Slider<S> {
    pub fn new(key: impl Into<String>, value: f32) -> Self {
        Self {
            key: key.into(),
            header: None,
            orientation: Orientation::Horizontal,
            min: 0.0,
            max: 100.0,
            value,
            step: 1.0,
            small_change: None,
            large_change: 10.0,
            width: None,
            height: None,
            tick_placement: TickPlacement::None,
            tick_frequency: None,
            visual_state: ControlState::Rest,
            disabled: false,
            on_change: None,
        }
    }

    pub fn header(mut self, header: impl Into<String>) -> Self {
        self.header = Some(header.into());
        self
    }

    pub fn orientation(mut self, orientation: Orientation) -> Self {
        self.orientation = orientation;
        self
    }

    pub fn vertical(self) -> Self {
        self.orientation(Orientation::Vertical)
    }

    pub fn min(mut self, min: f32) -> Self {
        self.min = min;
        self
    }

    pub fn max(mut self, max: f32) -> Self {
        self.max = max;
        self
    }

    pub fn range(mut self, min: f32, max: f32) -> Self {
        self.min = min;
        self.max = max;
        self
    }

    pub fn value(mut self, value: f32) -> Self {
        self.value = value;
        self
    }

    pub fn step(mut self, step: f32) -> Self {
        self.step = step;
        self
    }

    pub fn small_change(mut self, change: f32) -> Self {
        self.small_change = Some(change);
        self
    }

    pub fn large_change(mut self, change: f32) -> Self {
        self.large_change = change;
        self
    }

    pub fn width(mut self, width: f32) -> Self {
        self.width = Some(width);
        self
    }

    pub fn height(mut self, height: f32) -> Self {
        self.height = Some(height);
        self
    }

    pub fn tick_placement(mut self, placement: TickPlacement) -> Self {
        self.tick_placement = placement;
        self
    }

    pub fn tick_frequency(mut self, frequency: f32) -> Self {
        self.tick_frequency = Some(frequency);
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

    pub fn on_change(mut self, f: impl Fn(&mut S, f32) + 'static) -> Self {
        self.on_change = Some(Rc::new(f));
        self
    }

    pub fn build(self, theme: &WinUiTheme) -> El {
        let metrics = WinUiMetrics::default();
        let math = SliderMath::new(self.min, self.max, self.step);
        let small_change = self
            .small_change
            .filter(|v| v.is_finite() && *v > 0.0)
            .unwrap_or(math.step);
        let large_change = if self.large_change.is_finite() && self.large_change > 0.0 {
            self.large_change
        } else {
            10.0
        };
        let value = math.snap(self.value);
        let state = effective_state(self.visual_state, self.disabled);
        let disabled = is_disabled(state);
        let orientation = self.orientation;
        let tick_placement = self.tick_placement;
        let tick_frequency = self.tick_frequency;
        let theme_copy = *theme;
        let visual = canvas_with(move |size, _scale| {
            slider_shape(
                size,
                &theme_copy,
                orientation,
                math,
                value,
                tick_placement,
                tick_frequency,
                state,
            )
        })
        .key(super::shared::key_suffix(&self.key, "visual"))
        .a11y_hidden();

        let default_length = match orientation {
            Orientation::Horizontal => 200.0,
            Orientation::Vertical => 160.0,
        };
        let (visual_w, visual_h) = match orientation {
            Orientation::Horizontal => (
                self.width.unwrap_or(default_length),
                self.height.unwrap_or(metrics.slider_horizontal_height),
            ),
            Orientation::Vertical => (
                self.width.unwrap_or(metrics.slider_vertical_width),
                self.height.unwrap_or(default_length),
            ),
        };
        let fraction = math.fraction(value);
        let length = match orientation {
            Orientation::Horizontal => visual_w,
            Orientation::Vertical => visual_h,
        };
        let thumb_center = metrics.slider_thumb_width * 0.5
            + fraction * (length - metrics.slider_thumb_width).max(0.0);
        let mut visual = visual
            .w(visual_w)
            .h(visual_h)
            .hit()
            .cursor(Cursor::Pointer)
            .hover_group()
            .child(slider_thumb(
                super::shared::key_suffix(&self.key, "thumb"),
                theme,
                orientation,
                thumb_center,
                match orientation {
                    Orientation::Horizontal => visual_h,
                    Orientation::Vertical => visual_w,
                },
                value,
                !disabled,
            ));
        if !disabled {
            if let Some(change) = self.on_change.clone() {
                visual = visual.on_drag(move |s: &mut S, d: &mut Drag, tx: &mut Tx| {
                    if d.cancelled() {
                        return;
                    }
                    if d.phase == rune::Phase::Down {
                        let seek = prepare_drag_grab(
                            orientation,
                            d,
                            metrics.slider_thumb_width,
                            math,
                            value,
                        );
                        if !seek {
                            tx.live_only();
                            return;
                        }
                    }
                    let fraction = fraction_from_drag(orientation, d, metrics.slider_thumb_width);
                    tx.instant();
                    change(s, math.value_from_fraction(fraction));
                });
            }
        }

        let accessible = self.header.clone().unwrap_or_else(|| "Slider".into());
        let mut root = col()
            .key(self.key)
            .role("slider")
            .label(accessible)
            .range_value(f64::from(value), f64::from(math.min), f64::from(math.max))
            .range_step(f64::from(math.step))
            .gap(8.0)
            .hit()
            .focusable(!disabled)
            .cursor(Cursor::Pointer);
        if let Some(header) = self.header {
            root =
                root.child(body_text(theme, header, normal_text_color(theme, state)).a11y_hidden());
        }
        root = root.child(visual);
        root = apply_focus_visual(root, theme, WinUiRadii::default().slider_thumb);

        if !disabled {
            if let Some(change) = self.on_change.clone() {
                root = root.on_key(move |s: &mut S, ev: &KeyEvent, _tx: &mut Tx| {
                    let next = match ev.key {
                        Key::Left | Key::Down => Some(math.snap(value - small_change)),
                        Key::Right | Key::Up => Some(math.snap(value + small_change)),
                        Key::PageUp => Some(math.snap(value + large_change)),
                        Key::PageDown => Some(math.snap(value - large_change)),
                        Key::Home => Some(math.min),
                        Key::End => Some(math.max),
                        _ => None,
                    };
                    if let Some(next) = next {
                        change(s, next);
                        true
                    } else {
                        false
                    }
                });
            }
            if let Some(change) = self.on_change.clone() {
                root = root.on_step(move |s: &mut S, delta: i32, _tx: &mut Tx| {
                    change(s, math.snap(value + small_change * delta as f32));
                });
            }
            if let Some(change) = self.on_change.clone() {
                root = root.on_step_limit(move |s: &mut S, end: bool, _tx: &mut Tx| {
                    change(s, if end { math.max } else { math.min });
                });
            }
            if let Some(change) = self.on_change {
                root = root.on_set_value(move |s: &mut S, next: f64, _tx: &mut Tx| {
                    if next.is_finite() {
                        change(s, math.snap(next as f32));
                    }
                });
            }
        }
        root.disabled(disabled)
    }
}
