use crate::{
    ADD, CHECKMARK, CHEVRON_RIGHT, DISMISS, FluentIcon, INFO, IconPrimitive, SETTINGS, icon,
    path_icon,
};
use rune::shape::{Op, SvgPathSink, parse_svg_path};
use rune::{Color, FillRule, LineCap, Shape};
use std::collections::HashSet;

#[derive(Default)]
struct PathProbe {
    commands: usize,
    has_points: bool,
    min: [f32; 2],
    max: [f32; 2],
}

impl PathProbe {
    fn point(&mut self, p: [f32; 2]) {
        assert!(p[0].is_finite() && p[1].is_finite());
        if self.has_points {
            self.min[0] = self.min[0].min(p[0]);
            self.min[1] = self.min[1].min(p[1]);
            self.max[0] = self.max[0].max(p[0]);
            self.max[1] = self.max[1].max(p[1]);
        } else {
            self.has_points = true;
            self.min = p;
            self.max = p;
        }
    }
}

impl SvgPathSink for PathProbe {
    fn is_empty(&self) -> bool {
        self.commands == 0
    }

    fn move_to(&mut self, p: [f32; 2]) {
        self.commands += 1;
        self.point(p);
    }

    fn line_to(&mut self, p: [f32; 2]) {
        self.commands += 1;
        self.point(p);
    }

    fn quad_to(&mut self, c: [f32; 2], p: [f32; 2]) {
        self.commands += 1;
        self.point(c);
        self.point(p);
    }

    fn curve_to(&mut self, c1: [f32; 2], c2: [f32; 2], p: [f32; 2]) {
        self.commands += 1;
        self.point(c1);
        self.point(c2);
        self.point(p);
    }

    fn arc_to(
        &mut self,
        from: [f32; 2],
        rx: f32,
        ry: f32,
        angle: f32,
        _large: bool,
        _sweep: bool,
        to: [f32; 2],
    ) {
        assert!(rx.is_finite() && ry.is_finite() && angle.is_finite());
        self.commands += 1;
        self.point(from);
        self.point(to);
    }

    fn close(&mut self) {}
}

fn primitive_path(primitive: &IconPrimitive) -> (&'static str, bool) {
    match *primitive {
        IconPrimitive::Stroke { d, .. } => (d, true),
        IconPrimitive::Fill { d, .. } => (d, false),
    }
}

fn primitive_shape(primitive: &IconPrimitive, color: Color) -> Shape {
    match *primitive {
        IconPrimitive::Stroke { d, width, cap } => Shape::new().stroke_svg(d, width, cap, color),
        IconPrimitive::Fill { d, rule } => Shape::new().fill_svg_with(d, rule, color),
    }
}

#[test]
fn catalog_covers_winui_icon_surface() {
    assert!(FluentIcon::ALL.len() >= 100);
    for required in [
        FluentIcon::ChromeMinimize,
        FluentIcon::ChromeMaximize,
        FluentIcon::ChromeRestore,
        FluentIcon::ChromeClose,
        FluentIcon::GlobalNavButton,
        FluentIcon::Checkmark,
        FluentIcon::ChevronRight,
        FluentIcon::Settings,
        FluentIcon::Save,
        FluentIcon::Sunny,
        FluentIcon::QuietHours,
    ] {
        assert!(FluentIcon::ALL.contains(&required));
    }
}

#[test]
fn every_icon_has_a_valid_crisp_vector_spec() {
    let mut names = HashSet::new();
    for icon in FluentIcon::ALL {
        assert!(
            names.insert(icon.name()),
            "duplicate icon name {}",
            icon.name()
        );
        let spec = icon.spec();
        assert!(spec.view_box.is_finite() && spec.view_box >= 12.0 && spec.view_box <= 24.0);
        assert!(
            !spec.primitives.is_empty(),
            "{} has no primitives",
            icon.name()
        );

        for primitive in spec.primitives {
            let (d, stroked) = primitive_path(primitive);
            let mut probe = PathProbe::default();
            assert!(
                parse_svg_path(d, &mut probe).is_some(),
                "{} contains malformed path data: {d}",
                icon.name()
            );
            assert!(probe.commands > 0, "{} has an empty path", icon.name());
            assert!(probe.has_points, "{} has no coordinates", icon.name());
            let tolerance = 0.051;
            assert!(
                probe.min[0] >= -tolerance
                    && probe.min[1] >= -tolerance
                    && probe.max[0] <= spec.view_box + tolerance
                    && probe.max[1] <= spec.view_box + tolerance,
                "{} path bounds [{},{}]..[{},{}] escape view_box {} in {d}",
                icon.name(),
                probe.min[0],
                probe.min[1],
                probe.max[0],
                probe.max[1],
                spec.view_box
            );
            if stroked {
                let IconPrimitive::Stroke { width, .. } = *primitive else {
                    unreachable!()
                };
                assert!(width.is_finite() && width > 0.0 && width <= 1.5);
            }
            assert!(
                !primitive_shape(primitive, Color::WHITE).is_empty(),
                "{} primitive produces no drawable shape",
                icon.name()
            );
        }

        let shape = icon.shape(16.0, Color::WHITE);
        assert!(!shape.is_empty(), "{} produces an empty shape", icon.name());
        assert_eq!(shape.view_box, Some([spec.view_box, spec.view_box]));
        let _element = icon.el(16.0, Color::WHITE);
    }
}

#[test]
fn stroke_width_scales_with_requested_size() {
    let shape = FluentIcon::ChromeClose.shape(24.0, Color::WHITE);
    let widths = shape
        .ops
        .iter()
        .filter_map(|op| match op {
            Op::Stroke { width, .. } => Some(*width),
            _ => None,
        })
        .collect::<Vec<_>>();
    assert!(!widths.is_empty());
    assert!(widths.iter().all(|width| (*width - 1.5).abs() < 0.001));
}

#[test]
fn helpers_and_compatibility_aliases_remain_available() {
    assert_eq!(ADD, FluentIcon::Add);
    assert_eq!(CHECKMARK, FluentIcon::Checkmark);
    assert_eq!(CHEVRON_RIGHT, FluentIcon::ChevronRight);
    assert_eq!(DISMISS, FluentIcon::Dismiss);
    assert_eq!(INFO, FluentIcon::Info);
    assert_eq!(SETTINGS, FluentIcon::Settings);
    let _a = icon(FluentIcon::Info, 16.0, Color::WHITE);
    let _b = path_icon("M1 1 H9 V9 H1 Z", 10.0, 20.0, Color::WHITE, true);
    let _c = path_icon("M1 1 L9 9", 10.0, 20.0, Color::WHITE, false);
}

#[test]
fn fill_rules_and_line_caps_are_publicly_represented() {
    let spec = FluentIcon::ChromeMaximize.spec();
    assert!(spec.primitives.iter().any(|primitive| matches!(
        primitive,
        IconPrimitive::Fill {
            rule: FillRule::EvenOdd,
            ..
        }
    )));
    let spec = FluentIcon::ChromeClose.spec();
    assert!(spec.primitives.iter().any(|primitive| matches!(
        primitive,
        IconPrimitive::Stroke {
            cap: LineCap::Butt,
            ..
        }
    )));
    let restore = FluentIcon::ChromeRestore.spec();
    assert!(
        restore
            .primitives
            .iter()
            .any(|primitive| matches!(primitive, IconPrimitive::Stroke { .. }))
    );
    assert!(
        restore
            .primitives
            .iter()
            .any(|primitive| matches!(primitive, IconPrimitive::Fill { .. }))
    );
}
