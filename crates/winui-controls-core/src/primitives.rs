//! Shared WinUI 3 visual primitives: focus visuals, elevation, surfaces, selection pills,
//! text, separators, forced control states, and modal scrims.

use std::cell::{Cell, RefCell};
use std::collections::HashMap;
use std::rc::Rc;

use rune::{
    Anim, Color, Drag, El, Path, Shape, Side, Spring, TextStyle, Transition, Tx, canvas_with, el,
    text,
};
use winui_tokens::{
    ElevationBorder, ElevationLevel, WinUiElevation, WinUiMetrics, WinUiMotion, WinUiRadii,
    WinUiTheme,
};

use crate::ControlState;

/// Shared live fill state for controls whose visible interaction surface is a child of the
/// element that captures the press. Rune's declarative `hover_fill`/`press_fill` tracks activate
/// on the capturing element itself, so putting them on an inset fill child leaves hover working
/// but press inert. WinUI instead applies the control's visual state no matter where inside the
/// control the pointer presses. This small latest-wins binding is driven by the capturing host's
/// hover and drag phase events and repaints the child without rebuilding the view.
pub struct InteractionFill {
    value: rune::Live<Color>,
    rest: Color,
    hover: Color,
    pressed: Color,
    inside: Cell<bool>,
    pressing: Cell<bool>,
}

impl InteractionFill {
    fn new(rest: Color, hover: Color, pressed: Color) -> Self {
        Self {
            value: rune::Live::new(rest),
            rest,
            hover,
            pressed,
            inside: Cell::new(false),
            pressing: Cell::new(false),
        }
    }

    fn publish(&self) {
        let inside = self.inside.get();
        let color = if self.pressing.get() {
            if inside { self.pressed } else { self.rest }
        } else if inside {
            self.hover
        } else {
            self.rest
        };
        self.value.set(color);
    }

    fn hover(&self, inside: bool) {
        self.inside.set(inside);
        self.publish();
    }

    fn drag(&self, d: &Drag) {
        match d.phase {
            rune::Phase::Down => {
                self.pressing.set(true);
                self.inside.set(true);
            }
            rune::Phase::Move => {
                self.inside
                    .set(d.x >= 0.0 && d.y >= 0.0 && d.x <= d.w && d.y <= d.h);
            }
            rune::Phase::Up => {
                self.pressing.set(false);
                self.inside
                    .set(d.x >= 0.0 && d.y >= 0.0 && d.x <= d.w && d.y <= d.h);
            }
        }
        self.publish();
    }
}

fn interaction_fingerprint(rest: Color, hover: Color, pressed: Color) -> u128 {
    let mut out = 0u128;
    for (shift, color) in [(0u32, rest), (32, hover), (64, pressed)] {
        let bits = color.r.to_bits() as u128
            ^ ((color.g.to_bits() as u128) << 8)
            ^ ((color.b.to_bits() as u128) << 16)
            ^ ((color.a.to_bits() as u128) << 24);
        out ^= bits.rotate_left(shift);
    }
    out
}

thread_local! {
    static INTERACTION_FILLS: RefCell<HashMap<(u64, String), Rc<InteractionFill>>> =
        RefCell::new(HashMap::new());
}

/// Returns the stable live interaction state for one control/state/color triple.
pub fn interaction_fill(
    key: &str,
    rest: Color,
    hover: Color,
    pressed: Color,
) -> Rc<InteractionFill> {
    let fingerprint = interaction_fingerprint(rest, hover, pressed);
    let id = (
        rune::current_runtime_id(),
        format!("{key}-interaction-{fingerprint:025x}"),
    );
    INTERACTION_FILLS.with(|controls| {
        let mut controls = controls.borrow_mut();
        if controls.len() >= 512 && !controls.contains_key(&id) {
            controls.retain(|_, control| Rc::strong_count(control) > 1);
            if controls.len() >= 512 {
                controls.clear();
            }
        }
        controls
            .entry(id)
            .or_insert_with(|| Rc::new(InteractionFill::new(rest, hover, pressed)))
            .clone()
    })
}

/// Binds the interaction fill to a child visual. Neutral WinUI brushes use the same 83 ms
/// control micro-transition as `apply_control_state`; accent brushes pass `instant` because the
/// native template re-tints one shared brush with no brush transition.
pub fn bind_interaction_fill(child: El, interaction: &Rc<InteractionFill>, instant: bool) -> El {
    if instant {
        child.fill(interaction.rest).live_fill(&interaction.value)
    } else {
        let fast = Spring::new(WinUiMotion::ULTRA_FAST_SECS, 0.0);
        child
            .fill(interaction.rest)
            .live_fill(interaction.value.smooth_with(fast).rest_with(fast))
    }
}

