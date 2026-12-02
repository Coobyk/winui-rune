#![forbid(unsafe_code)]
//! Crisp vector icons for WinUI 3-style controls.
//!
//! Icon geometry comes from two sources: the [`LucideIcon`] catalog, which embeds ISC-licensed
//! Lucide path data (https://lucide.dev), and a small set of bespoke [`FluentIcon`] specs for
//! filled carets, solid status badges, and fill-only glyphs that Lucide's stroke catalog does
//! not express. Icons scale through SVG-style view boxes while stroke widths stay in
//! device-independent points, with a small-size floor so hairlines do not dissolve at control
//! glyph sizes.

mod catalog;
mod lucide;

pub use catalog::FluentIcon;
pub use lucide::LucideIcon;

use rune::{Color, El, FillRule, LineCap, Shape, canvas};

/// One drawable primitive in an icon definition.
///
/// `Stroke` and `Fill` use the icon's primary color. `StrokeInner` and `FillInner` describe a
/// contrasting glyph layered over a primary badge shape; they are painted with the `inner` color
/// by [`FluentIcon::shape_two_tone`] and [`FluentIcon::el_two_tone`]. In the single-color
/// [`FluentIcon::shape`] representation, fill-based inner glyphs participate in an even-odd
/// knockout so badges remain readable without leaking the background as a separate transparent
/// overlay.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum IconPrimitive {
    /// An SVG path stroked in the icon's primary color.
    Stroke {
        /// SVG 2 path data in the icon's view-box coordinate system.
        d: &'static str,
        /// Stroke width in view-box units before conversion to points at the requested size.
        width: f32,
        /// Cap and joint treatment used for the stroke.
        cap: LineCap,
    },
    /// An SVG path filled in the icon's primary color.
    Fill {
        /// SVG 2 path data in the icon's view-box coordinate system.
        d: &'static str,
        /// Fill rule used to resolve compound or self-overlapping contours.
        rule: FillRule,
    },
    /// An SVG path stroked in a badge's contrasting inner-glyph color.
    StrokeInner {
        /// SVG 2 path data in the icon's view-box coordinate system.
        d: &'static str,
        /// Stroke width in view-box units before conversion to points at the requested size.
        width: f32,
        /// Cap and joint treatment used for the stroke.
        cap: LineCap,
    },
    /// An SVG path filled in a badge's contrasting inner-glyph color.
    FillInner {
        /// SVG 2 path data in the icon's view-box coordinate system.
        d: &'static str,
        /// Fill rule used to resolve compound or self-overlapping contours.
        rule: FillRule,
    },
}

impl IconPrimitive {
    /// Returns whether this primitive belongs to a badge's contrasting inner glyph.
    pub const fn is_inner_glyph(self) -> bool {
        matches!(self, Self::StrokeInner { .. } | Self::FillInner { .. })
    }

    const fn fill_path(self) -> Option<(&'static str, FillRule)> {
        match self {
            Self::Fill { d, rule } | Self::FillInner { d, rule } => Some((d, rule)),
            Self::Stroke { .. } | Self::StrokeInner { .. } => None,
        }
    }
}

/// Static vector geometry for one icon.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct IconSpec {
    /// Width and height of the square SVG-style view box used by all primitive coordinates.
    pub view_box: f32,
    /// Ordered drawing primitives. Later primitives paint over earlier primitives.
    pub primitives: &'static [IconPrimitive],
}

impl IconSpec {
    /// Builds the spec as a monochrome vector shape at `size` points square.
    ///
    /// Non-finite or non-positive sizes return an empty shape.
    pub fn shape(&self, size: f32, color: Color) -> Shape {
        shape_one_color(self, size, color)
    }

    /// Builds the spec as a two-tone vector shape at `size` points square.
    ///
    /// Primary strokes and fills use `primary`; `StrokeInner` and `FillInner` primitives use
    /// `inner`. Non-finite or non-positive sizes return an empty shape.
    pub fn shape_two_tone(&self, size: f32, primary: Color, inner: Color) -> Shape {
        if !valid_size(size) {
            return Shape::new();
        }
        let mut shape = Shape::new();
        for primitive in self.primitives {
            shape = push_two_tone_primitive(shape, *primitive, self, size, primary, inner);
        }
        finish_shape(shape, self)
    }

