#![forbid(unsafe_code)]

mod catalog;

pub use catalog::FluentIcon;

use rune::{Color, El, FillRule, LineCap, Shape, canvas};

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum IconPrimitive {
    Stroke {
        d: &'static str,
        width: f32,
        cap: LineCap,
    },
    Fill {
        d: &'static str,
        rule: FillRule,
    },
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct IconSpec {
    pub view_box: f32,
    pub primitives: &'static [IconPrimitive],
}

impl FluentIcon {
    pub fn shape(self, size: f32, color: Color) -> Shape {
        let spec = self.spec();
        let stroke_scale = if size.is_finite() && spec.view_box > 0.0 {
            (size / spec.view_box).max(0.0)
        } else {
            1.0
        };
        let mut shape = Shape::new();
        for primitive in spec.primitives {
            shape = match *primitive {
                IconPrimitive::Stroke { d, width, cap } => {
                    shape.stroke_svg(d, width * stroke_scale, cap, color)
                }
                IconPrimitive::Fill { d, rule } => shape.fill_svg_with(d, rule, color),
            };
        }
        shape.view_box(spec.view_box, spec.view_box)
    }

    pub fn el(self, size: f32, color: Color) -> El {
        canvas(self.shape(size, color))
            .size(size, size)
            .a11y_hidden()
    }
}

pub fn icon(icon: FluentIcon, size: f32, color: Color) -> El {
    icon.el(size, color)
}

pub fn path_icon(d: &str, view_box: f32, size: f32, color: Color, filled: bool) -> El {
    let stroke_scale = if size.is_finite() && view_box > 0.0 {
        (size / view_box).max(0.0)
    } else {
        1.0
    };
    let shape = if filled {
        Shape::new().fill_svg(d, color)
    } else {
        Shape::new().stroke_svg(d, stroke_scale, LineCap::Round, color)
    }
    .view_box(view_box, view_box);
    canvas(shape).size(size, size).a11y_hidden()
}

pub const ADD: FluentIcon = FluentIcon::Add;
pub const CHECKMARK: FluentIcon = FluentIcon::Checkmark;
pub const CHEVRON_RIGHT: FluentIcon = FluentIcon::ChevronRight;
pub const DISMISS: FluentIcon = FluentIcon::Dismiss;
pub const INFO: FluentIcon = FluentIcon::Info;
pub const SETTINGS: FluentIcon = FluentIcon::Settings;

#[cfg(test)]
mod tests;
