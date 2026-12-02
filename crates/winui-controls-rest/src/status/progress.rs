use rune::{Color, Easing, El, LineCap, LoopSpec, Shape, canvas_with, el};
use winui_tokens::{ThemeMode, WinUiMetrics, WinUiTheme};

fn key_suffix(key: &str, suffix: &str) -> String {
    format!("{key}-{suffix}")
}

fn clamp01(value: f32) -> f32 {
    if value.is_finite() {
        value.clamp(0.0, 1.0)
    } else {
        0.0
    }
}

/// Progress value and visual state shared by `ProgressBar` and `ProgressRing`.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum ProgressState {
    /// A normalized value in `0.0..=1.0` (values outside the range are clamped).
    Determinate(f32),
    /// Unknown-duration progress.
    Indeterminate,
    /// Determinate progress shown in the caution color at reduced opacity.
    Paused(f32),
    /// Determinate progress shown in the critical color.
    Error(f32),
}

impl ProgressState {
    pub fn value(self) -> Option<f32> {
        match self {
            Self::Determinate(v) | Self::Paused(v) | Self::Error(v) => Some(clamp01(v)),
            Self::Indeterminate => None,
        }
    }

    pub fn is_indeterminate(self) -> bool {
        matches!(self, Self::Indeterminate)
    }
}

pub(crate) fn state_color(theme: &WinUiTheme, state: ProgressState) -> Color {
    if let ThemeMode::HighContrast(scheme) = theme.mode {
        let colors = scheme.colors();
        return match state {
            ProgressState::Paused(_) => colors.gray_text,
            ProgressState::Determinate(_)
            | ProgressState::Indeterminate
            | ProgressState::Error(_) => colors.highlight,
        };
    }
    match state {
        ProgressState::Determinate(_) | ProgressState::Indeterminate => {
            theme.colors.accent_fill_default
        }
        ProgressState::Paused(_) => theme.colors.system_caution,
        ProgressState::Error(_) => theme.colors.system_critical,
    }
}

pub(crate) fn progress_track_color(theme: &WinUiTheme) -> Color {
    if let ThemeMode::HighContrast(scheme) = theme.mode {
        scheme.colors().button_text
    } else {
        theme.colors.control_strong_fill_default
    }
}

fn progress_a11y_value(state: ProgressState) -> String {
    match state.value() {
        Some(value) => format!("{}%", (value * 100.0).round() as u32),
        None => "Indeterminate".into(),
    }
}

pub(crate) const INDETERMINATE_CYCLE_SECONDS: f64 = 2.0;
pub(crate) const INDETERMINATE_FIRST_PULSE_SECONDS: f64 = 1.5;
pub(crate) const INDETERMINATE_SECOND_PULSE_DELAY_SECONDS: f64 = 0.75;
const FIRST_PULSE_END_PHASE: f32 =
    (INDETERMINATE_FIRST_PULSE_SECONDS / INDETERMINATE_CYCLE_SECONDS) as f32;
const SECOND_PULSE_START_PHASE: f32 =
    (INDETERMINATE_SECOND_PULSE_DELAY_SECONDS / INDETERMINATE_CYCLE_SECONDS) as f32;
// WinUI's indeterminate ProgressBar runs two rectangles whose widths are
// fractions of the track (ProgressBar.cpp UpdateWidthBasedTemplateSettings):
// pulse A is 40% wide and translates -100%..+300% of its own width while
// pulse B is 60% wide and translates -150%..+166%. The values below are the
// pulse widths and the translate range expressed as fractions of the track.
const PULSE_A_WIDTH: f32 = 0.4;
const PULSE_B_WIDTH: f32 = 0.6;
const PULSE_A_FROM: f32 = -PULSE_A_WIDTH;
const PULSE_A_TO: f32 = PULSE_A_WIDTH * 3.0;
const PULSE_B_FROM: f32 = -PULSE_B_WIDTH * 1.5;
const PULSE_B_TO: f32 = PULSE_B_WIDTH * 1.66;
const INDETERMINATE_PULSE_WIDTHS: [f32; 2] = [PULSE_A_WIDTH, PULSE_B_WIDTH];
// Fixed-arc approximation of the native ring's breathing sweep (see ring_shape).
const INDETERMINATE_RING_SWEEP: f32 = 100.0;
// 450 deg/s = 900 deg per 2 s Lottie loop.
const INDETERMINATE_RING_ROTATION_SECONDS: f64 = 0.8;