/// Wires the host that actually captures pointer input to the child fill binding.
pub fn wire_interaction_fill<S: 'static>(host: El, interaction: Rc<InteractionFill>) -> El {
    let hover_interaction = interaction.clone();
    host.on_hover_change(move |_: &mut S, inside, tx: &mut Tx| {
        tx.live_only();
        hover_interaction.hover(inside);
    })
    .on_drag(move |_: &mut S, d: &mut Drag, tx: &mut Tx| {
        tx.live_only();
        interaction.drag(d);
    })
}

/// Chooses the effective fill for a control state without baking in a control-specific palette.
pub fn control_state_fill(
    state: ControlState,
    rest: Color,
    hover: Color,
    pressed: Color,
    disabled: Color,
) -> Color {
    match state {
        ControlState::Rest => rest,
        ControlState::Hover => hover,
        ControlState::Pressed => pressed,
        ControlState::Disabled => disabled,
    }
}

/// WinUI's 83 ms critically damped hover/press micro-interaction curves.
pub fn control_micro_motion(el: El) -> El {
    let fast = Spring::new(WinUiMotion::ULTRA_FAST_SECS, 0.0);
    el.hover_motion(fast, fast).press_motion(fast, fast)
}

/// Applies WinUI's shared interaction-state model to an element.
///
/// `Rest` wires Rune's native `.hover_fill` and `.press_fill`; the forced states paint a
/// static fill for previews. `Disabled` also updates accessibility and removes keyboard focus.
pub fn apply_control_state(
    el: El,
    state: ControlState,
    rest: Color,
    hover: Color,
    pressed: Color,
    disabled: Color,
) -> El {
    apply_control_state_impl(el, state, rest, hover, pressed, disabled, true)
}

/// Interaction-state model without the 83 ms brush transition: hover/press fills snap.
///
/// Frame-captured against native WinUI 3, accent-colored states change instantly because
/// they re-tint one shared accent brush's opacity rather than swapping brush resources, so
/// no `BrushTransition` runs. Neutral control fills swap brush resources and keep the 83 ms
/// transition through [`apply_control_state`].
pub fn apply_control_state_instant(
    el: El,
    state: ControlState,
    rest: Color,
    hover: Color,
    pressed: Color,
    disabled: Color,
) -> El {
    apply_control_state_impl(el, state, rest, hover, pressed, disabled, false)
}

fn apply_control_state_impl(
    el: El,
    state: ControlState,
    rest: Color,
    hover: Color,
    pressed: Color,
    disabled: Color,
    animated: bool,
) -> El {
    match state {
        ControlState::Rest => {
            let el = el.fill(rest).hover_fill(hover).press_fill(pressed);
            if animated {
                control_micro_motion(el)
            } else {
                // Rune's unset-motion fallback is a 100 ms spring, not a snap: accent
                // states must override it with the zero-time curve explicitly.
                el.hover_motion(Anim::INSTANT, Anim::INSTANT)
                    .press_motion(Anim::INSTANT, Anim::INSTANT)
            }
        }
        ControlState::Hover => el.fill(hover),
        ControlState::Pressed => el.fill(pressed),
        ControlState::Disabled => el.fill(disabled).disabled(true).focusable(false),
    }
}

/// WinUI system focus-visual stroke metrics.
///
/// With `UseSystemFocusVisuals` (the default for Fluent controls) Windows draws the keyboard
/// focus rectangle itself: a [`FOCUS_VISUAL_PRIMARY_THICKNESS`]-wide primary stroke forming the
/// outer band and a [`FOCUS_VISUAL_SECONDARY_THICKNESS`]-wide secondary stroke against the
/// control's edge, inside the band that `FocusVisualMargin` expands beyond the control's border
/// box. Colors come from `FocusStrokeColorOuter`/`FocusStrokeColorInner` (see
/// [`WinUiTheme::colors`]).
pub const FOCUS_VISUAL_PRIMARY_THICKNESS: f32 = 2.0;
pub const FOCUS_VISUAL_SECONDARY_THICKNESS: f32 = 1.0;
/// The `FocusVisualMargin` magnitude most WinUI controls use (`-3` in XAML): the whole
/// two-stroke band sits this far outside the control's border box.
pub const FOCUS_VISUAL_MARGIN: f32 = 3.0;

