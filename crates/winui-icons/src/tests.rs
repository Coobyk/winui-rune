use crate::{
    ADD, CHECKMARK, CHEVRON_RIGHT, DISMISS, FluentIcon, INFO, IconPrimitive, SETTINGS, badge_icon,
    icon, path_icon,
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

    fn width(&self) -> f32 {
        self.max[0] - self.min[0]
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
        IconPrimitive::Stroke { d, .. } | IconPrimitive::StrokeInner { d, .. } => (d, true),
        IconPrimitive::Fill { d, .. } | IconPrimitive::FillInner { d, .. } => (d, false),
    }
}

fn primitive_shape(primitive: &IconPrimitive, color: Color) -> Shape {
    match *primitive {
        IconPrimitive::Stroke { d, width, cap } | IconPrimitive::StrokeInner { d, width, cap } => {
            Shape::new().stroke_svg(d, width, cap, color)
        }
        IconPrimitive::Fill { d, rule } | IconPrimitive::FillInner { d, rule } => {
            Shape::new().fill_svg_with(d, rule, color)
        }
    }
}

fn probe_path(d: &str) -> PathProbe {
    let mut probe = PathProbe::default();
    assert!(
        parse_svg_path(d, &mut probe).is_some(),
        "malformed path: {d}"
    );
    probe
}

fn shape_bounds(shape: &Shape) -> Option<([f32; 2], [f32; 2])> {
    let mut min = [f32::INFINITY; 2];
    let mut max = [f32::NEG_INFINITY; 2];
    let mut any = false;
    let mut point = |p: [f32; 2]| {
        any = true;
        min[0] = min[0].min(p[0]);
        min[1] = min[1].min(p[1]);
        max[0] = max[0].max(p[0]);
        max[1] = max[1].max(p[1]);
    };
    for op in &shape.ops {
        match op {
            Op::Stroke { points, .. } | Op::Fill { points, .. } | Op::Tris { points, .. } => {
                for p in points {
                    point(*p);
                }
            }
            Op::FillCompound { contours, .. } => {
                for contour in contours {
                    for p in contour {
                        point(*p);
                    }
                }
            }
            Op::FillArea { .. } => {}
            Op::Rect { rect, .. } => {
                point([rect[0], rect[1]]);
                point([rect[0] + rect[2], rect[1] + rect[3]]);
            }
        }
    }
    any.then_some((min, max))
}

fn stroke_widths(shape: &Shape) -> Vec<f32> {
    shape
        .ops
        .iter()
        .filter_map(|op| match op {
            Op::Stroke { width, .. } => Some(*width),
            _ => None,
        })
        .collect()
}

fn op_uses_color(op: &Op, color: Color) -> bool {
    match op {
        Op::Stroke { color: c, .. }
        | Op::Fill { color: c, .. }
        | Op::FillCompound { color: c, .. }
        | Op::FillArea { color: c, .. }
        | Op::Rect { color: c, .. } => *c == color,
        Op::Tris { colors, .. } => colors.contains(&color),
    }
}

