use std::cell::{Cell, RefCell};
use std::collections::HashMap;
use std::rc::Rc;

use rune::{
    Color, Cursor, Curve, Drag, Easing, El, Key, KeyEvent, Live, Shape, Tx, canvas_with, col, el,
};
use winui_tokens::{ThemeMode, WinUiMetrics, WinUiRadii, WinUiTheme, circle_elevation_border};

use winui_controls_core::primitives::{
    ELEVATION_FILL_INSET, ELEVATION_RING_WIDTH, apply_control_state_instant,
    apply_elevation_border, apply_elevation_ring, apply_focus_visual, elevation_inset_fill,
};
use winui_controls_core::{ControlState, Orientation};

use winui_controls_core::shared::{
    body_text, clamp01, effective_state, is_disabled, normal_text_color,
};

/// Live drag visuals for one Slider thumb, kept across view rebuilds by tree path because
/// `Slider::build` runs again on every value change during a drag.
struct SliderDragLive {
    /// Inner-disc scale: 0.86 at rest, 1.167 hovered, 0.71 pressed/dragging.
    /// WinUI animates the thumb's Scale transform between visual states, so a
    /// single live scale reproduces the shrink/grow instead of crossfading
    /// fixed-size layers.
    scale: Live<f32>,
    /// WinUI Slider state brush for the value fill and thumb disc:
    /// AccentFillColorDefault -> Secondary (pointer over) -> Tertiary (pressed),
    /// swapped discretely by the CommonStates visual state group.
    fill: Live<Color>,
    hovered: Cell<bool>,
    pressed: Cell<bool>,
    c_rest: Color,
    c_hover: Color,
    c_pressed: Color,
}

impl SliderDragLive {
    fn new(rest: Color, hover: Color, pressed: Color) -> Self {
        Self {
            scale: Live::new(0.86),
            fill: Live::new(rest),
            hovered: Cell::new(false),
            pressed: Cell::new(false),
            c_rest: rest,
            c_hover: hover,
            c_pressed: pressed,
        }
    }

    fn set_hovered(&self, inside: bool) {
        self.hovered.set(inside);
        if !self.pressed.get() {
            self.scale.set(if inside { 1.167 } else { 0.86 });
            self.fill
                .set(if inside { self.c_hover } else { self.c_rest });
        }
    }

    fn press(&self) {
        self.pressed.set(true);
        self.scale.set(0.71);
        self.fill.set(self.c_pressed);
    }

    fn drag(&self) {
        self.pressed.set(true);
        self.scale.set(0.71);
        self.fill.set(self.c_pressed);
    }

    fn release(&self) {
        self.pressed.set(false);
        self.scale
            .set(if self.hovered.get() { 1.167 } else { 0.86 });
        self.fill.set(if self.hovered.get() {
            self.c_hover
        } else {
            self.c_rest
        });
    }
}

thread_local! {
    static SLIDER_DRAG_LIVE: RefCell<HashMap<(u64, String), Rc<SliderDragLive>>> =
        RefCell::new(HashMap::new());
}