/// The secondary (inner) stroke of WinUI's keyboard focus visual as a pinned overlay child.
///
/// WinUI draws the focus rectangle outside the control bounds: the primary stroke forms the
/// outer band and this 1 px secondary stroke sits against the control's edge. The element
/// carries a transparent 1 px border so [`El::focus_border`] can swap in the secondary colour
/// only while keyboard focus is on it or an ancestor-or-self — the same gate as
/// [`El::focus_ring`], so pointer focus never paints it. It is out of flow, unhittable and
/// hidden from assistive technology; add it as the last child of the element that owns the
/// focus visual so it paints above the control's content.
///
/// `margin` is the outward distance of the outer stroke's edge (the `FocusVisualMargin`
/// magnitude, e.g. [`FOCUS_VISUAL_MARGIN`]); the secondary stroke lands one primary thickness
/// inside it. `radius` is the control's corner radius; the stroke's corners stay concentric.
pub fn focus_visual_secondary_stroke(theme: &WinUiTheme, radius: f32, margin: f32) -> El {
    let inset = (margin - FOCUS_VISUAL_PRIMARY_THICKNESS).max(0.0);
    el().pin(Some(-inset), Some(-inset), Some(-inset), Some(-inset))
        .radius(radius + inset)
        .border(FOCUS_VISUAL_SECONDARY_THICKNESS, Color::TRANSPARENT)
        .focus_border(theme.colors.focus_stroke_inner)
        .a11y_hidden()
}

/// Applies WinUI's keyboard focus visual to a focusable control.
///
/// The outer 2 px primary stroke uses Rune's `focus_ring` with the default
/// [`FOCUS_VISUAL_MARGIN`] band; the inner 1 px secondary stroke is a pinned overlay child
/// driven by `focus_border`, so both strokes appear only for keyboard focus. `radius` is the
/// control's corner radius.
///
/// Per-side `FocusVisualMargin` values (e.g. CheckBox's `-7,-3,-7,-3`) are not expressible
/// through Rune's uniform ring offset; use [`focus_visual_wrapper_margin`] for those. Controls
/// whose focused element is a descendant rather than the element this is applied to should
/// apply it to that descendant (or a non-focusable visual parent of it) instead.
pub fn apply_focus_visual(el: El, theme: &WinUiTheme, radius: f32) -> El {
    apply_focus_visual_margin(el, theme, radius, FOCUS_VISUAL_MARGIN)
}

/// [`apply_focus_visual`] with an explicit `FocusVisualMargin` magnitude: the outward
/// distance in points from the control's border box to the outer edge of the primary stroke.
pub fn apply_focus_visual_margin(el: El, theme: &WinUiTheme, radius: f32, margin: f32) -> El {
    let margin = margin.max(0.0);
    el.focus_ring(
        FOCUS_VISUAL_PRIMARY_THICKNESS,
        margin - FOCUS_VISUAL_PRIMARY_THICKNESS,
        theme.colors.focus_stroke_outer,
    )
    .focus_ring_radius(radius + margin)
    .child(focus_visual_secondary_stroke(theme, radius, margin))
}

/// Wraps a control with an explicit dual-stroke focus indicator for previews, high-contrast
/// visual tests, or controls whose focus ring is rendered by a child rather than Rune's focused
/// control state.
///
/// The rings are out-of-flow and do not alter the child's layout. The outer stroke is 2 px and
/// the inner stroke is 1 px, matching WinUI's high-visibility keyboard focus visual.
pub fn focus_visual_wrapper(child: El, theme: &WinUiTheme, radius: f32, focused: bool) -> El {
    focus_visual_wrapper_margin(child, theme, radius, FOCUS_VISUAL_MARGIN, focused)
}