// Piecewise-linear samples of WinUI's cubic-bezier(0.4, 0, 0.6, 1) key spline.
// The x coordinates are normalized over the 2 s cycle: the first pulse reaches
// the end at 1.5 s and holds there; the second holds for 0.75 s before moving.
const FIRST_PULSE_STOPS: &[[f32; 2]] = &[
    [0.0, 0.0],
    [0.046875, 0.008269],
    [0.09375, 0.03349],
    [0.140625, 0.075953],
    [0.1875, 0.135307],
    [0.234375, 0.210316],
    [0.28125, 0.298633],
    [0.328125, 0.396721],
    [0.375, 0.5],
    [0.421875, 0.603279],
    [0.46875, 0.701367],
    [0.515625, 0.789684],
    [0.5625, 0.864693],
    [0.609375, 0.924047],
    [0.65625, 0.96651],
    [0.703125, 0.991731],
    [FIRST_PULSE_END_PHASE, 1.0],
    [1.0, 1.0],
];
const SECOND_PULSE_STOPS: &[[f32; 2]] = &[
    [SECOND_PULSE_START_PHASE, 0.0],
    [0.414063, 0.008269],
    [0.453125, 0.03349],
    [0.492188, 0.075953],
    [0.53125, 0.135307],
    [0.570313, 0.210316],
    [0.609375, 0.298633],
    [0.648438, 0.396721],
    [0.6875, 0.5],
    [0.726563, 0.603279],
    [0.765625, 0.701367],
    [0.804688, 0.789684],
    [0.84375, 0.864693],
    [0.882813, 0.924047],
    [0.921875, 0.96651],
    [0.960938, 0.991731],
    [1.0, 1.0],
];
const FIRST_PULSE_EASING: Easing = Easing::Piecewise(FIRST_PULSE_STOPS);
const SECOND_PULSE_EASING: Easing = Easing::Piecewise(SECOND_PULSE_STOPS);

pub(crate) fn progressbar_track_opacity(state: ProgressState) -> f32 {
    if state.is_indeterminate() { 0.0 } else { 1.0 }
}

fn pulse_position(phase: f32, from: f32, to: f32, easing: Easing) -> f32 {
    from + (to - from) * easing.eval(phase)
}

/// Indeterminate pulse left edges as fractions of the track width.
pub(crate) fn pulse_positions(phase: f32) -> (f32, f32) {
    (
        pulse_position(phase, PULSE_A_FROM, PULSE_A_TO, FIRST_PULSE_EASING),
        pulse_position(phase, PULSE_B_FROM, PULSE_B_TO, SECOND_PULSE_EASING),
    )
}

fn progress_bar_shape(
    size: [f32; 2],
    theme: &WinUiTheme,
    state: ProgressState,
    phase: f32,
) -> Shape {
    let width = size[0].max(0.0);
    let height = size[1].max(0.0);
    let track_color = {
        let color = progress_track_color(theme);
        color.alpha(color.a * progressbar_track_opacity(state))
    };
    let active_color = state_color(theme, state);
    let opacity = if matches!(state, ProgressState::Paused(_)) && !theme.mode.is_high_contrast() {
        0.6
    } else {
        1.0
    };
    let mut shape =
        Shape::new().rounded_rect([0.0, (height - 1.0) * 0.5, width, 1.0], 0.5, track_color);
    if let Some(value) = state.value() {
        if width > 0.0 && value > 0.0 {
            shape = shape.rounded_rect(
                [0.0, 0.0, width * value, height],
                1.5,
                active_color.alpha(active_color.a * opacity),
            );
        }
    } else {
        let (a, b) = pulse_positions(phase);
        for (start, pulse_w) in [a, b].into_iter().zip(INDETERMINATE_PULSE_WIDTHS) {
            let x = start * width;
            // Clip the soft end rectangles to the track's logical bounds. Rounded rectangles
            // outside the canvas are naturally clipped by the shape viewport.
            shape = shape.rounded_rect([x, 0.0, pulse_w * width, height], 1.5, active_color);
        }
    }
    shape
}