    /// Builds the spec as an accessibility-hidden canvas element at `size` points square.
    ///
    /// Non-finite or non-positive sizes are clamped to a zero-sized element.
    pub fn el(&self, size: f32, color: Color) -> El {
        let size = element_size(size);
        canvas(self.shape(size, color))
            .size(size, size)
            .a11y_hidden()
    }

    /// Builds the spec as a two-tone accessibility-hidden canvas element.
    ///
    /// Non-finite or non-positive sizes are clamped to a zero-sized element.
    pub fn el_two_tone(&self, size: f32, primary: Color, inner: Color) -> El {
        let size = element_size(size);
        canvas(self.shape_two_tone(size, primary, inner))
            .size(size, size)
            .a11y_hidden()
    }
}

fn valid_size(size: f32) -> bool {
    size.is_finite() && size > 0.0
}

fn element_size(size: f32) -> f32 {
    if valid_size(size) { size } else { 0.0 }
}

fn stroke_scale(size: f32, view_box: f32) -> f32 {
    if valid_size(size) && view_box.is_finite() && view_box > 0.0 {
        (size / view_box).max(0.0)
    } else {
        0.0
    }
}

fn scaled_stroke_width(width: f32, scale: f32, size: f32) -> f32 {
    let scaled = width * scale;
    if !scaled.is_finite() || scaled <= 0.0 {
        0.0
    } else if size >= 8.0 {
        // Shape stroke widths are specified in points rather than view-box units. Keep a
        // hairline visible at control sizes instead of allowing mathematically correct but
        // visually unstable sub-pixel widths such as 0.625 pt at a 10 px caption glyph.
        scaled.max(0.9)
    } else {
        scaled
    }
}

fn stroke_width(width: f32, spec: &IconSpec, size: f32) -> f32 {
    scaled_stroke_width(width, stroke_scale(size, spec.view_box), size)
}

fn push_primary_primitive(
    shape: Shape,
    primitive: IconPrimitive,
    spec: &IconSpec,
    size: f32,
    color: Color,
) -> Shape {
    match primitive {
        IconPrimitive::Stroke { d, width, cap } => {
            shape.stroke_svg(d, stroke_width(width, spec, size), cap, color)
        }
        IconPrimitive::Fill { d, rule } => shape.fill_svg_with(d, rule, color),
        IconPrimitive::StrokeInner { .. } | IconPrimitive::FillInner { .. } => shape,
    }
}

fn push_two_tone_primitive(
    shape: Shape,
    primitive: IconPrimitive,
    spec: &IconSpec,
    size: f32,
    primary: Color,
    inner: Color,
) -> Shape {
    match primitive {
        IconPrimitive::Stroke { d, width, cap } => {
            shape.stroke_svg(d, stroke_width(width, spec, size), cap, primary)
        }
        IconPrimitive::Fill { d, rule } => shape.fill_svg_with(d, rule, primary),
        IconPrimitive::StrokeInner { d, width, cap } => {
            shape.stroke_svg(d, stroke_width(width, spec, size), cap, inner)
        }
        IconPrimitive::FillInner { d, rule } => shape.fill_svg_with(d, rule, inner),
    }
}

fn finish_shape(mut shape: Shape, spec: &IconSpec) -> Shape {
    shape.view_box = (spec.view_box.is_finite() && spec.view_box > 0.0)
        .then_some([spec.view_box, spec.view_box]);
    shape
}

fn shape_one_color(spec: &IconSpec, size: f32, color: Color) -> Shape {
    if !valid_size(size) {
        return Shape::new();
    }

    let has_inner = spec.primitives.iter().any(|p| p.is_inner_glyph());
    if has_inner
        && spec
            .primitives
            .iter()
            .all(|p| matches!(p.fill_path(), Some((_, FillRule::NonZero))))
    {
        // Two-tone badge geometry is stored as separate primitives so callers can color the
        // inner glyph explicitly. For the monochrome form, concatenate those simple nonzero
        // contours and fill them as one even-odd compound: every overlap of the inner glyph
        // with the outer badge becomes a real knockout rather than a transparent paint pass.
        let mut combined = String::new();
        for primitive in spec.primitives {
            if let Some((d, _)) = primitive.fill_path() {
                if !combined.is_empty() {
                    combined.push(' ');
                }
                combined.push_str(d);
            }
        }
        return finish_shape(
            Shape::new().fill_svg_with(&combined, FillRule::EvenOdd, color),
            spec,
        );
    }

    let mut shape = Shape::new();
    for primitive in spec.primitives {
        shape = push_primary_primitive(shape, *primitive, spec, size, color);
    }
    finish_shape(shape, spec)
}