/// [`focus_visual_wrapper`] with an explicit `FocusVisualMargin` magnitude.
///
/// Unlike [`apply_focus_visual_margin`] the strokes are painted unconditionally while
/// `focused` is true — this is a static preview aid, not wired to Rune's focus state.
pub fn focus_visual_wrapper_margin(
    child: El,
    theme: &WinUiTheme,
    radius: f32,
    margin: f32,
    focused: bool,
) -> El {
    let margin = margin.max(0.0);
    let inset = (margin - FOCUS_VISUAL_PRIMARY_THICKNESS).max(0.0);
    let mut wrapper = el().child(child);
    if focused {
        wrapper = wrapper
            .child(
                el().pin(Some(-margin), Some(-margin), Some(-margin), Some(-margin))
                    .radius(radius + margin)
                    .border(
                        FOCUS_VISUAL_PRIMARY_THICKNESS,
                        theme.colors.focus_stroke_outer,
                    )
                    .a11y_hidden(),
            )
            .child(
                el().pin(Some(-inset), Some(-inset), Some(-inset), Some(-inset))
                    .radius(radius + inset)
                    .border(
                        FOCUS_VISUAL_SECONDARY_THICKNESS,
                        theme.colors.focus_stroke_inner,
                    )
                    .a11y_hidden(),
            );
    }
    wrapper
}

/// Applies a WinUI elevation contour. High-contrast and other solid borders use a uniform
/// stroke; normal Fluent controls use the vertical two-stop gradient.
pub fn apply_elevation_border(el: El, border: ElevationBorder, width: f32) -> El {
    if border.top == border.bottom {
        el.border(width, border.top)
    } else {
        el.border_gradient(width, border.top, border.bottom)
    }
}

/// Interpolates two stroke colors the way XAML's `LinearGradientBrush` blends its stops:
/// per channel in sRGB-encoded space, alpha linearly. `Color` stores linear-light channels,
/// so the mix decodes to sRGB first and re-encodes back to linear.
fn mix_stroke_srgb(first: Color, last: Color, t: f32) -> Color {
    fn enc(c: f32) -> f32 {
        let c = c.clamp(0.0, 1.0);
        if c <= 0.003_130_8 {
            c * 12.92
        } else {
            1.055 * c.powf(1.0 / 2.4) - 0.055
        }
    }
    fn dec(c: f32) -> f32 {
        let c = c.clamp(0.0, 1.0);
        if c <= 0.040_45 {
            c / 12.92
        } else {
            ((c + 0.055) / 1.055).powf(2.4)
        }
    }
    let lerp = |a: f32, b: f32| a + (b - a) * t;
    Color {
        r: dec(lerp(enc(first.r), enc(last.r))),
        g: dec(lerp(enc(first.g), enc(last.g))),
        b: dec(lerp(enc(first.b), enc(last.b))),
        a: lerp(first.a, last.a),
    }
}

/// Adds one rounded-rectangle contour to `path`. Cubic quarter-circle corners use the
/// standard Bézier circle constant; the compound fill flattens them through Rune's `Path`.
fn rounded_rect_subpath(path: Path, x: f32, y: f32, w: f32, h: f32, radius: f32) -> Path {
    let r = radius.max(0.0).min(w * 0.5).min(h * 0.5);
    if r <= 0.0 {
        return path
            .move_to([x, y])
            .line_to([x + w, y])
            .line_to([x + w, y + h])
            .line_to([x, y + h])
            .close();
    }
    let c = r * 0.552_284_75;
    path.move_to([x + r, y])
        .line_to([x + w - r, y])
        .cubic_to([x + w - r + c, y], [x + w, y + r - c], [x + w, y + r])
        .line_to([x + w, y + h - r])
        .cubic_to(
            [x + w, y + h - r + c],
            [x + w - r + c, y + h],
            [x + w - r, y + h],
        )
        .line_to([x + r, y + h])
        .cubic_to([x + r - c, y + h], [x, y + h - r + c], [x, y + h - r])
        .line_to([x, y + r])
        .cubic_to([x, y + r - c], [x + r - c, y], [x + r, y])
        .close()
}

/// A vector stroke centred on a rounded rectangle's edge, as XAML draws `Rectangle.Stroke`.
///
/// Rune's element borders are CSS-like inset borders whose widths snap to whole device pixels.
/// That is right for XAML `BorderThickness`, but not for the vector `Rectangle` primitives used
/// by CheckBox, RadioButton, and ToggleSwitch: those strokes are centred on the geometry edge
/// and keep fractional device-pixel coverage at scales such as 150%. This overlay strokes the
/// host-edge contour directly. It is pinned half a stroke outside its host, so the host's own
/// fill can end exactly at the geometry edge while the stroke composites half over the outside
/// surface and half over that fill.
pub fn centered_rounded_stroke_overlay(thickness: f32, radius: f32, color: Color) -> El {
    let half = thickness * 0.5;
    canvas_with(move |size, _scale| {
        // Stroke the host-edge contour directly. The stroker centres the linewidth on
        // that contour, keeping opposite edges phase-aligned at fractional scales;
        // filling separate inner/outer subpaths can rasterize them asymmetrically.
        let path = rounded_rect_subpath(
            Path::new(),
            half,
            half,
            size[0] - thickness,
            size[1] - thickness,
            radius,
        );
        Shape::new().stroke_path(&path, thickness, rune::LineCap::Butt, color)
    })
    .pin(Some(-half), Some(-half), Some(-half), Some(-half))
    .a11y_hidden()
}

