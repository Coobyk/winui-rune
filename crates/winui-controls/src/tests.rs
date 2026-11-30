use rune::{Color, Cx, El, Env, Runtime, col, el, row, text};
use winui_icons::FluentIcon;
use winui_tokens::{
    BackdropMaterial, ElevationLevel, HighContrastScheme, ThemeMode, WinUiTheme,
    accent_control_elevation_border, control_elevation_border,
};

use crate::*;

fn rect<S>(rt: &Runtime<S>, key: &str) -> [f32; 4] {
    rt.presented(key)
        .unwrap_or_else(|| panic!("missing {key}"))
        .0
}

fn assert_rect(actual: [f32; 4], expected: [f32; 4]) {
    for i in 0..4 {
        assert!(
            (actual[i] - expected[i]).abs() < 0.01,
            "rect {actual:?} != {expected:?} at {i}"
        );
    }
}

fn click<S>(rt: &mut Runtime<S>, key: &str) {
    let r = rect(rt, key);
    let (x, y) = (r[0] + r[2] * 0.5, r[1] + r[3] * 0.5);
    rt.pointer_down(x, y);
    rt.pointer_up(x, y);
    rt.frame(1.0 / 60.0);
}

#[test]
fn overlay_layer_preserves_order_and_winui_root_mounts_overlays() {
    let mut layer = OverlayLayer::new();
    assert!(layer.is_empty());
    layer
        .push(el().key("first").size(8.0, 8.0).absolute(10.0, 10.0))
        .push(el().key("second").size(8.0, 8.0).absolute(30.0, 10.0));
    assert_eq!(layer.len(), 2);
    assert!(!layer.is_empty());

    fn view(_: &(), _: &mut Cx<()>) -> El {
        let theme = WinUiTheme::dark();
        let mut layer = OverlayLayer::new();
        layer.push(el().key("overlay").size(20.0, 10.0).absolute(40.0, 30.0));
        winui_root(&theme, el().key("base"), layer)
    }

    let mut rt = Runtime::new((), view, (200.0, 100.0), Env::new(true, 1.0));
    rt.frame(0.0);
    assert_rect(rect(&rt, "winui-root"), [0.0, 0.0, 200.0, 100.0]);
    assert_rect(rect(&rt, "base"), [0.0, 0.0, 200.0, 100.0]);
    assert_rect(rect(&rt, "overlay"), [40.0, 30.0, 20.0, 10.0]);

    let items = layer.into_vec();
    assert_eq!(items.len(), 2);
    assert_eq!(items[0].key_ref(), Some("first"));
    assert_eq!(items[1].key_ref(), Some("second"));
}

#[test]
fn core_enums_and_icon_sources_construct_accessible_elements() {
    assert_eq!(ControlState::default(), ControlState::Rest);
    assert_eq!(Orientation::default(), Orientation::Horizontal);
    assert_eq!(Severity::default(), Severity::Informational);

    let theme = WinUiTheme::dark();
    let color = theme.colors.text_primary;
    let path = IconSource::Path {
        d: "M2 2 L14 14 M14 2 L2 14",
        view_box: 16.0,
        filled: false,
    };
    let sources = [
        IconSource::Fluent(FluentIcon::Checkmark),
        IconSource::Glyph('✓'),
        path,
    ];

    fn view(_: &(), _: &mut Cx<()>) -> El {
        let c = WinUiTheme::dark().colors.text_primary;
        col().child(
            row()
                .child(
                    IconSource::Fluent(FluentIcon::Checkmark)
                        .el(16.0, c)
                        .key("fluent"),
                )
                .child(IconSource::Glyph('✓').el(16.0, c).key("glyph"))
                .child(
                    IconSource::Path {
                        d: "M2 2 L14 14 M14 2 L2 14",
                        view_box: 16.0,
                        filled: false,
                    }
                    .el(16.0, c)
                    .key("path"),
                ),
        )
    }
    let mut rt = Runtime::new((), view, (100.0, 40.0), Env::new(true, 1.0));
    rt.frame(0.0);
    assert_rect(rect(&rt, "fluent"), [0.0, 0.0, 16.0, 16.0]);
    assert_eq!(rect(&rt, "path")[2..], [16.0, 16.0]);

    for source in sources {
        let _ = source.el(20.0, color);
    }
}