#[test]
fn catalog_covers_winui_icon_surface() {
    assert!(FluentIcon::ALL.len() >= 110);
    for required in [
        FluentIcon::ChromeMinimize,
        FluentIcon::ChromeMaximize,
        FluentIcon::ChromeRestore,
        FluentIcon::ChromeClose,
        FluentIcon::GlobalNavButton,
        FluentIcon::Checkmark,
        FluentIcon::IndeterminateDash,
        FluentIcon::ChevronRight,
        FluentIcon::ChevronUpMed,
        FluentIcon::ChevronDownMed,
        FluentIcon::ChevronLeftMed,
        FluentIcon::ChevronRightMed,
        FluentIcon::Settings,
        FluentIcon::Save,
        FluentIcon::Sunny,
        FluentIcon::QuietHours,
        FluentIcon::ScrollUp,
        FluentIcon::ScrollDown,
        FluentIcon::CalendarWeek,
        FluentIcon::PinOff,
        FluentIcon::DragHandle,
        FluentIcon::Library,
        FluentIcon::Favorite,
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
        assert!(spec.view_box.is_finite() && spec.view_box >= 10.0 && spec.view_box <= 24.0);
        assert!(
            !spec.primitives.is_empty(),
            "{} has no primitives",
            icon.name()
        );

        for primitive in spec.primitives {
            let (d, stroked) = primitive_path(primitive);
            let probe = probe_path(d);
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
                let width = match *primitive {
                    IconPrimitive::Stroke { width, .. }
                    | IconPrimitive::StrokeInner { width, .. } => width,
                    _ => unreachable!(),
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
fn two_tone_status_badges_have_outer_fill_and_inner_glyph() {
    for icon in [
        FluentIcon::InfoSolid,
        FluentIcon::CompletedSolid,
        FluentIcon::WarningSolid,
        FluentIcon::ErrorBadgeSolid,
        FluentIcon::StatusCircleWarningSolid,
    ] {
        let spec = icon.spec();
        assert!(
            matches!(spec.primitives.first(), Some(IconPrimitive::Fill { .. })),
            "{} does not start with the solid outer circle",
            icon.name()
        );
        assert!(
            spec.primitives.iter().any(|p| p.is_inner_glyph()),
            "{} has no inner glyph primitive",
            icon.name()
        );

        let two_tone = icon.shape_two_tone(16.0, Color::WHITE, Color::BLACK);
        assert!(
            two_tone
                .ops
                .iter()
                .any(|op| op_uses_color(op, Color::WHITE))
        );
        assert!(
            two_tone
                .ops
                .iter()
                .any(|op| op_uses_color(op, Color::BLACK))
        );
        assert_eq!(two_tone.view_box, Some([16.0, 16.0]));

        let mono = icon.shape(16.0, Color::WHITE);
        assert_eq!(
            mono.ops.len(),
            1,
            "{} monochrome badge is not one compound fill",
            icon.name()
        );
        assert!(
            mono.ops.iter().any(|op| matches!(
                op,
                Op::FillCompound {
                    rule: FillRule::EvenOdd,
                    ..
                }
            )),
            "{} monochrome form does not use a knockout compound fill",
            icon.name()
        );

        let _badge = badge_icon(icon, 16.0, Color::WHITE, Color::BLACK);
        let _element = icon.el_two_tone(16.0, Color::WHITE, Color::BLACK);
    }
}

#[test]
fn caption_icons_fill_native_ten_point_viewbox_crispily() {
    for icon in [
        FluentIcon::ChromeMinimize,
        FluentIcon::ChromeMaximize,
        FluentIcon::ChromeRestore,
        FluentIcon::ChromeClose,
    ] {
        let spec = icon.spec();
        assert_eq!(
            spec.view_box,
            10.0,
            "{} must use the 10pt caption grid",
            icon.name()
        );
        let shape = icon.shape(10.0, Color::WHITE);
        let widths = stroke_widths(&shape);
        assert!(!widths.is_empty(), "{} has no strokes", icon.name());
        assert!(
            widths.iter().all(|width| *width >= 0.95),
            "{} stroke widths below 0.95pt at 10px: {widths:?}",
            icon.name()
        );
        let (min, max) = shape_bounds(&shape).expect("caption geometry bounds");
        let x_span = max[0] - min[0];
        let y_span = max[1] - min[1];
        assert!(
            x_span.max(y_span) >= 8.0,
            "{} spans only {x_span} x {y_span} of a 10pt viewbox",
            icon.name()
        );
    }
}

#[test]
fn checkbox_glyphs_have_winui_optical_bounds_at_twelve_points() {
    let check = FluentIcon::Checkmark.spec();
    assert_eq!(check.view_box, 12.0);
    let IconPrimitive::Stroke { d, width, .. } = check.primitives[0] else {
        panic!("Checkmark must be a crisp stroke")
    };
    assert!((width - 1.5).abs() < 0.001);
    let check_probe = probe_path(d);
    assert!(
        check_probe.width() + width >= 10.0 && check_probe.width() + width <= 11.0,
        "Checkmark optical width {} is outside 10..=11px",
        check_probe.width() + width
    );

    let dash = FluentIcon::IndeterminateDash.spec();
    assert_eq!(dash.view_box, 12.0);
    let IconPrimitive::Stroke { d, width, .. } = dash.primitives[0] else {
        panic!("IndeterminateDash must be a crisp stroke")
    };
    assert!((width - 1.5).abs() < 0.001);
    let dash_probe = probe_path(d);
    assert!(
        dash_probe.width() + width >= 8.5 && dash_probe.width() + width <= 9.5,
        "IndeterminateDash optical width {} is outside 8.5..=9.5px",
        dash_probe.width() + width
    );

    for icon in [FluentIcon::Checkmark, FluentIcon::IndeterminateDash] {
        let widths = stroke_widths(&icon.shape(12.0, Color::WHITE));
        assert!(widths.iter().all(|width| (*width - 1.5).abs() < 0.001));
    }
}

#[test]
fn medium_chevrons_exist_and_are_distinct_from_regular_chevrons() {
    for icon in [
        FluentIcon::ChevronUpMed,
        FluentIcon::ChevronDownMed,
        FluentIcon::ChevronLeftMed,
        FluentIcon::ChevronRightMed,
    ] {
        assert!(FluentIcon::ALL.contains(&icon));
        assert!(matches!(
            icon.spec().primitives,
            [IconPrimitive::Stroke { .. }]
        ));
    }
    assert_ne!(
        FluentIcon::ChevronRightMed.spec().primitives,
        FluentIcon::ChevronRight.spec().primitives
    );
    assert_ne!(
        FluentIcon::ChevronDownMed.spec().primitives,
        FluentIcon::ChevronDown.spec().primitives
    );
}

#[test]
fn small_chevrons_are_not_tiny_slivers() {
    for icon in [FluentIcon::ChevronUpSmall, FluentIcon::ChevronDownSmall] {
        let IconPrimitive::Stroke { d, width, .. } = icon.spec().primitives[0] else {
            panic!("small chevron must be stroked")
        };
        let probe = probe_path(d);
        assert!(
            probe.width() >= 10.0,
            "{} width {}",
            icon.name(),
            probe.width()
        );
        assert!(width >= 1.25, "{} stroke width {width}", icon.name());
    }
}

#[test]
fn wifi_has_base_dot_and_three_signal_arcs() {
    let spec = FluentIcon::Wifi.spec();
    let fills = spec
        .primitives
        .iter()
        .filter(|p| matches!(p, IconPrimitive::Fill { .. }))
        .count();
    let strokes = spec
        .primitives
        .iter()
        .filter(|p| matches!(p, IconPrimitive::Stroke { .. }))
        .count();
    assert_eq!(fills, 1, "Wifi should have one base dot");
    assert_eq!(strokes, 3, "Wifi should have three concentric arcs");
    assert!(spec.primitives.len() >= 4);
    let arcs = spec
        .primitives
        .iter()
        .filter(|p| matches!(p, IconPrimitive::Stroke { d, .. } if d.contains('A')))
        .count();
    assert_eq!(arcs, 3, "Wifi strokes must be arc geometry");
}

#[test]
fn stroke_width_scales_with_requested_size_and_keeps_hairlines_visible() {
    let shape = FluentIcon::ChromeClose.shape(24.0, Color::WHITE);
    let widths = stroke_widths(&shape);
    assert!(!widths.is_empty());
    assert!(widths.iter().all(|width| (*width - 2.4).abs() < 0.001));

    let small = FluentIcon::ChromeClose.shape(8.0, Color::WHITE);
    assert!(
        stroke_widths(&small).iter().all(|width| *width >= 0.9),
        "small caption hairline was not clamped"
    );
}

#[test]
fn invalid_sizes_are_sanitized_without_panicking() {
    for size in [0.0, -5.0, f32::NAN, f32::INFINITY, f32::NEG_INFINITY] {
        assert!(FluentIcon::Info.shape(size, Color::WHITE).is_empty());
        assert!(
            FluentIcon::InfoSolid
                .shape_two_tone(size, Color::WHITE, Color::BLACK)
                .is_empty()
        );
        let _a = FluentIcon::Info.el(size, Color::WHITE);
        let _b = FluentIcon::InfoSolid.el_two_tone(size, Color::WHITE, Color::BLACK);
        let _c = badge_icon(FluentIcon::InfoSolid, size, Color::WHITE, Color::BLACK);
        let _d = path_icon("M1 1 L9 9", 10.0, size, Color::WHITE, false);
    }
    let _invalid_view_box = path_icon("M1 1 L9 9", f32::NAN, 16.0, Color::WHITE, false);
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
fn stroke_line_caps_are_publicly_represented() {
    for icon in [
        FluentIcon::ChromeMinimize,
        FluentIcon::ChromeMaximize,
        FluentIcon::ChromeRestore,
        FluentIcon::ChromeClose,
    ] {
        assert!(icon.spec().primitives.iter().any(|primitive| matches!(
            primitive,
            IconPrimitive::Stroke {
                cap: LineCap::Butt,
                ..
            }
        )));
    }
}

#[test]
fn navigation_and_menu_are_distinct_glyphs() {
    assert_ne!(
        FluentIcon::Navigation.spec().primitives,
        FluentIcon::Menu.spec().primitives
    );
}