/// The effective per-zone colors of WinUI's absolute 3 px elevation ramp.
///
/// `ControlElevationBorderBrush` is a `LinearGradientBrush` with `MappingMode="Absolute"`,
/// `StartPoint="0,0"`, `EndPoint="0,3"`: gradient stop offset 0.33 is the rim color, offset
/// 1.0 the body color. Absolute offsets mean the ramp completes 3 px below the rim no matter
/// how tall the control is: the rim's first pixel row shows the flat rim color (offsets below
/// 0.33 clamp to the first stop), the next two rows blend toward the body color, and
/// everything 3 px or further from the rim is the flat body color. The returned tuple is
/// `(rim_flat, blend_near, blend_far, body)` covering vertical pixel rows `[0,1)`, `[1,2)`,
/// `[2,3)` and `[3,..)` of the control measured from the rim end.
pub fn elevation_ramp_stops(rim: Color, body: Color) -> (Color, Color, Color, Color) {
    // Blend fraction of the absolute ramp at band centre `y` pixels from the rim:
    // `offset = y / 3`, then the XAML interpolation between stops at 0.33 and 1.0.
    let fraction = |y: f32| ((y / 3.0 - 0.33) / 0.67).clamp(0.0, 1.0);
    (
        rim,
        mix_stroke_srgb(rim, body, fraction(1.5)),
        mix_stroke_srgb(rim, body, fraction(2.5)),
        body,
    )
}

/// One horizontal band of an elevation ring: a hard-clipped strip holding a correctly curved
/// ring segment. The strip pins horizontally to the control's edges and vertically between
/// `strip_top` and `strip_bottom` (a free edge plus `strip_height` fixes the band's height).
/// Inside it the ring child pins vertically between `ring_top` and `ring_bottom` — negative
/// insets reach past the strip onto the control's own edges, so pinning both stretches the
/// ring exactly over the control without knowing its height; a free bottom edge plus
/// `ring_height` anchors the ring's own top corners where only those are visible. `corners`
/// selects which ring corners are rounded. `open_side`, when set, leaves that side of the
/// ring unstoked: the blend bands use it to keep their inner border from leaking a sliver of
/// blend color into the adjacent flat rim stroke (translucent strokes would composite twice
/// there). The strip's rectangular clip hides the rest of the ring, including its far
/// horizontal edge.
#[allow(clippy::too_many_arguments)]
fn elevation_band(
    width: f32,
    _radius: f32,
    color: Color,
    press_color: Option<Color>,
    strip_top: Option<f32>,
    strip_bottom: Option<f32>,
    strip_height: Option<f32>,
    ring_top: Option<f32>,
    ring_bottom: Option<f32>,
    corners: [f32; 4],
    open_side: Option<Side>,
) -> El {
    let mut ring = el()
        .pin(Some(0.0), ring_top, Some(0.0), ring_bottom)
        .corners(corners)
        .a11y_hidden();
    ring = match open_side {
        Some(side) => {
            let mut widths = [width; 4];
            widths[match side {
                Side::Top => 0,
                Side::Right => 1,
                Side::Bottom => 2,
                Side::Left => 3,
            }] = 0.0;
            ring.border_sides(widths, color)
        }
        None => ring.border(width, color),
    };
    if ring_top.is_none() || ring_bottom.is_none() {
        ring = ring.h(8.0);
    }
    if let Some(press) = press_color {
        ring = ring.press_border(press);
    }
    let mut strip = el().pin(Some(0.0), strip_top, Some(0.0), strip_bottom);
    if let Some(height) = strip_height {
        strip = strip.h(height);
    }
    strip.clip_rounded(0.0).a11y_hidden().child(ring)
}

