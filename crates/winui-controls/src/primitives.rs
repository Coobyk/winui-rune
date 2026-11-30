//! Shared WinUI 3 visual primitives: focus visuals, elevation, surfaces, selection pills,
//! text, separators, forced control states, and modal scrims.

use std::rc::Rc;

use rune::{Anim, Color, El, Spring, TextStyle, Transition, el, text};
use winui_tokens::{
    ElevationBorder, ElevationLevel, WinUiElevation, WinUiMetrics, WinUiMotion, WinUiRadii,
    WinUiTheme,
};

use crate::ControlState;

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
pub(crate) fn control_micro_motion(el: El) -> El {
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
pub(crate) fn apply_control_state_instant(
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

/// Applies WinUI's keyboard focus visual to a focusable control.
///
/// The 2 px outer stroke uses Rune's focus ring. The 1 px inner stroke is applied through
/// `focus_border`, so bordered controls get the complete dual-stroke WinUI visual while keyboard
/// focused; borderless preview controls should use [`focus_visual_wrapper`].
pub fn apply_focus_visual(el: El, theme: &WinUiTheme, radius: f32) -> El {
    el.focus_ring(2.0, 1.0, theme.colors.focus_stroke_outer)
        .focus_ring_radius(radius + 3.0)
        .focus_border(theme.colors.focus_stroke_inner)
}

/// Wraps a control with an explicit dual-stroke focus indicator for previews, high-contrast
/// visual tests, or controls whose focus ring is rendered by a child rather than Rune's focused
/// control state.
///
/// The rings are out-of-flow and do not alter the child's layout. The outer stroke is 2 px and
/// the inner stroke is 1 px, matching WinUI's high-visibility keyboard focus visual.
pub fn focus_visual_wrapper(child: El, theme: &WinUiTheme, radius: f32, focused: bool) -> El {
    let mut wrapper = el().child(child);
    if focused {
        wrapper = wrapper
            .child(
                el().pin(Some(-3.0), Some(-3.0), Some(-3.0), Some(-3.0))
                    .radius(radius + 3.0)
                    .border(2.0, theme.colors.focus_stroke_outer)
                    .a11y_hidden(),
            )
            .child(
                el().pin(Some(-1.0), Some(-1.0), Some(-1.0), Some(-1.0))
                    .radius(radius + 1.0)
                    .border(1.0, theme.colors.focus_stroke_inner)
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
