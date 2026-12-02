//! WinUI 3 Dialogs & Flyouts (ContentDialog, Flyout, MenuFlyout, TeachingTip, Tooltip, Popup).
//!
//! The builders in this module have two complementary output modes:
//!
//! - `build_*` returns the surface/card itself for inline gallery and documentation previews.
//! - `mount` places the same surface in an [`winui_controls_core::OverlayLayer`], either anchored to a keyed
//!   trigger or centered/absolute as appropriate, with an optional light-dismiss layer.
//!
//! Geometry, colors, strokes, type, elevation, and entrance motion follow the Windows App SDK
//! 1.8 WinUI templates and the workspace's source-verified token crate.

use std::rc::Rc;

use rune::{Color, Cursor, El, Key, Mods, col, el};
use winui_tokens::{
    EdgeInsets, ElevationLevel, WinUiMetrics, WinUiRadii, WinUiTheme,
    accent_control_elevation_border, control_elevation_border,
};

use winui_controls_core::primitives::{
    apply_control_state_instant, apply_interactive_elevation_border,
};
use winui_controls_core::{
    ControlState, apply_control_state, apply_elevation_shadow, apply_focus_visual,
};

pub mod content_dialog;
pub mod flyout;
pub mod menu_flyout;
pub mod popup;
pub mod teaching_tip;
pub mod tooltip;

#[cfg(test)]
pub mod tests;

pub use content_dialog::{ContentDialog, ContentDialogBody, DefaultButton, DialogButtonLayout};
pub use flyout::Flyout;
pub use menu_flyout::{MenuFlyout, MenuFlyoutEntry};
pub use popup::{Popup, PopupPosition};
pub use teaching_tip::TeachingTip;
pub use tooltip::Tooltip;

/// Shared dialog/control callback. `Rc` lets a builder compose invocation and light-dismiss
/// behavior without requiring application closures to be cloneable or `Copy`.
pub type Action<S> = Rc<dyn Fn(&mut S)>;

pub(crate) fn action<S: 'static>(f: impl Fn(&mut S) + 'static) -> Action<S> {
    Rc::new(f)
}

/// Column-direction equivalent of `winui_controls_core::surface_flyout`.
///
/// Anchored-fit clamping can only shrink a vertical scroll viewport when the surface itself is a
/// vertical flex container. The primitive in `crate::primitives` is a plain row-direction box, so
/// dialogs compose the same WinUI material, stroke, elevation, and entrance chrome here instead.
/// Entrance motion is applied by callers because the WinUI flyout transition direction depends
/// on the placement side (`crate::menus::flyout_transition`).
pub(crate) fn surface_flyout_column(theme: &WinUiTheme) -> El {
    let radii = WinUiRadii::default();
    let high_contrast = theme.mode.is_high_contrast();
    let fill = if high_contrast {
        theme.colors.acrylic_default_fallback
    } else if theme.mode.is_dark() {
        theme.colors.acrylic_default_fallback.alpha(0.86)
    } else {
        theme.colors.acrylic_default_fallback.alpha(0.90)
    };

    let surface = col()
        .radius(radii.overlay)
        .fill(fill)
        .border(1.0, theme.colors.surface_stroke_flyout);
    let surface = if high_contrast {
        surface
    } else {
        surface.backdrop_blur(24.0)
    };
    apply_elevation_shadow(surface, theme, ElevationLevel::Flyout)
}

/// Lets a transient surface treat Escape as its light-dismiss request once the surface or one of
/// its descendants has focus. The surface stays out of the Tab order; inner controls remain the
/// keyboard destinations, while a click on unpadded chrome still gives Escape a receiver.
pub(crate) fn escape_dismiss<S: 'static>(element: El, on_dismiss: Option<Action<S>>) -> El {
    let Some(on_dismiss) = on_dismiss else {
        return element;
    };
    element.focusable(true).tab_index(-1).on_key(
        move |s: &mut S, ev: &rune::KeyEvent, tx: &mut rune::Tx| {
            if ev.key == Key::Escape && ev.mods == Mods::default() && !tx.key_repeat() {
                on_dismiss(s);
                true
            } else {
                false
            }
        },
    )
}