/// Paints WinUI's absolute 3 px elevation border ring into `host` as out-of-flow children.
///
/// Unlike a CSS border (and Rune's own `.border`), a WinUI control border does not composite
/// over the control's fill: the fill is inset inside the ring and the ring composites directly
/// over whatever is behind the control. `host` must therefore carry no fill of its own; the
/// inset fill is the caller's separate child. `rim` is the offset-0.33 stop color and `body`
/// the offset-1.0 stop color. With `inverted` (the XAML `ScaleY=-1` brushes: light-theme
/// control borders and accent borders in both themes) the ramp is anchored at the control's
/// bottom edge instead of its top.
///
/// `press_color`, when set, flattens every band to one pressed stroke while pressed, matching
/// WinUI's pressed-state contour drop.
pub fn apply_elevation_ring(
    host: El,
    rim: Color,
    body: Color,
    width: f32,
    radius: f32,
    inverted: bool,
    press_color: Option<Color>,
) -> El {
    let (rim_flat, near, far, flat_body) = elevation_ramp_stops(rim, body);
    if rim == body {
        // Uniform stroke: one plain full ring, no band structure.
        let mut ring = el()
            .pin(Some(0.0), Some(0.0), Some(0.0), Some(0.0))
            .corners([radius; 4])
            .border(width, rim)
            .a11y_hidden();
        if let Some(press) = press_color {
            ring = ring.press_border(press);
        }
        return host.child(ring);
    }
    let rounded_top = [radius, radius, 0.0, 0.0];
    let rounded_bottom = [0.0, 0.0, radius, radius];
    if inverted {
        // Ramp anchored at the bottom edge: bands measured upward from the bottom.
        host
            // Body ring over the whole control, visible above the bottom 3 px.
            .child(elevation_band(
                width,
                radius,
                flat_body,
                press_color,
                Some(0.0),
                Some(3.0),
                None,
                Some(0.0),
                Some(-3.0),
                [radius; 4],
                None,
            ))
            // Blend bands climbing toward the rim: rows [H-3,H-2) and [H-2,H-1).
            .child(elevation_band(
                width,
                radius,
                far,
                press_color,
                None,
                Some(2.0),
                Some(1.0),
                None,
                Some(-2.0),
                rounded_bottom,
                None,
            ))
            // The near band's bottom border would otherwise sliver blend color into
            // the flat rim stroke along the bottom edge; leave that side open.
            .child(elevation_band(
                width,
                radius,
                near,
                press_color,
                None,
                Some(1.0),
                Some(1.0),
                None,
                Some(-1.0),
                rounded_bottom,
                Some(Side::Bottom),
            ))
            // Flat rim row [H-width,H): the rim stop clamps for the whole visible
            // stroke, so the rim band spans the full border width, not just 1 dip.
            .child(elevation_band(
                width,
                radius,
                rim_flat,
                press_color,
                None,
                Some(0.0),
                Some(width),
                None,
                Some(0.0),
                rounded_bottom,
                None,
            ))
    } else {
        host
            // Body ring over the whole control, visible below y=3.
            .child(elevation_band(
                width,
                radius,
                flat_body,
                press_color,
                Some(3.0),
                Some(0.0),
                None,
                Some(-3.0),
                Some(0.0),
                [radius; 4],
                None,
            ))
            // Blend bands rows [2,3) and [1,2).
            .child(elevation_band(
                width,
                radius,
                far,
                press_color,
                Some(2.0),
                None,
                Some(1.0),
                Some(-2.0),
                None,
                rounded_top,
                None,
            ))
            // The near band's top border would otherwise sliver blend color into
            // the flat rim stroke along the top edge; leave that side open.
            .child(elevation_band(
                width,
                radius,
                near,
                press_color,
                Some(1.0),
                None,
                Some(1.0),
                Some(-1.0),
                None,
                rounded_top,
                Some(Side::Top),
            ))
            // Flat rim row [0,width): the rim stop clamps for the whole visible
            // stroke, so the rim band spans the full border width, not just 1 dip.
            .child(elevation_band(
                width,
                radius,
                rim_flat,
                press_color,
                Some(0.0),
                None,
                Some(width),
                Some(0.0),
                None,
                rounded_top,
                None,
            ))
    }
}

/// Logical width supplied to Rune's device-pixel-snapping border rasterizer for a
/// one-dip XAML elevation stroke.
///
/// Rune floors border widths to whole device pixels. Four-thirds dip makes the one-dip
/// stroke rasterize as two device pixels at 150% scale; at the common 100-200% scales the
/// resulting device widths are the same as rounding the semantic one-dip stroke to the
/// nearest device pixel.
pub const ELEVATION_RING_WIDTH: f32 = 4.0 / 3.0;