#[test]
fn selection_pills_have_exact_winui_geometry_and_matched_variants_build() {
    fn view(_: &(), _: &mut Cx<()>) -> El {
        let theme = WinUiTheme::dark();
        col().child(
            row()
                .child(selection_pill_vertical(&theme, None).key("vertical"))
                .child(selection_pill_horizontal(&theme, 24.0, None).key("horizontal")),
        )
    }
    let mut rt = Runtime::new((), view, (100.0, 40.0), Env::new(true, 1.0));
    rt.frame(0.0);
    assert_eq!(rect(&rt, "vertical")[2..], [3.0, 16.0]);
    assert_eq!(rect(&rt, "horizontal")[2..], [24.0, 3.0]);

    let theme = WinUiTheme::dark();
    let _ = selection_pill_vertical(&theme, Some("shared-pill"));
    let _ = selection_pill_horizontal(&theme, 18.0, Some("shared-pill"));
}

#[test]
fn surfaces_elevation_focus_text_and_dividers_construct_and_layout() {
    fn view(_: &(), _: &mut Cx<()>) -> El {
        let theme = WinUiTheme::dark();
        let card = surface_card(&theme).key("card").size(80.0, 40.0);
        let layer = surface_layer(&theme).key("layer").size(80.0, 40.0);
        let flyout = surface_flyout(&theme).key("flyout").size(80.0, 40.0);
        let border = control_elevation_border(ThemeMode::Dark, &theme.colors);
        let elevated = apply_elevation_shadow(
            apply_elevation_border(el().key("elevated").size(30.0, 20.0), border, 1.0),
            &theme,
            ElevationLevel::Card,
        );
        let accent_border = accent_control_elevation_border(ThemeMode::Dark, &theme.colors);
        let focused = focus_visual_wrapper(
            apply_focus_visual(
                apply_elevation_border(el().size(30.0, 20.0), accent_border, 1.0),
                &theme,
                4.0,
            )
            .key("focus-child"),
            &theme,
            4.0,
            true,
        );
        col()
            .w_full()
            .child(card)
            .child(layer)
            .child(flyout)
            .child(elevated)
            .child(focused)
            .child(divider_h(&theme).key("divider-h"))
            .child(
                row()
                    .h(10.0)
                    .child(divider_v(&theme).key("divider-v"))
                    .child(
                        winui_text(
                            "Body",
                            winui_tokens::WinUiType::medeo().body,
                            theme.colors.text_primary,
                        )
                        .key("text"),
                    ),
            )
    }

    let mut rt = Runtime::new((), view, (180.0, 240.0), Env::new(true, 1.0));
    rt.frame(0.0);
    assert_eq!(rect(&rt, "card")[2..], [80.0, 40.0]);
    assert_eq!(rect(&rt, "layer")[2..], [80.0, 40.0]);
    assert_eq!(rect(&rt, "flyout")[2..], [80.0, 40.0]);
    assert_eq!(rect(&rt, "elevated")[2..], [30.0, 20.0]);
    assert_eq!(rect(&rt, "focus-child")[2..], [30.0, 20.0]);
    assert_eq!(rect(&rt, "divider-h")[2..], [180.0, 1.0]);
    assert_eq!(rect(&rt, "divider-v")[2..], [1.0, 10.0]);
}

#[test]
fn control_state_helpers_choose_forced_fills() {
    let rest = Color::TRANSPARENT;
    let hover = Color::WHITE.alpha(0.1);
    let pressed = Color::WHITE.alpha(0.2);
    let disabled = Color::WHITE.alpha(0.03);
    assert_eq!(
        control_state_fill(ControlState::Rest, rest, hover, pressed, disabled),
        rest
    );
    assert_eq!(
        control_state_fill(ControlState::Hover, rest, hover, pressed, disabled),
        hover
    );
    assert_eq!(
        control_state_fill(ControlState::Pressed, rest, hover, pressed, disabled),
        pressed
    );
    assert_eq!(
        control_state_fill(ControlState::Disabled, rest, hover, pressed, disabled),
        disabled
    );
    for state in [
        ControlState::Rest,
        ControlState::Hover,
        ControlState::Pressed,
        ControlState::Disabled,
    ] {
        let _ = apply_control_state(el(), state, rest, hover, pressed, disabled);
    }
}

