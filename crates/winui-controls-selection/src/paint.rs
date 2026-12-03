//! Vector paint helpers measured against native WinUI 3 selection controls.
//!
//! Vector paint helpers measured against native WinUI 3 selection controls.
//!
//! Small strokes and glyphs are painted as vector contours so fractional device-pixel
//! coverage stays smooth at scales such as 150%.

use rune::{Color, El, Path, Shape, canvas_with};

const BEZIER_KAPPA: f32 = 0.552_284_7;

/// Adds one rounded-rectangle contour to `path`, counter-clockwise from the top-left.
fn rounded_rect(path: Path, x: f32, y: f32, w: f32, h: f32, r: f32) -> Path {
    let r = r.min(w * 0.5).min(h * 0.5);
    let k = r * BEZIER_KAPPA;
    path.move_to([x + r, y])
        .line_to([x + w - r, y])
        .cubic_to([x + w - r + k, y], [x + w, y + r - k], [x + w, y + r])
        .line_to([x + w, y + h - r])
        .cubic_to(
            [x + w, y + h - r + k],
            [x + w - r + k, y + h],
            [x + w - r, y + h],
        )
        .line_to([x + r, y + h])
        .cubic_to([x + r - k, y + h], [x, y + h - r + k], [x, y + h - r])
        .line_to([x, y + r])
        .cubic_to([x, y + r - k], [x + r - k, y], [x + r, y])
        .close()
}

/// A stroke centred on a `box`-sized rounded rectangle, matching XAML
/// `Rectangle.Stroke` / `Border.BorderBrush`: half the `thickness` dips paint inside
/// the box over its fill, half paint outside over whatever is behind the control.
///
/// The returned element must be sized `box + thickness` and offset by `-thickness/2`
/// so its surface covers the stroke's outer half — Rune clips each element's paint
/// to its own bounds, so the ring cannot bleed past a same-sized host.
pub(crate) fn centered_stroke(thickness: f32, radius: f32, color: Color) -> El {
    canvas_with(move |size, _scale| {
        let half = thickness * 0.5;
        // The host box edge sits `half` inside this element's surface on every side.
        // Stroke that contour directly: the stroker centres the linewidth on it, which
        // keeps opposite edges phase-aligned instead of rasterizing two independent
        // inner/outer fills with different fractional coverage.
        let w = size[0] - thickness;
        let h = size[1] - thickness;
        let path = rounded_rect(Path::new(), half, half, w, h, radius);
        Shape::new().stroke_path(&path, thickness, rune::LineCap::Butt, color)
    })
    .a11y_hidden()
}

/// A circle/ellipse fill for small selection glyphs. The rounded-rectangle primitive uses
/// Rune's analytic edge coverage rather than triangulated contour filling, avoiding the
/// hard stepped edges that make the small radio dot read as flattened.
pub(crate) fn circle_fill(color: Color) -> El {
    canvas_with(move |size, _scale| {
        let radius = size[0].min(size[1]) * 0.5;
        Shape::new().rounded_rect([0.0, 0.0, size[0], size[1]], radius, color)
    })
    .a11y_hidden()
}

/// WinUI `CheckBox`'s checked glyph, measured from native frames: a ~1.4 dip stroke
/// polyline whose vertex sits low in the 20 dip box — roughly
/// (5.3, 10.7) → (8.0, 13.3) → (14.7, 7.3) — much wider and lower than the Lucide
/// check it replaces.
pub(crate) fn check_glyph(color: Color) -> El {
    canvas_with(move |size, _scale| {
        // Draw in the box's own coordinate space; `size` is the 20 x 20 box.
        let sx = size[0] / 20.0;
        let sy = size[1] / 20.0;
        let path = Path::new()
            .move_to([5.4 * sx, 11.0 * sy])
            .line_to([8.2 * sx, 14.0 * sy])
            .line_to([14.2 * sx, 7.6 * sy]);
        Shape::new().stroke_path(&path, 1.3 * sx.min(sy), rune::LineCap::Butt, color)
    })
    .a11y_hidden()
}

/// WinUI `CheckBox`'s indeterminate glyph: a small centred dash (~8 x 1.6 dip with
/// rounded ends) — not Lucide's Minus, whose square ends and heavier weight read
/// differently against the accent fill.
pub(crate) fn indeterminate_glyph(color: Color) -> El {
    canvas_with(move |size, _scale| {
        let w = 8.0_f32.min(size[0] * 0.5);
        let h = 1.6_f32.min(size[1] * 0.2);
        let x = (size[0] - w) * 0.5;
        let y = (size[1] - h) * 0.5;
        Shape::new().rounded_rect([x, y, w, h], h * 0.5, color)
    })
    .a11y_hidden()
}