/// Logical inset for a fill inside [`ELEVATION_RING_WIDTH`].
///
/// This intentionally remains the semantic one-dip inset rather than the four-thirds input
/// width. Rune independently rounds box edges to the nearest device pixel while flooring the
/// ring width. At 100%, 125%, 150% and 200% a one-dip inset and the floored four-thirds ring
/// both land on the same whole-device-pixel inner edge (1, 1, 2 and 2 px respectively).
/// Using four-thirds here instead made the fill edge round beyond the ring at 125% and 200%,
/// leaving a one-device-pixel background seam.
pub const ELEVATION_FILL_INSET: f32 = 1.0;

/// The inset fill child pairing for [`apply_elevation_ring`]: pinned inside the ring by the
/// border width with the ring's inner corner radius, so the fill never runs under the ring.
pub fn elevation_inset_fill(fill_child: El, width: f32, radius: f32) -> El {
    fill_child
        .pin(Some(width), Some(width), Some(width), Some(width))
        .corners([(radius - width).max(0.0); 4])
}

/// Applies an elevation contour and flattens it to `pressed_border` while pressed.
///
/// WinUI drops the raised gradient contour during press: neutral controls use a flat
/// control stroke, while accent controls use a transparent border. The replacement follows
/// the same 83 ms press curve as the pressed fill when [`apply_control_state`] wired it.
pub fn apply_interactive_elevation_border(
    el: El,
    border: ElevationBorder,
    width: f32,
    pressed_border: Color,
) -> El {
    apply_elevation_border(el, border, width).press_border(pressed_border)
}

/// Applies the two-part Fluent elevation shadow for `level`.
///
/// High contrast intentionally renders no shadow because Windows communicates edges with solid
/// strokes there.
pub fn apply_elevation_shadow(el: El, theme: &WinUiTheme, level: ElevationLevel) -> El {
    if theme.mode.is_high_contrast() {
        return el;
    }
    let shadow = WinUiElevation::new(theme.mode).shadow(level);
    el.box_shadow(shadow.directional).box_shadow(shadow.ambient)
}

/// Standard WinUI card surface: card fill, 1 px card stroke, and an 8 px radius.
pub fn surface_card(theme: &WinUiTheme) -> El {
    let radii = WinUiRadii::default();
    el().radius(radii.card)
        .fill(theme.colors.card_bg_default)
        .border(1.0, theme.colors.card_stroke_default)
}

/// Standard WinUI content layer: layer fill, 1 px card stroke, and an 8 px radius.
pub fn surface_layer(theme: &WinUiTheme) -> El {
    let radii = WinUiRadii::default();
    el().radius(radii.card)
        .fill(theme.colors.layer_fill_default)
        .border(1.0, theme.colors.card_stroke_default)
}

/// Standard WinUI flyout surface: opaque frosted acrylic (or its high-contrast fallback),
/// backdrop blur, flyout stroke, overlay radius, flyout elevation, and a scale-plus-fade
/// entrance.
///
/// The elevation-bearing element intentionally has no clip: clipping it would cut off the
/// outer 32 px Fluent flyout shadow. Rune's rounded fill and border already follow the overlay
/// radius without one.
pub fn surface_flyout(theme: &WinUiTheme) -> El {
    let radii = WinUiRadii::default();
    let high_contrast = theme.mode.is_high_contrast();
    let fill = if high_contrast {
        theme.colors.acrylic_default_fallback
    } else if theme.mode.is_dark() {
        theme.colors.acrylic_default_fallback.alpha(0.86)
    } else {
        theme.colors.acrylic_default_fallback.alpha(0.90)
    };

    let surface = el()
        .radius(radii.overlay)
        .fill(fill)
        .border(1.0, theme.colors.surface_stroke_flyout)
        .transition(Transition::opacity().combined(Transition::scale(0.96)));
    let surface = if high_contrast {
        surface
    } else {
        surface.backdrop_blur(24.0)
    };
    apply_elevation_shadow(surface, theme, ElevationLevel::Flyout)
}

/// Full-window light-dismiss smoke layer for modal content.
///
/// This is deliberately only a visual backdrop and press target: it is not the modal scope.
/// Putting `.modal` on the scrim makes dialogs painted as later siblings inaccessible because
/// they are outside the scrim's modal subtree. Use [`modal_host`] when a dialog needs modal
/// input trapping, Escape dismissal, and light-dismiss behavior.
pub fn modal_scrim<S: 'static>(theme: &WinUiTheme, on_dismiss: impl Fn(&mut S) + 'static) -> El {
    el().role("none")
        .absolute(0.0, 0.0)
        .w_full()
        .h_full()
        .fill(theme.colors.smoke_fill_default)
        .hit()
        .a11y_hidden()
        .on_press(on_dismiss)
}