/// Horizontal WinUI 3 `ProgressBar`.
///
/// The control is a 3 px high container whose 1 px track is vertically centered. Active
/// progress is 3 px high with a 1.5 px radius. Indeterminate mode uses two staggered looping
/// pulses in live sessions; call `.phase(f32)` for deterministic headless snapshots.
pub struct ProgressBar {
    key: String,
    state: ProgressState,
    width: Option<f32>,
    phase: Option<f32>,
    animated: bool,
    label: Option<String>,
}

impl ProgressBar {
    pub fn new(key: impl Into<String>, state: ProgressState) -> Self {
        Self {
            key: key.into(),
            state,
            width: None,
            phase: None,
            animated: true,
            label: None,
        }
    }

    pub fn determinate(key: impl Into<String>, value: f32) -> Self {
        Self::new(key, ProgressState::Determinate(value))
    }

    pub fn indeterminate(key: impl Into<String>) -> Self {
        Self::new(key, ProgressState::Indeterminate)
    }

    pub fn paused(key: impl Into<String>, value: f32) -> Self {
        Self::new(key, ProgressState::Paused(value))
    }

    pub fn error(key: impl Into<String>, value: f32) -> Self {
        Self::new(key, ProgressState::Error(value))
    }

    pub fn width(mut self, width: f32) -> Self {
        self.width = Some(width);
        self
    }

    /// Deterministic animation phase in `0.0..1.0`, primarily for headless snapshots.
    /// Setting a phase disables live looping for this control.
    pub fn phase(mut self, phase: f32) -> Self {
        self.phase = Some(if phase.is_finite() {
            phase.rem_euclid(1.0)
        } else {
            0.0
        });
        self
    }

    /// Enable or disable the live render-clock loop for indeterminate progress.
    pub fn animated(mut self, animated: bool) -> Self {
        self.animated = animated;
        self
    }

    pub fn label(mut self, label: impl Into<String>) -> Self {
        self.label = Some(label.into());
        self
    }

    pub fn build(self, theme: &WinUiTheme) -> El {
        let metrics = WinUiMetrics::default();
        let theme_copy = *theme;
        let state = self.state;
        let static_phase = self.phase.unwrap_or(0.42);
        let use_live_loop = state.is_indeterminate() && self.animated && self.phase.is_none();
        let shape_phase = if use_live_loop { 0.0 } else { static_phase };
        let label = self.label.unwrap_or_else(|| "Progress".into());
        let value_text = progress_a11y_value(state);
        let mut root = canvas_with(move |size, _scale| {
            if use_live_loop {
                // Live pulses are separate looping elements; the vector layer draws only the track.
                let color = progress_track_color(&theme_copy);
                Shape::new().rounded_rect(
                    [0.0, (size[1] - 1.0).max(0.0) * 0.5, size[0].max(0.0), 1.0],
                    0.5,
                    color.alpha(color.a * progressbar_track_opacity(state)),
                )
            } else {
                progress_bar_shape(size, &theme_copy, state, shape_phase)
            }
        })
        .key(self.key.clone())
        .role("progressbar")
        .label(label)
        .h(metrics.progressbar_fill_height)
        .clip_rounded(1.5);
        if let Some(value) = state.value() {
            root = root
                .range_value((value * 100.0) as f64, 0.0, 100.0)
                .a11y_value(value_text);
        } else {
            root = root.a11y_value(value_text);
        }
        root = if let Some(width) = self.width {
            root.w(width)
        } else {
            root.w_full()
        };

        if use_live_loop {
            let active = state_color(theme, state);
            // Slide offsets are fractions of each pulse's own width, matching WinUI's
            // template settings: pulse A (40% of track) runs -100%..+300% of its width,
            // pulse B (60%) waits 0.75 s then runs -150%..+166%. The piecewise curves
            // encode the 2 s cycle and WinUI's cubic-bezier(0.4, 0, 0.6, 1) key spline.
            let specs = [
                (
                    "pulse-a",
                    PULSE_A_WIDTH,
                    LoopSpec::slide(INDETERMINATE_CYCLE_SECONDS, [-1.0, 0.0], [3.0, 0.0])
                        .easing(FIRST_PULSE_EASING),
                ),
                (
                    "pulse-b",
                    PULSE_B_WIDTH,
                    LoopSpec::slide(INDETERMINATE_CYCLE_SECONDS, [-1.5, 0.0], [1.66, 0.0])
                        .easing(SECOND_PULSE_EASING),
                ),
            ];
            for (suffix, width_frac, spec) in specs {
                root = root.child(
                    el().key(key_suffix(&self.key, suffix))
                        .absolute(0.0, 0.0)
                        .w_frac(width_frac)
                        .h_full()
                        .radius(1.5)
                        .fill(active)
                        .a11y_hidden()
                        .looping(spec),
                );
            }
        }
        root
    }
}

