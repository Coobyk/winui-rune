//! Caret ink and the blinking caret overlay for textual input controls.

use rune::{Color, Cx, Cycle, El, TextEdit, el};
use winui_tokens::{WinUiTheme, color};

/// WinUI's caret blink: roughly 530 ms drawn, 530 ms hidden per cycle.
const CARET_BLINK_PERIOD: f32 = 1.06;
const CARET_BLINK_STOPS: &[(f32, f32)] = &[(0.0, 1.0), (0.5, 1.0), (0.5, 0.0), (1.0, 0.0)];

/// The ink WinUI's text caret lands on.
///
/// Native text controls draw the caret with `DestinationInvert`, inverting whatever
/// pixel sits under it — over the focused input fill that reads as a dimmed ink
/// (near `#DDDDDD` on the dark theme, near-black on light), not the text colour.
/// Rune's caret takes one flat colour, so this approximates the invert of the
/// focused input fill composited over the window base colour. It is an
/// approximation: the true invert follows the pixels actually under the caret,
/// which vary with the page behind the control and with glyphs the caret crosses.
pub fn caret_ink(theme: &WinUiTheme) -> Color {
    let fill = color::source_over(
        theme.colors.control_fill_input_active,
        theme.colors.control_fill_default,
    );
    let under = color::source_over(fill, theme.colors.solid_bg_base);
    let [r, g, b, _] = color::channels8(under);
    color::argb8(255, 255 - r, 255 - g, 255 - b)
}

/// A blinking caret overlay for the focused field inside the control keyed `key`,
/// positioned from [`Cx::caret`]. Returns `None` while that field is unfocused or
/// `edit` — the [`TextEdit`] the control edits — has a non-empty selection, since
/// a range hides the caret, as native does.
///
/// Mount the result above the window content (an [`winui_controls_core::OverlayLayer`]
/// under `winui_root`, say) and hide the built-in caret on the control with
/// `.external_caret(true)`. The rect is in window points, so the overlay must sit
/// under a full-window, unpadded ancestor to line up. The blink is a [`Cycle`]
/// opacity loop, so it keeps animating without view rebuilds; under reduced
/// motion the caret holds solid, as native does.
pub fn blinking_caret<S>(cx: &Cx<S>, key: &str, edit: &TextEdit, theme: &WinUiTheme) -> Option<El> {
    let rect = cx.caret(key)?;
    let (anchor, head) = edit.range();
    if anchor != head {
        return None;
    }
    Some(
        el().key(format!("{key}-caret"))
            .absolute(rect[0], rect[1])
            .size(rect[2], rect[3])
            .fill(caret_ink(theme))
            .cycle(Cycle {
                period: CARET_BLINK_PERIOD,
                phase: 0.0,
                stops: CARET_BLINK_STOPS,
                still: 1.0,
                fps: Cycle::DISPLAY_RATE,
            })
            .a11y_hidden(),
    )
}