/// Full-screen modal host containing both the smoke scrim and a centered dialog.
///
/// The dialog itself carries Rune's `.modal` scope, so controls inside it remain reachable while
/// presses outside it are light-dismissed when `light_dismiss` is true. Escape requests dismissal
/// through the same callback. The returned element is meant to be mounted as one overlay above
/// the window content.
pub fn modal_host<S: 'static>(
    key: impl Into<String>,
    theme: &WinUiTheme,
    dialog: El,
    light_dismiss: bool,
    on_dismiss: impl Fn(&mut S) + 'static,
) -> El {
    let key = key.into();
    let scrim_key = format!("{key}-scrim");
    let center_key = format!("{key}-center-host");
    let dismiss = Rc::new(on_dismiss);
    let scrim_dismiss = Rc::clone(&dismiss);
    let modal_dismiss = Rc::clone(&dismiss);

    el().key(key)
        .absolute(0.0, 0.0)
        .w_full()
        .h_full()
        .child(
            modal_scrim(theme, move |s: &mut S| {
                if light_dismiss {
                    scrim_dismiss(s);
                }
            })
            .key(scrim_key),
        )
        .child(
            el().key(center_key)
                .pin(Some(0.0), Some(0.0), Some(0.0), Some(0.0))
                .center()
                .child(dialog.modal(light_dismiss, move |s: &mut S| modal_dismiss(s))),
        )
}

/// The signature vertical WinUI navigation selection indicator: 3 x 16 px, rounded to 2 px.
///
/// Passing `matched_id` opts into Rune's shared-element flight and WinUI's asymmetric
/// navigation-indicator lead/trail springs, producing the stretching pill glide when selection
/// moves between items.
pub fn selection_pill_vertical(theme: &WinUiTheme, matched_id: Option<&str>) -> El {
    selection_pill_vertical_with_radius(
        theme,
        WinUiMetrics::default().nav_selection_pill_radius,
        matched_id,
    )
}

/// [`selection_pill_vertical`] with a caller-selected corner radius. NavigationView uses the
/// standard 2 px pill radius; popup list selections can pass WinUI's smaller 1.5 px radius.
pub fn selection_pill_vertical_with_radius(
    theme: &WinUiTheme,
    radius: f32,
    matched_id: Option<&str>,
) -> El {
    let metrics = WinUiMetrics::default();
    let pill = el()
        .size(
            metrics.nav_selection_pill_width,
            metrics.nav_selection_pill_height,
        )
        .radius(radius)
        .fill(theme.colors.accent_fill_default)
        .a11y_hidden();
    if let Some(id) = matched_id {
        pill.matched(id).lead(
            WinUiMotion::navigation_indicator_lead(),
            WinUiMotion::navigation_indicator_trail(),
        )
    } else {
        pill
    }
}

/// Horizontal selection indicator used by top navigation, SelectorBar, and Pivot-style controls.
pub fn selection_pill_horizontal(theme: &WinUiTheme, width: f32, matched_id: Option<&str>) -> El {
    let pill = el()
        .size(width, 3.0)
        .radius(1.5)
        .fill(theme.colors.accent_fill_default)
        .a11y_hidden();
    if let Some(id) = matched_id {
        pill.matched(id).lead(
            WinUiMotion::navigation_indicator_lead(),
            WinUiMotion::navigation_indicator_trail(),
        )
    } else {
        pill
    }
}

/// Creates text with an explicit WinUI type style and semantic color.
pub fn winui_text(content: impl Into<String>, style: TextStyle, color: Color) -> El {
    text(content).font(style).color(color)
}

/// One-pixel horizontal separator spanning the available width.
pub fn divider_h(theme: &WinUiTheme) -> El {
    el().h(1.0)
        .w_full()
        .fill(theme.colors.divider_stroke_default)
        .a11y_hidden()
}

/// One-pixel vertical separator spanning the available height.
pub fn divider_v(theme: &WinUiTheme) -> El {
    el().w(1.0)
        .h_full()
        .fill(theme.colors.divider_stroke_default)
        .a11y_hidden()
}