fn polar(center: f32, radius: f32, degrees_clockwise_from_top: f32) -> (f32, f32) {
    let radians = (degrees_clockwise_from_top - 90.0).to_radians();
    (
        center + radius * radians.cos(),
        center + radius * radians.sin(),
    )
}

fn arc_path(size: f32, stroke_width: f32, start_degrees: f32, sweep_degrees: f32) -> String {
    let center = size * 0.5;
    let radius = (size - stroke_width).max(1.0) * 0.5;
    let sweep = sweep_degrees.clamp(0.0, 359.999);
    let (sx, sy) = polar(center, radius, start_degrees);
    let (ex, ey) = polar(center, radius, start_degrees + sweep);
    let large = if sweep > 180.0 { 1 } else { 0 };
    format!("M {sx:.3} {sy:.3} A {radius:.3} {radius:.3} 0 {large} 1 {ex:.3} {ey:.3}")
}

fn circle_path(size: f32, stroke_width: f32) -> String {
    let center = size * 0.5;
    let radius = (size - stroke_width).max(1.0) * 0.5;
    // Two half arcs avoid SVG's degenerate full-circle single-arc form.
    format!(
        "M {cx:.3} {top:.3} A {r:.3} {r:.3} 0 1 1 {cx:.3} {bottom:.3} A {r:.3} {r:.3} 0 1 1 {cx:.3} {top:.3}",
        cx = center,
        top = center - radius,
        bottom = center + radius,
        r = radius
    )
}

fn ring_shape(
    size: [f32; 2],
    theme: &WinUiTheme,
    state: ProgressState,
    stroke_width: f32,
    phase: f32,
    live_loop: bool,
    show_track: bool,
) -> Shape {
    let extent = size[0].min(size[1]).max(0.0);
    if extent <= 0.0 {
        return Shape::new();
    }
    let active = state_color(theme, state);
    let mut shape = Shape::new();
    if show_track {
        let track = progress_track_color(theme);
        let track = if theme.mode.is_high_contrast() {
            track
        } else {
            track.alpha(track.a * 0.28)
        };
        shape = shape.stroke_svg(
            &circle_path(extent, stroke_width),
            stroke_width,
            LineCap::Round,
            track,
        );
    }
    match state {
        ProgressState::Determinate(value)
        | ProgressState::Paused(value)
        | ProgressState::Error(value) => {
            let value = clamp01(value);
            if value > 0.0 {
                let sweep = (value * 360.0).min(359.999);
                shape = shape.stroke_svg(
                    &arc_path(extent, stroke_width, 0.0, sweep),
                    stroke_width,
                    LineCap::Round,
                    active,
                );
            }
        }
        ProgressState::Indeterminate => {
            // WinUI's indeterminate ring is a 2 s Lottie (ProgressRingIndeterminate)
            // whose arc extent breathes roughly 15-190 degrees while the container
            // rotates 900 degrees per loop. Rune's loop primitives cannot animate
            // the sweep itself, so the arc uses the time-averaged extent (~100 deg)
            // and the live loop matches the 450 deg/s rotation (0.8 s per turn).
            // Deterministic mode bakes the phase into the geometry so screenshots
            // can assert it exactly.
            let start = if live_loop { 0.0 } else { phase * 360.0 };
            shape = shape.stroke_svg(
                &arc_path(extent, stroke_width, start, INDETERMINATE_RING_SWEEP),
                stroke_width,
                LineCap::Round,
                active,
            );
        }
    }
    shape
}