impl FluentIcon {
    /// Builds the icon as a monochrome vector shape at `size` points square.
    ///
    /// Non-finite or non-positive sizes return an empty shape. For two-tone badge icons this
    /// uses an even-odd knockout where the geometry allows it, so the inner glyph does not
    /// accidentally reveal a tinted control background.
    pub fn shape(self, size: f32, color: Color) -> Shape {
        self.spec().shape(size, color)
    }

    /// Builds a two-tone vector shape at `size` points square.
    ///
    /// Primary strokes and fills use `primary`; `StrokeInner` and `FillInner` primitives use
    /// `inner`. This is the intended representation for WinUI `InfoBar` and status badges: a
    /// solid severity-colored circle with a fully opaque contrasting glyph. Non-finite or
    /// non-positive sizes return an empty shape.
    pub fn shape_two_tone(self, size: f32, primary: Color, inner: Color) -> Shape {
        self.spec().shape_two_tone(size, primary, inner)
    }

    /// Builds the icon as an accessibility-hidden canvas element at `size` points square.
    ///
    /// Non-finite or non-positive sizes are clamped to a zero-sized element.
    pub fn el(self, size: f32, color: Color) -> El {
        self.spec().el(size, color)
    }

    /// Builds a two-tone icon as an accessibility-hidden canvas element at `size` points square.
    ///
    /// Non-finite or non-positive sizes are clamped to a zero-sized element.
    pub fn el_two_tone(self, size: f32, primary: Color, inner: Color) -> El {
        self.spec().el_two_tone(size, primary, inner)
    }
}

/// Creates a monochrome icon element.
///
/// This is a convenience free-function form of [`FluentIcon::el`].
pub fn icon(icon: FluentIcon, size: f32, color: Color) -> El {
    icon.el(size, color)
}

/// Creates a two-tone status badge icon element.
///
/// `fill` paints the solid badge body and `inner` paints its opaque contrasting glyph. Invalid
/// sizes are clamped to zero in the same way as [`FluentIcon::el_two_tone`].
pub fn badge_icon(icon: FluentIcon, size: f32, fill: Color, inner: Color) -> El {
    icon.el_two_tone(size, fill, inner)
}

/// Creates an icon element directly from SVG path data.
///
/// When `filled` is false the path is stroked with a one-view-box-unit nominal width, scaled to
/// the requested output size with the same small-size hairline floor used by catalog icons.
/// Invalid sizes or view boxes produce an empty zero-sized element rather than propagating
/// non-finite geometry.
pub fn path_icon(d: &str, view_box: f32, size: f32, color: Color, filled: bool) -> El {
    let valid = valid_size(size) && view_box.is_finite() && view_box > 0.0;
    let element_extent = if valid { size } else { 0.0 };
    let shape = if !valid {
        Shape::new()
    } else if filled {
        Shape::new().fill_svg(d, color).view_box(view_box, view_box)
    } else {
        let width = scaled_stroke_width(1.0, stroke_scale(size, view_box), size);
        Shape::new()
            .stroke_svg(d, width, LineCap::Round, color)
            .view_box(view_box, view_box)
    };
    canvas(shape)
        .size(element_extent, element_extent)
        .a11y_hidden()
}

/// Compatibility alias for [`FluentIcon::Add`].
pub const ADD: FluentIcon = FluentIcon::Add;
/// Compatibility alias for [`FluentIcon::Checkmark`].
pub const CHECKMARK: FluentIcon = FluentIcon::Checkmark;
/// Compatibility alias for [`FluentIcon::ChevronRight`].
pub const CHEVRON_RIGHT: FluentIcon = FluentIcon::ChevronRight;
/// Compatibility alias for [`FluentIcon::Dismiss`].
pub const DISMISS: FluentIcon = FluentIcon::Dismiss;
/// Compatibility alias for [`FluentIcon::Info`].
pub const INFO: FluentIcon = FluentIcon::Info;
/// Compatibility alias for [`FluentIcon::Settings`].
pub const SETTINGS: FluentIcon = FluentIcon::Settings;

#[cfg(test)]
mod tests;