#[test]
fn modal_scrim_light_dismiss_fires() {
    #[derive(Default)]
    struct S {
        open: bool,
    }
    fn view(s: &S, _: &mut Cx<S>) -> El {
        let theme = WinUiTheme::dark();
        let mut root = el()
            .w_full()
            .h_full()
            .child(el().key("behind").w_full().h_full());
        if s.open {
            root = root.child(modal_scrim(&theme, |s: &mut S| s.open = false).key("scrim"));
        }
        root
    }
    let mut rt = Runtime::new(S { open: true }, view, (200.0, 100.0), Env::new(true, 1.0));
    rt.frame(0.0);
    rt.frame(1.0 / 60.0);
    click(&mut rt, "scrim");
    rt.frame(1.0 / 60.0);
    assert!(!rt.state.open);
}

#[derive(Clone, Copy)]
struct BackdropCase {
    theme: WinUiTheme,
    material: BackdropMaterial,
}

fn backdrop_view(s: &BackdropCase, _: &mut Cx<BackdropCase>) -> El {
    window_backdrop(&s.theme, s.material, el().key("content").w_full().h_full()).key("backdrop")
}

#[test]
fn window_backdrop_covers_every_material_and_theme_mode() {
    let themes = [
        WinUiTheme::light(),
        WinUiTheme::dark(),
        WinUiTheme::high_contrast(HighContrastScheme::Aquatic),
    ];
    let materials = [
        BackdropMaterial::Mica,
        BackdropMaterial::MicaAlt,
        BackdropMaterial::Acrylic,
        BackdropMaterial::AcrylicThin,
        BackdropMaterial::Solid,
    ];

    for theme in themes {
        for material in materials {
            let mut rt = Runtime::new(
                BackdropCase { theme, material },
                backdrop_view,
                (320.0, 200.0),
                Env::new(theme.mode.is_dark(), 1.0),
            );
            rt.frame(0.0);
            assert_rect(rect(&rt, "backdrop"), [0.0, 0.0, 320.0, 200.0]);
            assert_rect(rect(&rt, "content"), [0.0, 0.0, 320.0, 200.0]);
        }
    }
}

#[test]
fn titlebar_height_rules_cover_standard_tall_and_center_content() {
    let theme = WinUiTheme::dark();
    assert_eq!(TitleBar::<()>::new(theme).height(), 32.0);
    assert_eq!(TitleBar::<()>::new(theme).tall(true).height(), 48.0);
    assert_eq!(
        TitleBar::<()>::new(theme).center_content(el()).height(),
        48.0
    );
}

#[derive(Default)]
struct ChromeState {
    minimizes: usize,
    maximizes: usize,
    closes: usize,
    backs: usize,
    panes: usize,
}

fn interactive_titlebar_view(_: &ChromeState, _: &mut Cx<ChromeState>) -> El {
    let theme = WinUiTheme::dark();
    col().child(
        TitleBar::new(theme)
            .key("tb")
            .back_button(true, |s: &mut ChromeState| s.backs += 1)
            .pane_toggle(|s: &mut ChromeState| s.panes += 1)
            .icon(IconSource::Fluent(FluentIcon::Home))
            .title("WinUI Gallery")
            .subtitle("Preview")
            .trailing_content(el().key("trailing").size(24.0, 24.0))
            .on_minimize(|s: &mut ChromeState| s.minimizes += 1)
            .on_maximize(|s: &mut ChromeState| s.maximizes += 1)
            .on_close(|s: &mut ChromeState| s.closes += 1)
            .build(),
    )
}