fn kept_slider_drag_live(
    key: &str,
    rest: Color,
    hover: Color,
    pressed: Color,
) -> Rc<SliderDragLive> {
    let id = (rune::current_runtime_id(), key.to_owned());
    SLIDER_DRAG_LIVE.with(|controls| {
        let mut controls = controls.borrow_mut();
        if controls.len() >= 512 && !controls.contains_key(&id) {
            controls.retain(|_, control| Rc::strong_count(control) > 1);
            if controls.len() >= 512 {
                controls.clear();
            }
        }
        controls
            .entry(id)
            .or_insert_with(|| Rc::new(SliderDragLive::new(rest, hover, pressed)))
            .clone()
    })
}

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
        // Outside TickBars are 4 px tall with a 4 px gap from the 4 px track:
        // their centers sit 8 px from the track center in WinUI's 32 px template.
        TickPlacement::TopLeft => add_tick(shape, orientation, position, track_center - 8.0, color),
        TickPlacement::BottomRight => {
            add_tick(shape, orientation, position, track_center + 8.0, color)
        }
        TickPlacement::Outside => {
            shape = add_tick(shape, orientation, position, track_center - 8.0, color);
            add_tick(shape, orientation, position, track_center + 8.0, color)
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

/// The `(rest, hover, pressed, disabled)` state colors of the slider's accent-painted parts:
/// the value fill and the thumb's inner disc.
///
/// WinUI's CommonStates group swaps `AccentFillColorDefault` -> Secondary (pointer over) ->
/// Tertiary (pressed) for both. In high contrast the generic accent tokens all resolve to the
/// window color in this crate's palette, which would erase the value fill and thumb disc
/// against the track; the native high-contrast theme resources instead collapse every enabled
/// accent step to the system Highlight color and the disabled step to GrayText — the same
/// resolution [`slider_track_active_colors`] applies to the decrease rect. Drive the paint
/// from those system colors so the value fill and thumb stay visible in every scheme.
pub(crate) fn slider_value_state_colors(theme: &WinUiTheme) -> (Color, Color, Color, Color) {
    if let ThemeMode::HighContrast(scheme) = theme.mode {
        let colors = scheme.colors();
        return (
            colors.highlight,
            colors.highlight,
            colors.highlight,
            colors.gray_text,
        );
    }
    (
        theme.colors.accent_fill_default,
        theme.colors.accent_fill_secondary,
        theme.colors.accent_fill_tertiary,
        theme.colors.accent_fill_disabled,
    )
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
    let fraction = math.fraction(value);
    let thumb = metrics.slider_thumb_width;
    let track = metrics.slider_track_height;
    let (track_color, _active_color) = slider_track_active_colors(theme, state);
    let mut shape = Shape::new();

    let (width, height) = (size[0].max(0.0), size[1].max(0.0));
    let (_center, travel, track_rect, _active_rect) = match orientation {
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
    // The accent value fill is NOT painted here: the `value-fill` element on top
    // of this canvas owns it so its CommonStates color (default/secondary/
    // tertiary) and live binding are not hidden under an opaque canvas copy.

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

    shape
}

fn slider_thumb(
    key: String,
    theme: &WinUiTheme,
    orientation: Orientation,
    center: f32,
    track_cross: f32,
    state: ControlState,
    drag_live: Rc<SliderDragLive>,
    drag_live_slot: Rc<RefCell<Option<Rc<SliderDragLive>>>>,
) -> El {
    // WinUI's thumb template scales a 12x12 inner ellipse: 0.86 at rest,
    // 1.167 on hover and 0.71 while pressed. The surrounding 22x22 solid
    // thumb does not scale. State entry is ControlNormalAnimationDuration
    // (250 ms) and return is ControlFastAnimationDuration (167 ms), both
    // with ControlFastOutSlowInKeySpline cubic-bezier(0,0,0,1).
    let enter = Curve::tween(0.250, Easing::cubic(0.0, 0.0, 0.0, 1.0));
    let exit = Curve::tween(0.167, Easing::cubic(0.0, 0.0, 0.0, 1.0));
    let solid = theme.colors.control_solid_fill_default;
    let border = circle_elevation_border(theme.mode, &theme.colors);
    let (x, y) = match orientation {
        Orientation::Horizontal => (center - 9.0, track_cross * 0.5 - 9.0),
        Orientation::Vertical => (track_cross * 0.5 - 9.0, center - 9.0),
    };
    let thumb_key = key.clone();

    // The Thumb's layout box is 18x18, but its template Border has Margin="-2",
    // so the visible solid/elevation outer thumb is 22x22 and overhangs the
    // layout box by two dips on every side. Both centers coincide.
    let outer_fill =
        elevation_inset_fill(el().fill(solid).a11y_hidden(), ELEVATION_FILL_INSET, 10.0);
    let mut outer = el()
        .size(22.0, 22.0)
        .absolute(-2.0, -2.0)
        .radius(10.0)
        .a11y_hidden()
        .child(outer_fill);
    if theme.mode.is_high_contrast() {
        outer = apply_elevation_border(outer, border, 1.0);
    } else {
        // SliderThumbBorderBrush is the ordinary ControlElevationBorderBrush,
        // not CircleElevationBorderBrush. As on Button, XAML pixel-rounds its
        // one-dip stroke to two device px at 150%.
        outer = apply_elevation_ring(
            outer,
            theme.colors.control_stroke_secondary,
            theme.colors.control_stroke_default,
            ELEVATION_RING_WIDTH,
            10.0,
            !theme.mode.is_dark(),
            None,
        );
    }
    el().key(key)
        .size(18.0, 18.0)
        .absolute(x, y)
        .a11y_hidden()
        .child(outer)
        .bind_path(move |_path, patch| {
            let live = drag_live.clone();
            *drag_live_slot.borrow_mut() = Some(live.clone());

            // WinUI's visual states are exclusive and animate the thumb's Scale
            // transform: 0.86 rest -> 1.167 hovered -> 0.71 pressed. One live
            // scale reproduces that; upward moves (hover in, release) run the
            // 250 ms enter curve and downward moves (press, hover out) the
            // 167 ms exit curve, matching ControlNormal/FastAnimationDuration.
            let scale = || live.scale.smooth_with(enter).rest_with(exit);
            let inner = if state == ControlState::Disabled {
                el().key(format!("{thumb_key}-inner"))
                    .size(12.0, 12.0)
                    .absolute(3.0, 3.0)
                    .radius(6.0)
                    .scale(1.167)
                    .live_fill(&live.fill)
                    .a11y_hidden()
            } else {
                el().key(format!("{thumb_key}-inner"))
                    .size(12.0, 12.0)
                    .absolute(3.0, 3.0)
                    .radius(6.0)
                    .live_scale(scale())
                    .live_fill(&live.fill)
                    .a11y_hidden()
            };

            // Frame captures of WinUI3NorthStar show no thumb value tooltip on
            // press or drag, so the thumb carries only the inner disc.
            patch.child(inner);
        })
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
        .key(winui_controls_core::shared::key_suffix(&self.key, "visual"))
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
        let track = metrics.slider_track_height;
        let (value_x, value_y, value_w, value_h) = match orientation {
            Orientation::Horizontal => (0.0, (visual_h - track) * 0.5, thumb_center, track),
            Orientation::Vertical => (
                (visual_w - track) * 0.5,
                thumb_center,
                track,
                (visual_h - thumb_center).max(0.0),
            ),
        };
        // WinUI's CommonStates group swaps AccentFillColorDefault -> Secondary on
        // pointer-over and -> Tertiary while pressed, for both the value fill and
        // the thumb disc, with a discrete (unanimated) color change. The same
        // live object is shared by the fill, the thumb discs and the drag/hover
        // handlers so every rebuild sees the current state.
        // The painted state colors come from `slider_value_state_colors`: in high contrast
        // they are the system Highlight/GrayText colors, not the generic accent tokens,
        // which resolve to the window color there and would erase the fill and thumb disc.
        let (c_rest, c_hover, c_pressed, c_disabled) = slider_value_state_colors(theme);
        let c_rest = if is_disabled(state) {
            c_disabled
        } else {
            c_rest
        };
        let drag_live = kept_slider_drag_live(
            &format!("{}::drag-live", self.key),
            match state {
                ControlState::Hover => c_hover,
                ControlState::Pressed => c_pressed,
                ControlState::Disabled => c_rest,
                ControlState::Rest => c_rest,
            },
            c_hover,
            c_pressed,
        );
        // The value fill is accent-colored and therefore swaps instantly in the
        // native template. Keep it as an interactive element rather than baking
        // only its rest color into the vector track canvas.
        let value_fill = apply_control_state_instant(
            el().key(winui_controls_core::shared::key_suffix(
                &self.key,
                "value-fill",
            )),
            state,
            c_rest,
            c_hover,
            c_pressed,
            c_disabled,
        )
        .absolute(value_x, value_y)
        .size(value_w, value_h)
        .radius(WinUiRadii::default().slider_track)
        .live_fill(&drag_live.fill)
        .a11y_hidden();
        let drag_live_slot: Rc<RefCell<Option<Rc<SliderDragLive>>>> = Rc::new(RefCell::new(None));
        let mut visual = visual
            .w(visual_w)
            .h(visual_h)
            .hit()
            .cursor(Cursor::Pointer)
            .hover_group()
            .child(value_fill)
            .child(slider_thumb(
                winui_controls_core::shared::key_suffix(&self.key, "thumb"),
                theme,
                orientation,
                thumb_center,
                match orientation {
                    Orientation::Horizontal => visual_h,
                    Orientation::Vertical => visual_w,
                },
                state,
                drag_live.clone(),
                drag_live_slot.clone(),
            ));
        if !disabled {
            let hover_live = drag_live.clone();
            visual = visual.on_hover_change_any(move |inside, tx| {
                hover_live.set_hovered(inside);
                tx.live_only();
            });
            if let Some(change) = self.on_change.clone() {
                visual = visual.on_drag(move |s: &mut S, d: &mut Drag, tx: &mut Tx| {
                    let live = drag_live_slot.borrow().clone();
                    if let Some(live) = live {
                        match d.phase {
                            rune::Phase::Down => live.press(),
                            rune::Phase::Move => live.drag(),
                            rune::Phase::Up => live.release(),
                        }
                    }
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
            .w(visual_w)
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