pub(crate) fn pad_insets(element: El, insets: EdgeInsets) -> El {
    element
        .pl(insets.left)
        .pt(insets.top)
        .pr(insets.right)
        .pb(insets.bottom)
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum ButtonVisual {
    Standard,
    Accent,
}

/// Pixel-faithful shared WinUI button chrome used by dialog bottom bars and teaching tips.
///
/// Dialog callers add their dialog-specific minimum/maximum widths and flex weights; the base
/// button itself has WinUI's 32 px height, `11,5,11,6` padding, 4 px radius, elevation border,
/// 83 ms-equivalent immediate hover/press replacement colors, and dual-stroke keyboard focus.
pub(crate) fn winui_button<S: 'static>(
    key: impl Into<String>,
    label: impl Into<String>,
    theme: &WinUiTheme,
    visual: ButtonVisual,
    on_press: Action<S>,
) -> El {
    let label = label.into();
    let colors = &theme.colors;
    let (rest, hover, pressed, ink, border) = match visual {
        ButtonVisual::Standard => (
            colors.control_fill_default,
            colors.control_fill_secondary,
            colors.control_fill_tertiary,
            colors.text_primary,
            control_elevation_border(theme.mode, colors),
        ),
        ButtonVisual::Accent => (
            colors.accent_fill_default,
            colors.accent_fill_secondary,
            colors.accent_fill_tertiary,
            colors.text_on_accent_primary,
            accent_control_elevation_border(theme.mode, colors),
        ),
    };

    let metrics = WinUiMetrics::default();
    let button = el()
        .key(key)
        .role("button")
        .label(label.clone())
        .focusable(true)
        .press_on_return()
        .hit()
        .cursor(Cursor::Pointer)
        .min_h(metrics.button_min_height)
        .center()
        .radius(4.0);
    let button = pad_insets(button, metrics.button_padding);
    let button = if visual == ButtonVisual::Accent {
        apply_control_state_instant(
            button,
            ControlState::Rest,
            rest,
            hover,
            pressed,
            colors.control_fill_disabled,
        )
    } else {
        apply_control_state(
            button,
            ControlState::Rest,
            rest,
            hover,
            pressed,
            colors.control_fill_disabled,
        )
    };
    let pressed_border = match visual {
        ButtonVisual::Standard => colors.control_stroke_default,
        ButtonVisual::Accent => Color::TRANSPARENT,
    };
    let button = apply_interactive_elevation_border(
        button,
        border,
        metrics.button_border_thickness,
        pressed_border,
    );
    let button = apply_focus_visual(button, theme, 4.0);

    button
        .on_press(move |s: &mut S| on_press(s))
        .child(winui_controls_core::winui_text(label, theme.typeface().body, ink).a11y_hidden())
}

/// Transparent non-modal light-dismiss layer used under flyouts, menus, tips, and popups.
///
/// It intentionally does not use the modal smoke color: WinUI light dismiss is visually
/// transparent. Rune's below-focus/hover behavior preserves normal pointer feedback underneath
/// while the layer still consumes the dismissal press.
pub(crate) fn light_dismiss_layer<S: 'static>(
    key: impl Into<String>,
    on_dismiss: Option<Action<S>>,
) -> El {
    let mut layer = el()
        .key(key)
        .absolute(0.0, 0.0)
        .w_full()
        .h_full()
        .fill(Color::TRANSPARENT)
        .hit()
        .press_focuses_below()
        .hover_passes_below()
        .wheel_dismiss_below(true)
        .a11y_hidden();
    if let Some(on_dismiss) = on_dismiss {
        layer = layer.on_press(move |s: &mut S| on_dismiss(s));
    }
    layer
}