#[test]
fn windows11_titlebar_layouts_and_invokes_caption_callbacks() {
    let mut rt = Runtime::new(
        ChromeState::default(),
        interactive_titlebar_view,
        (500.0, 120.0),
        Env::new(true, 1.0),
    );
    rt.frame(0.0);
    assert_rect(rect(&rt, "tb"), [0.0, 0.0, 500.0, 32.0]);
    assert_eq!(rect(&rt, "tb-back")[2..], [40.0, 32.0]);
    assert_eq!(rect(&rt, "tb-pane-toggle")[2..], [40.0, 32.0]);
    assert_eq!(rect(&rt, "tb-minimize")[2..], [46.0, 32.0]);
    assert_eq!(rect(&rt, "tb-maximize")[2..], [46.0, 32.0]);
    assert_eq!(rect(&rt, "tb-close")[2..], [46.0, 32.0]);
    assert!((rect(&rt, "tb-close")[0] - 454.0).abs() < 0.01);

    click(&mut rt, "tb-minimize");
    click(&mut rt, "tb-maximize");
    click(&mut rt, "tb-close");
    click(&mut rt, "tb-back");
    click(&mut rt, "tb-pane-toggle");
    assert_eq!(rt.state.minimizes, 1);
    assert_eq!(rt.state.maximizes, 1);
    assert_eq!(rt.state.closes, 1);
    assert_eq!(rt.state.backs, 1);
    assert_eq!(rt.state.panes, 1);
}

fn host_native_titlebar_view(_: &ChromeState, _: &mut Cx<ChromeState>) -> El {
    let theme = WinUiTheme::dark();
    TitleBar::<ChromeState>::new(theme)
        .key("host-tb")
        .chrome_style(ChromeStyle::HostNative)
        .active(false)
        .maximized(true)
        .title("Inactive")
        .center_content(el().key("center-search").size(220.0, 28.0))
        .build()
}

#[test]
fn host_native_tall_centered_titlebar_omits_windows_captions() {
    let mut rt = Runtime::new(
        ChromeState::default(),
        host_native_titlebar_view,
        (500.0, 120.0),
        Env::new(true, 1.0),
    );
    rt.frame(0.0);
    assert_rect(rect(&rt, "host-tb"), [0.0, 0.0, 500.0, 48.0]);
    assert!(rt.presented("host-tb-minimize").is_none());
    assert!(rt.presented("host-tb-maximize").is_none());
    assert!(rt.presented("host-tb-close").is_none());
    assert_eq!(rect(&rt, "center-search")[2..], [220.0, 28.0]);
}

#[test]
fn window_shell_composes_backdrop_titlebar_body_and_overlays() {
    fn view(_: &(), _: &mut Cx<()>) -> El {
        let theme = WinUiTheme::dark();
        let mut overlays = OverlayLayer::new();
        overlays.push(
            el().key("shell-overlay")
                .size(10.0, 10.0)
                .absolute(20.0, 20.0),
        );
        WindowShell::new(
            theme,
            TitleBar::<()>::new(theme)
                .key("shell-tb")
                .title("Shell")
                .chrome_style(ChromeStyle::HostNative),
        )
        .material(BackdropMaterial::MicaAlt)
        .body(el().key("shell-body"))
        .overlays(overlays)
        .build()
    }

    let mut rt = Runtime::new((), view, (400.0, 300.0), Env::new(true, 1.0));
    rt.frame(0.0);
    assert_rect(rect(&rt, "winui-root"), [0.0, 0.0, 400.0, 300.0]);
    assert_rect(rect(&rt, "shell-tb"), [0.0, 0.0, 400.0, 32.0]);
    assert_eq!(rect(&rt, "shell-body")[2..], [400.0, 268.0]);
    assert_rect(rect(&rt, "shell-overlay"), [20.0, 20.0, 10.0, 10.0]);
}

#[test]
fn backwards_compatible_wave1_controls_still_construct_and_invoke() {
    #[derive(Default)]
    struct S {
        presses: usize,
    }
    fn view(_: &S, _: &mut Cx<S>) -> El {
        col()
            .child(primary_button(
                "primary",
                "Primary",
                Color::WHITE,
                |s: &mut S| s.presses += 1,
            ))
            .child(accent_button(
                "accent",
                "Accent",
                Color::WHITE,
                |s: &mut S| s.presses += 1,
            ))
            .child(subtle_badge("Badge", Color::WHITE, Color::BLACK).key("badge"))
            .child(icon_glyph(FluentIcon::Checkmark, 16.0, 400.0, Color::WHITE).key("glyph"))
            .child(text("x"))
    }

    let mut rt = Runtime::new(S::default(), view, (300.0, 160.0), Env::new(true, 1.0));
    rt.frame(0.0);
    click(&mut rt, "primary");
    click(&mut rt, "accent");
    assert_eq!(rt.state.presses, 2);
    assert!(rt.presented("badge").is_some());
    assert!(rt.presented("glyph").is_some());
}