/// Circular WinUI 3 `ProgressRing` with rounded SVG arc caps.
pub struct ProgressRing {
    key: String,
    state: ProgressState,
    size: f32,
    stroke_width: Option<f32>,
    phase: Option<f32>,
    animated: bool,
    show_track: bool,
    label: Option<String>,
}

impl ProgressRing {
    pub fn new(key: impl Into<String>, state: ProgressState) -> Self {
        Self {
            key: key.into(),
            state,
            size: 32.0,
            stroke_width: None,
            phase: None,
            animated: true,
            show_track: false,
            label: None,
        }
    }

    pub fn determinate(key: impl Into<String>, value: f32) -> Self {
        Self::new(key, ProgressState::Determinate(value))
    }

    pub fn indeterminate(key: impl Into<String>) -> Self {
        Self::new(key, ProgressState::Indeterminate)
    }

    pub fn size(mut self, size: f32) -> Self {
        self.size = if size.is_finite() {
            size.max(12.0)
        } else {
            32.0
        };
        self
    }

    /// Explicit stroke width. Defaults to WinUI's 4 px `ProgressRingStrokeThickness`.
    pub fn stroke_width(mut self, width: f32) -> Self {
        self.stroke_width = Some(if width.is_finite() {
            width.max(1.0)
        } else {
            WinUiMetrics::default().progressring_stroke_thickness
        });
        self
    }

    /// Deterministic rotation phase in `0.0..1.0` for indeterminate snapshots.
    pub fn phase(mut self, phase: f32) -> Self {
        self.phase = Some(if phase.is_finite() {
            phase.rem_euclid(1.0)
        } else {
            0.0
        });
        self
    }

    pub fn animated(mut self, animated: bool) -> Self {
        self.animated = animated;
        self
    }

    pub fn show_track(mut self, show_track: bool) -> Self {
        self.show_track = show_track;
        self
    }

    pub fn label(mut self, label: impl Into<String>) -> Self {
        self.label = Some(label.into());
        self
    }

    pub(crate) fn resolved_stroke_width(&self) -> f32 {
        self.stroke_width
            .unwrap_or(WinUiMetrics::default().progressring_stroke_thickness)
    }

    pub fn build(self, theme: &WinUiTheme) -> El {
        let size = self.size;
        let stroke_width = self.resolved_stroke_width();
        let use_live_loop = self.state.is_indeterminate() && self.animated && self.phase.is_none();
        let phase = self.phase.unwrap_or(0.0);
        let theme_copy = *theme;
        let state = self.state;
        let show_track = self.show_track;
        let label = self.label.unwrap_or_else(|| "Progress".into());
        let value_text = progress_a11y_value(state);
        let mut root = canvas_with(move |canvas_size, _scale| {
            ring_shape(
                canvas_size,
                &theme_copy,
                state,
                stroke_width,
                phase,
                use_live_loop,
                show_track,
            )
        })
        .key(self.key)
        .role("progressbar")
        .label(label)
        .size(size, size);
        if let Some(value) = state.value() {
            root = root
                .range_value((value * 100.0) as f64, 0.0, 100.0)
                .a11y_value(value_text);
        } else {
            root = root.a11y_value(value_text);
        }
        if use_live_loop {
            root = root.looping(LoopSpec::rotation(INDETERMINATE_RING_ROTATION_SECONDS));
        }
        root
    }
}
