use rune::{Align, Color, Cx, El, ElementInfo, Env, Key, KeyEvent, Mods, Runtime, Side, col, el};
use winui_icons::FluentIcon;
use winui_tokens::{AccentPalette, HighContrastScheme, WinUiTheme};

use super::*;
use winui_controls_core::IconSource;

fn rect<S>(rt: &Runtime<S>, key: &str) -> [f32; 4] {
    rt.presented(key)
        .unwrap_or_else(|| panic!("missing {key}"))
        .0
}

fn element<S>(rt: &Runtime<S>, key: &str) -> ElementInfo {
    rt.elements()
        .into_iter()
        .find(|entry| entry.key.as_deref() == Some(key))
        .unwrap_or_else(|| panic!("missing element {key}"))
}

fn shadow_count<S>(rt: &Runtime<S>, key: &str) -> usize {
    rt.presented_pose(key)
        .unwrap_or_else(|| panic!("missing pose {key}"))
        .shadows()
        .len()
}

fn assert_color_close(actual: Color, expected: Color) {
    for (actual, expected, channel) in [
        (actual.r, expected.r, "r"),
        (actual.g, expected.g, "g"),
        (actual.b, expected.b, "b"),
        (actual.a, expected.a, "a"),
    ] {
        assert!(
            (actual - expected).abs() < 0.003,
            "{channel}: {actual} != {expected}"
        );
    }
}

fn assert_size(actual: [f32; 4], w: f32, h: f32) {
    assert!(
        (actual[2] - w).abs() < 0.01 && (actual[3] - h).abs() < 0.01,
        "size {actual:?} != {w}x{h}"
    );
}

fn assert_pos(actual: [f32; 4], x: f32, y: f32) {
    assert!(
        (actual[0] - x).abs() < 0.01 && (actual[1] - y).abs() < 0.01,
        "position {actual:?} != ({x},{y})"
    );
}

fn click<S>(rt: &mut Runtime<S>, key: &str) {
    let r = rect(rt, key);
    let (x, y) = (r[0] + r[2] * 0.5, r[1] + r[3] * 0.5);
    rt.pointer_down(x, y);
    rt.pointer_up(x, y);
    rt.frame(1.0 / 60.0);
    rt.frame(1.0 / 60.0);
}

fn keypress<S>(rt: &mut Runtime<S>, key: Key) {
    rt.key(KeyEvent {
        key,
        mods: Mods::default(),
    });
    rt.frame(1.0 / 60.0);
    rt.frame(1.0 / 60.0);
}

fn test_runtime<S: 'static>(
    state: S,
    view: fn(&S, &mut Cx<S>) -> El,
    size: (f32, f32),
    dark: bool,
) -> Runtime<S> {
    let mut rt = Runtime::new(state, view, size, Env::new(dark, 1.0));
    rt.frame(0.0);
    rt
}

fn click_point<S>(rt: &mut Runtime<S>, x: f32, y: f32) {
    rt.pointer_down(x, y);
    rt.pointer_up(x, y);
    rt.frame(1.0 / 60.0);
    rt.frame(1.0 / 60.0);
}

#[derive(Default)]
struct DialogState {
    primary: usize,
    close: usize,
    dismiss: usize,
    item: usize,
    toggle: usize,
    radio: usize,
    submenu: usize,
    disabled: usize,
    action: usize,
}

fn dialog_card_view(_: &DialogState, _: &mut Cx<DialogState>) -> El {
    let theme = WinUiTheme::dark();
    col().child(
        ContentDialog::<DialogState>::new(theme)
            .key("dialog")
            .title("Save your work?")
            .primary_button("Save", |s: &mut DialogState| s.primary += 1)
            .close_button("Cancel", |s: &mut DialogState| s.close += 1)
            .default_button(DefaultButton::Primary)
            .build_card(),
    )
}

#[test]
fn content_dialog_card_has_winui_shell_zones_and_equal_command_geometry() {
    let mut rt = test_runtime(Default::default(), dialog_card_view, (640.0, 420.0), true);

    let card = rect(&rt, "dialog");
    assert_size(card, 320.0, 184.0);
    assert_size(rect(&rt, "dialog-title"), 272.0, 28.0);
    assert_eq!(rect(&rt, "dialog-divider")[3], 1.0);
    assert_eq!(
        element(&rt, "dialog-content-zone").inset,
        [24.0, 24.0, 24.0, 24.0]
    );
    assert_eq!(rect(&rt, "dialog-command-bar")[3], 80.0);

    let primary = rect(&rt, "dialog-primary");
    let close = rect(&rt, "dialog-close");
    assert_eq!(primary[3], 32.0);
    assert_eq!(close[3], 32.0);
    assert!((primary[2] - close[2]).abs() < 0.01);
    assert!(primary[2] >= 130.0);
    assert!((close[0] - (primary[0] + primary[2] + 8.0)).abs() < 0.01);

    let theme = WinUiTheme::dark();
    assert_eq!(element(&rt, "dialog").role, "dialog");
    assert_color_close(
        element(&rt, "dialog-primary").fill,
        theme.colors.accent_fill_default,
    );
    assert_color_close(
        element(&rt, "dialog-close").fill,
        theme.colors.control_fill_default,
    );

    click(&mut rt, "dialog-primary");
    click(&mut rt, "dialog-close");
    assert_eq!(rt.state.primary, 1);
    assert_eq!(rt.state.close, 1);
}

fn dialog_body_view(_: &DialogState, _: &mut Cx<DialogState>) -> El {
    col().child(
        ContentDialog::<DialogState>::new(WinUiTheme::light())
            .key("dialog")
            .title("Dialog title")
            .body("Body copy")
            .close_button("Close", |_| {})
            .build_card(),
    )
}

#[test]
fn content_dialog_uses_exact_content_padding_title_and_body_metrics() {
    let rt = test_runtime(Default::default(), dialog_body_view, (640.0, 420.0), false);

    let zone = rect(&rt, "dialog-content-zone");
    let title = rect(&rt, "dialog-title");
    let body = rect(&rt, "dialog-body");
    assert!((title[0] - zone[0] - 24.0).abs() < 0.01);
    assert!((title[1] - zone[1] - 24.0).abs() < 0.01);
    assert_eq!(title[3], 28.0);
    assert!((body[1] - (title[1] + title[3] + 12.0)).abs() < 0.01);
    assert_eq!(body[3], 20.0);
    assert!(rect(&rt, "dialog")[3] >= 184.0);
}

fn dialog_mount_view(_: &DialogState, _: &mut Cx<DialogState>) -> El {
    let theme = WinUiTheme::dark();
    let mut overlays = winui_controls_core::OverlayLayer::new();
    ContentDialog::<DialogState>::new(theme)
        .key("dialog")
        .title("Delete file?")
        .primary_button("Delete", |s: &mut DialogState| s.primary += 1)
        .close_button("Cancel", |s: &mut DialogState| s.close += 1)
        .light_dismiss(true)
        .on_dismiss(|s: &mut DialogState| s.dismiss += 1)
        .mount(&mut overlays);
    winui_controls_core::winui_root(
        &theme,
        col().w_full().h_full().fill(theme.colors.solid_bg_base),
        overlays,
    )
}

#[test]
fn content_dialog_mount_centers_over_smoke_and_reports_button_and_backdrop_actions() {
    let mut rt = test_runtime(Default::default(), dialog_mount_view, (640.0, 420.0), true);

    assert_size(rect(&rt, "dialog-smoke"), 640.0, 420.0);
    assert_size(rect(&rt, "dialog-center-host"), 640.0, 420.0);
    let card = rect(&rt, "dialog");
    assert_size(card, 320.0, 184.0);
    assert_pos(card, 160.0, 118.0);

    click(&mut rt, "dialog-primary");
    click_point(&mut rt, 12.0, 12.0);
    assert_eq!(rt.state.primary, 1);
    assert_eq!(rt.state.dismiss, 1);
    keypress(&mut rt, Key::Escape);
    assert_eq!(rt.state.dismiss, 2);
}

fn flyout_surface_view(_: &DialogState, _: &mut Cx<DialogState>) -> El {
    col().child(
        Flyout::<DialogState>::new(WinUiTheme::dark())
            .key("flyout")
            .content(el().key("flyout-content").size(20.0, 10.0))
            .build_surface(),
    )
}

#[test]
fn flyout_surface_uses_winui_minimum_size_and_content_padding() {
    let rt = test_runtime(
        Default::default(),
        flyout_surface_view,
        (500.0, 300.0),
        true,
    );

    let surface = rect(&rt, "flyout");
    assert_size(surface, 96.0, 42.0);
    assert_eq!(element(&rt, "flyout").inset, [16.0, 15.0, 16.0, 17.0]);
    let content = rect(&rt, "flyout-content");
    assert!((content[0] - surface[0] - 16.0).abs() < 1.01);
    assert!((content[1] - surface[1] - 15.0).abs() < 1.01);
}

fn flyout_mount_view(_: &DialogState, _: &mut Cx<DialogState>) -> El {
    let theme = WinUiTheme::light();
    let mut overlays = winui_controls_core::OverlayLayer::new();
    Flyout::<DialogState>::new(theme)
        .key("flyout")
        .content(el().size(20.0, 10.0))
        .light_dismiss(true)
        .on_dismiss(|s: &mut DialogState| s.dismiss += 1)
        .mount("anchor", &mut overlays);
    winui_controls_core::winui_root(
        &theme,
        el().w_full()
            .h_full()
            .fill(theme.colors.solid_bg_base)
            .child(el().key("anchor").absolute(100.0, 100.0).size(100.0, 32.0)),
        overlays,
    )
}

#[test]
fn flyout_mount_anchors_below_center_with_light_dismiss_scrim() {
    let mut rt = test_runtime(Default::default(), flyout_mount_view, (500.0, 300.0), false);

    assert_size(rect(&rt, "flyout-scrim"), 500.0, 300.0);
    let flyout = rect(&rt, "flyout");
    assert_size(flyout, 96.0, 42.0);
    assert_pos(flyout, 102.0, 136.0);

    click(&mut rt, "flyout");
    assert_eq!(rt.state.dismiss, 0);
    keypress(&mut rt, Key::Escape);
    assert_eq!(rt.state.dismiss, 1);
    click_point(&mut rt, 10.0, 10.0);
    assert_eq!(rt.state.dismiss, 2);
}

fn menu_surface_view(_: &DialogState, _: &mut Cx<DialogState>) -> El {
    col().child(
        MenuFlyout::<DialogState>::new(WinUiTheme::dark())
            .key("menu")
            .entry(
                MenuFlyoutEntry::<DialogState>::item("open", "Open", |s: &mut DialogState| {
                    s.item += 1
                })
                .with_icon(IconSource::Fluent(FluentIcon::Save))
                .with_shortcut("Ctrl+O"),
            )
            .entry(
                MenuFlyoutEntry::<DialogState>::toggle(
                    "toggle",
                    "Toggle",
                    true,
                    |s: &mut DialogState| s.toggle += 1,
                )
                .with_shortcut("Ctrl+T"),
            )
            .entry(MenuFlyoutEntry::<DialogState>::radio(
                "radio",
                "Radio",
                true,
                |s: &mut DialogState| s.radio += 1,
            ))
            .entry(MenuFlyoutEntry::<DialogState>::sub_item(
                "more",
                "More",
                |s: &mut DialogState| s.submenu += 1,
            ))
            .entry(MenuFlyoutEntry::separator())
            .entry(
                MenuFlyoutEntry::<DialogState>::item(
                    "disabled",
                    "Disabled",
                    |s: &mut DialogState| s.disabled += 1,
                )
                .disabled(true),
            )
            .on_dismiss(|s: &mut DialogState| s.dismiss += 1)
            .build_surface(),
    )
}

#[test]
fn menu_surface_renders_all_entry_roles_metrics_and_callbacks() {
    let mut rt = test_runtime(Default::default(), menu_surface_view, (500.0, 420.0), true);

    assert!(rect(&rt, "menu")[2] >= 96.0);
    assert_eq!(rect(&rt, "open")[3], 37.0);
    assert_eq!(element(&rt, "open").inset, [11.0, 8.0, 11.0, 9.0]);
    assert_eq!(rect(&rt, "toggle")[3], 37.0);
    assert_eq!(rect(&rt, "radio")[3], 37.0);
    assert_eq!(element(&rt, "radio").role, "menuitemradio");
    assert_eq!(rect(&rt, "menu-separator-4")[3], 1.0);

    click(&mut rt, "open");
    click(&mut rt, "toggle");
    click(&mut rt, "radio");
    click(&mut rt, "disabled");
    assert_eq!(rt.state.item, 1);
    assert_eq!(rt.state.toggle, 1);
    assert_eq!(rt.state.radio, 1);
    assert_eq!(rt.state.disabled, 0);
    assert_eq!(rt.state.dismiss, 3);

    let submenu = rect(&rt, "more");
    rt.pointer_move(submenu[0] + submenu[2] * 0.5, submenu[1] + submenu[3] * 0.5);
    rt.frame(1.0 / 60.0);
    assert_eq!(rt.state.submenu, 1);

    let menu = rect(&rt, "menu");
    click_point(&mut rt, menu[0] + 2.0, menu[1] + 2.0);
    keypress(&mut rt, Key::Escape);
    assert_eq!(rt.state.dismiss, 4);
}

fn menu_mount_view(_: &DialogState, _: &mut Cx<DialogState>) -> El {
    let theme = WinUiTheme::dark();
    let mut overlays = winui_controls_core::OverlayLayer::new();
    MenuFlyout::<DialogState>::new(theme)
        .key("menu")
        .entry(MenuFlyoutEntry::<DialogState>::item(
            "open",
            "Open",
            |s: &mut DialogState| s.item += 1,
        ))
        .light_dismiss(true)
        .on_dismiss(|s: &mut DialogState| s.dismiss += 1)
        .mount_at(150.0, 120.0, &mut overlays);
    winui_controls_core::winui_root(
        &theme,
        el().w_full().h_full().fill(theme.colors.solid_bg_base),
        overlays,
    )
}

#[test]
fn menu_mount_at_positions_context_menu_and_light_dismisses_outside() {
    let mut rt = test_runtime(Default::default(), menu_mount_view, (500.0, 300.0), true);

    assert_size(rect(&rt, "menu-scrim"), 500.0, 300.0);
    let menu = rect(&rt, "menu");
    assert_pos(menu, 150.0, 120.0);
    click(&mut rt, "open");
    assert_eq!(rt.state.dismiss, 1);
    click_point(&mut rt, 10.0, 10.0);
    assert_eq!(rt.state.dismiss, 2);
}

fn teaching_tip_view(_: &DialogState, _: &mut Cx<DialogState>) -> El {
    col().child(
        TeachingTip::<DialogState>::new(WinUiTheme::light())
            .key("tip")
            .hero_content(el().key("tip-hero-visual").w_full().h(64.0))
            .icon(IconSource::Fluent(FluentIcon::Info))
            .title("New feature")
            .subtitle("Try the new command bar.")
            .action_button("Try it", |s: &mut DialogState| s.action += 1)
            .close_button("Not now", |s: &mut DialogState| s.close += 1)
            .on_close(|s: &mut DialogState| s.dismiss += 1)
            .tail(Side::Bottom)
            .build_card(),
    )
}

#[test]
fn teaching_tip_card_has_winui_width_close_button_commands_and_callbacks() {
    let mut rt = test_runtime(Default::default(), teaching_tip_view, (500.0, 400.0), false);

    let tip = rect(&rt, "tip");
    assert_eq!(tip[2], 320.0);
    let hero = rect(&rt, "tip-hero");
    assert!((hero[0] - tip[0]).abs() < 1.01);
    assert!((hero[1] - tip[1]).abs() < 1.01);
    assert_eq!(rect(&rt, "tip-hero-visual")[3], 64.0);
    assert_size(rect(&rt, "tip-tail"), 20.0, 10.0);
    assert!((rect(&rt, "tip-tail")[1] - (tip[1] + tip[3] - 1.0)).abs() < 0.01);
    assert_size(rect(&rt, "tip-dismiss"), 40.0, 40.0);
    assert_eq!(rect(&rt, "tip-title")[3], 20.0);
    assert_eq!(rect(&rt, "tip-subtitle")[3], 20.0);
    assert_eq!(rect(&rt, "tip-action")[3], 32.0);
    assert_eq!(rect(&rt, "tip-close-command")[3], 32.0);
    assert_eq!(element(&rt, "tip-content").inset, [12.0, 12.0, 12.0, 12.0]);

    click(&mut rt, "tip-action");
    click(&mut rt, "tip-close-command");
    click(&mut rt, "tip-dismiss");
    assert_eq!(rt.state.action, 1);
    assert_eq!(rt.state.close, 1);
    assert_eq!(rt.state.dismiss, 1);
}

fn teaching_mount_view(_: &DialogState, _: &mut Cx<DialogState>) -> El {
    let theme = WinUiTheme::dark();
    let mut overlays = winui_controls_core::OverlayLayer::new();
    TeachingTip::<DialogState>::new(theme)
        .key("tip")
        .title("Tip")
        .subtitle("Anchored teaching tip")
        .light_dismiss(true)
        .on_close(|s: &mut DialogState| s.dismiss += 1)
        .mount("anchor", &mut overlays);
    winui_controls_core::winui_root(
        &theme,
        el().w_full()
            .h_full()
            .fill(theme.colors.solid_bg_base)
            .child(el().key("anchor").absolute(140.0, 80.0).size(100.0, 32.0)),
        overlays,
    )
}

#[test]
fn teaching_tip_mounts_anchored_with_scrim() {
    let mut rt = test_runtime(
        Default::default(),
        teaching_mount_view,
        (560.0, 360.0),
        true,
    );

    assert_size(rect(&rt, "tip-scrim"), 560.0, 360.0);
    let tip = rect(&rt, "tip");
    assert_eq!(tip[2], 320.0);
    assert!(tip[1] >= 116.0);
    click(&mut rt, "tip");
    keypress(&mut rt, Key::Escape);
    assert_eq!(rt.state.dismiss, 1);
    click_point(&mut rt, 10.0, 330.0);
    assert_eq!(rt.state.dismiss, 2);
}

fn tooltip_view(_: &DialogState, _: &mut Cx<DialogState>) -> El {
    col().child(
        Tooltip::new(WinUiTheme::dark())
            .key("tooltip")
            .content(el().key("tooltip-content").size(20.0, 10.0))
            .build_surface(),
    )
}

#[test]
fn tooltip_surface_uses_caption_padding_and_max_width_shell() {
    let rt = test_runtime(Default::default(), tooltip_view, (420.0, 200.0), true);

    let tip = rect(&rt, "tooltip");
    assert!(tip[2] <= 320.0);
    assert_eq!(element(&rt, "tooltip").inset, [9.0, 6.0, 9.0, 8.0]);
    let content = rect(&rt, "tooltip-content");
    assert!((content[0] - tip[0] - 9.0).abs() < 1.01);
    assert!((content[1] - tip[1] - 6.0).abs() < 1.01);
}

fn tooltip_mount_view(_: &DialogState, _: &mut Cx<DialogState>) -> El {
    let theme = WinUiTheme::light();
    let mut overlays = winui_controls_core::OverlayLayer::new();
    Tooltip::new(theme)
        .key("tooltip")
        .text("Tooltip text")
        .mount("anchor", Side::Top, &mut overlays);
    winui_controls_core::winui_root(
        &theme,
        el().w_full()
            .h_full()
            .fill(theme.colors.solid_bg_base)
            .child(el().key("anchor").absolute(140.0, 120.0).size(100.0, 32.0)),
        overlays,
    )
}

#[test]
fn tooltip_mounts_above_anchor_with_role_surface() {
    let rt = test_runtime(
        Default::default(),
        tooltip_mount_view,
        (460.0, 280.0),
        false,
    );

    let tooltip = rect(&rt, "tooltip");
    let anchor = rect(&rt, "anchor");
    assert!(tooltip[1] + tooltip[3] <= anchor[1] - 3.99);
    assert!(tooltip[2] <= 320.0);
}

fn popup_view(_: &DialogState, _: &mut Cx<DialogState>) -> El {
    let theme = WinUiTheme::dark();
    let mut overlays = winui_controls_core::OverlayLayer::new();
    Popup::<DialogState>::at(el().size(80.0, 40.0), 150.0, 90.0)
        .key("absolute-popup")
        .light_dismiss(true)
        .on_dismiss(|s: &mut DialogState| s.dismiss += 1)
        .mount(&mut overlays);
    Popup::<DialogState>::anchored(
        el().size(80.0, 40.0),
        "anchor",
        Side::Right,
        Align::Start,
        6.0,
    )
    .key("anchored-popup")
    .mount(&mut overlays);
    winui_controls_core::winui_root(
        &theme,
        el().w_full()
            .h_full()
            .fill(theme.colors.solid_bg_base)
            .child(el().key("anchor").absolute(20.0, 20.0).size(100.0, 32.0)),
        overlays,
    )
}

#[test]
fn popup_supports_absolute_anchored_positioning_and_light_dismiss() {
    let mut rt = test_runtime(Default::default(), popup_view, (480.0, 300.0), true);

    assert_size(rect(&rt, "absolute-popup-scrim"), 480.0, 300.0);
    let absolute = rect(&rt, "absolute-popup");
    assert_pos(absolute, 150.0, 90.0);
    assert_size(absolute, 80.0, 40.0);

    let anchored = rect(&rt, "anchored-popup");
    assert_pos(anchored, 126.0, 20.0);
    assert_size(anchored, 80.0, 40.0);

    click(&mut rt, "absolute-popup");
    assert_eq!(rt.state.dismiss, 0);
    keypress(&mut rt, Key::Escape);
    assert_eq!(rt.state.dismiss, 1);
    click_point(&mut rt, 10.0, 260.0);
    assert_eq!(rt.state.dismiss, 2);
}

#[derive(Clone, Copy)]
struct ThemeCase {
    theme: WinUiTheme,
}

fn dialog_matrix_view(s: &ThemeCase, _: &mut Cx<ThemeCase>) -> El {
    let theme = s.theme;
    col()
        .gap(4.0)
        .child(
            ContentDialog::<ThemeCase>::new(theme)
                .key("dialog")
                .title("Dialog")
                .close_button("Close", |_| {})
                .default_button(DefaultButton::Close)
                .build_card(),
        )
        .child(
            Flyout::<ThemeCase>::new(theme)
                .key("flyout")
                .content(el().size(20.0, 10.0))
                .build_surface(),
        )
        .child(
            MenuFlyout::<ThemeCase>::new(theme)
                .key("menu")
                .entry(MenuFlyoutEntry::<ThemeCase>::item("open", "Open", |_| {}))
                .entry(MenuFlyoutEntry::separator())
                .entry(MenuFlyoutEntry::<ThemeCase>::toggle(
                    "check",
                    "Check",
                    true,
                    |_| {},
                ))
                .build_surface(),
        )
        .child(
            TeachingTip::<ThemeCase>::new(theme)
                .key("tip")
                .title("Tip")
                .subtitle("Subtitle")
                .close_button("Close", |_| {})
                .build_card(),
        )
        .child(
            Tooltip::new(theme)
                .key("tooltip")
                .text("Tooltip")
                .build_surface(),
        )
        .child(
            Popup::<ThemeCase>::at(el().size(20.0, 10.0), 0.0, 0.0)
                .key("popup")
                .build(),
        )
}

#[test]
fn all_dialog_surfaces_construct_across_light_dark_dynamic_accent_and_high_contrast() {
    let custom =
        AccentPalette::from_base(rune::color::hex("#D13438").unwrap_or(Color::TRANSPARENT));
    let themes = [
        WinUiTheme::light(),
        WinUiTheme::dark(),
        WinUiTheme::dark().with_accent(custom),
        WinUiTheme::high_contrast(HighContrastScheme::Aquatic),
        WinUiTheme::high_contrast(HighContrastScheme::Desert),
        WinUiTheme::high_contrast(HighContrastScheme::Dusk),
        WinUiTheme::high_contrast(HighContrastScheme::NightSky),
    ];

    for theme in themes {
        let rt = test_runtime(
            ThemeCase { theme },
            dialog_matrix_view,
            (520.0, 1120.0),
            theme.mode.is_dark(),
        );
        assert_eq!(rect(&rt, "dialog")[2], 320.0);
        assert_size(rect(&rt, "flyout"), 96.0, 42.0);
        assert!(rect(&rt, "menu")[2] >= 96.0);
        assert_eq!(rect(&rt, "tip")[2], 320.0);
        assert!(rect(&rt, "tooltip")[2] <= 320.0);
        assert_size(rect(&rt, "popup"), 20.0, 10.0);

        let dialog = element(&rt, "dialog");
        assert_eq!(dialog.role, "dialog");
        assert_eq!(dialog.radius, 8.0);
        assert_eq!(
            dialog.border_color,
            Some(theme.colors.surface_stroke_default)
        );
        let expected_shadow_count = usize::from(!theme.mode.is_high_contrast()) * 2;
        assert!(
            !dialog.clips,
            "dialog clip must live on zone children so elevation is not cut off"
        );
        assert_eq!(shadow_count(&rt, "dialog"), expected_shadow_count);
        let zone = element(&rt, "dialog-content-zone");
        assert_color_close(zone.fill, theme.colors.layer_fill_alt);
        assert!(zone.clips);

        let mut expected_flyout_fill = theme.colors.acrylic_default_fallback;
        if !theme.mode.is_high_contrast() {
            expected_flyout_fill.a = if theme.mode.is_dark() { 0.86 } else { 0.90 };
        }
        for key in ["flyout", "menu"] {
            let surface = element(&rt, key);
            assert_eq!(surface.radius, 8.0);
            assert_eq!(
                surface.border_color,
                Some(theme.colors.surface_stroke_flyout)
            );
            assert_color_close(surface.fill, expected_flyout_fill);
            assert_eq!(shadow_count(&rt, key), expected_shadow_count);
        }
        assert_eq!(element(&rt, "menu").role, "menu");
        assert_eq!(element(&rt, "open").role, "menuitem");
        assert_eq!(element(&rt, "check").role, "menuitemcheckbox");
        assert_color_close(
            element(&rt, "dialog-close").fill,
            theme.colors.accent_fill_default,
        );

        let tip = element(&rt, "tip");
        assert_eq!(tip.role, "dialog");
        assert_eq!(tip.radius, 8.0);
        assert_eq!(tip.border_color, Some(theme.colors.surface_stroke_default));
        assert_color_close(tip.fill, theme.colors.solid_bg_tertiary);
        assert_eq!(shadow_count(&rt, "tip"), expected_shadow_count);

        let tooltip = element(&rt, "tooltip");
        assert_eq!(tooltip.role, "tooltip");
        assert_eq!(tooltip.radius, 4.0);
        assert_eq!(
            tooltip.border_color,
            Some(theme.colors.surface_stroke_flyout)
        );
        let expected_tooltip_fill = if theme.mode.is_high_contrast() {
            theme.colors.solid_bg_tertiary
        } else {
            theme
                .colors
                .acrylic_default_fallback
                .alpha(if theme.mode.is_dark() { 0.88 } else { 0.92 })
        };
        assert_color_close(tooltip.fill, expected_tooltip_fill);
        assert_eq!(shadow_count(&rt, "tip"), expected_shadow_count);
    }
}

fn compact_menu_view(_: &DialogState, _: &mut Cx<DialogState>) -> El {
    col().child(
        MenuFlyout::<DialogState>::new(WinUiTheme::dark())
            .key("compact-menu")
            .compact(true)
            .entry(MenuFlyoutEntry::<DialogState>::item(
                "compact-item",
                "Compact",
                |_| {},
            ))
            .build_surface(),
    )
}

#[test]
fn compact_menu_items_use_narrow_winui_padding() {
    let rt = test_runtime(Default::default(), compact_menu_view, (360.0, 160.0), true);
    assert_eq!(rect(&rt, "compact-item")[3], 29.0);
    assert_eq!(element(&rt, "compact-item").inset, [11.0, 4.0, 11.0, 5.0]);
}

fn element_body_dialog_view(_: &DialogState, _: &mut Cx<DialogState>) -> El {
    col().child(
        ContentDialog::<DialogState>::new(WinUiTheme::light())
            .key("element-dialog")
            .title("Custom content")
            .content(el().key("custom-dialog-content").size(100.0, 50.0))
            .secondary_button("Apply", |s: &mut DialogState| s.primary += 1)
            .close_button("Cancel", |_| {})
            .default_button(DefaultButton::Secondary)
            .button_layout(DialogButtonLayout::End)
            .build_card(),
    )
}

#[test]
fn content_dialog_accepts_element_body_end_layout_and_secondary_default_accent() {
    let mut rt = test_runtime(
        Default::default(),
        element_body_dialog_view,
        (620.0, 420.0),
        false,
    );

    assert_size(rect(&rt, "custom-dialog-content"), 100.0, 50.0);
    let theme = WinUiTheme::light();
    assert_color_close(
        element(&rt, "element-dialog-secondary").fill,
        theme.colors.accent_fill_default,
    );
    assert_color_close(
        element(&rt, "element-dialog-close").fill,
        theme.colors.control_fill_default,
    );
    assert_eq!(element(&rt, "element-dialog").role, "dialog");

    click(&mut rt, "element-dialog-secondary");
    assert_eq!(rt.state.primary, 1);
}

fn three_button_dialog_view(_: &DialogState, _: &mut Cx<DialogState>) -> El {
    col().child(
        ContentDialog::<DialogState>::new(WinUiTheme::dark())
            .key("three-dialog")
            .title("Choose")
            .primary_button("Save", |_| {})
            .secondary_button("Don't save", |_| {})
            .close_button("Cancel", |_| {})
            .build_card(),
    )
}

#[test]
fn content_dialog_expands_for_three_minimum_width_equal_buttons_within_max_width() {
    let rt = test_runtime(
        Default::default(),
        three_button_dialog_view,
        (700.0, 420.0),
        true,
    );

    let card = rect(&rt, "three-dialog");
    assert!(card[2] >= 454.0 && card[2] <= 548.0);
    let primary = rect(&rt, "three-dialog-primary");
    let secondary = rect(&rt, "three-dialog-secondary");
    let close = rect(&rt, "three-dialog-close");
    assert!((primary[2] - secondary[2]).abs() < 0.01);
    assert!((secondary[2] - close[2]).abs() < 0.01);
    assert!(primary[2] >= 130.0);
    assert_eq!(primary[3], 32.0);
    assert_eq!(element(&rt, "three-dialog-command-bar").inset, [24.0; 4]);
}

#[test]
fn content_dialog_single_button_occupies_right_star_column_and_top_zone_uses_layer_alt() {
    let rt = test_runtime(Default::default(), dialog_body_view, (640.0, 420.0), true);

    let theme = WinUiTheme::light();
    assert_color_close(
        element(&rt, "dialog-content-zone").fill,
        theme.colors.layer_fill_alt,
    );
    assert_color_close(
        element(&rt, "dialog-divider").fill,
        theme.colors.card_stroke_default,
    );

    let card = rect(&rt, "dialog");
    let close = rect(&rt, "dialog-close");
    let expected_w = (card[2] - 48.0 - 8.0) * 0.5;
    assert!((close[2] - expected_w).abs() < 0.01, "width {close:?}");
    assert!(
        (close[0] + close[2] - (card[0] + card[2] - 24.0)).abs() < 0.01,
        "right alignment {close:?} in {card:?}"
    );
}

fn popup_fit_view(_: &DialogState, _: &mut Cx<DialogState>) -> El {
    let theme = WinUiTheme::dark();
    let mut overlays = winui_controls_core::OverlayLayer::new();
    Popup::<DialogState>::anchored(
        el().min_w(150.0).h(40.0),
        "fit-anchor",
        Side::Right,
        Align::Start,
        4.0,
    )
    .key("fit-popup")
    .mount(&mut overlays);
    winui_controls_core::winui_root(
        &theme,
        el().w_full().h_full().child(
            el().key("fit-anchor")
                .absolute(150.0, 20.0)
                .size(20.0, 20.0),
        ),
        overlays,
    )
}

#[test]
fn popup_anchored_defaults_to_viewport_aware_fit() {
    let rt = test_runtime(Default::default(), popup_fit_view, (220.0, 120.0), true);

    let popup = rect(&rt, "fit-popup");
    assert!(popup[2] < 150.0, "fit clamped width: {popup:?}");
    assert!(
        popup[0] >= 8.0 && popup[0] + popup[2] <= 212.0,
        "inside viewport: {popup:?}"
    );
}

fn edge_menu_view(_: &DialogState, _: &mut Cx<DialogState>) -> El {
    let theme = WinUiTheme::dark();
    let mut overlays = winui_controls_core::OverlayLayer::new();
    let mut menu = MenuFlyout::<DialogState>::new(theme).key("edge-menu");
    for index in 0..20 {
        menu = menu.item(
            format!("edge-item-{index}"),
            format!("Item {index}"),
            |_| {},
        );
    }
    menu.mount_at(284.0, 184.0, &mut overlays);
    winui_controls_core::winui_root(
        &theme,
        el().w_full().h_full().fill(theme.colors.solid_bg_base),
        overlays,
    )
}

#[test]
fn menu_mount_at_near_window_edge_flips_and_clamps_inside_viewport() {
    let rt = test_runtime(Default::default(), edge_menu_view, (320.0, 220.0), true);

    let menu = rect(&rt, "edge-menu");
    assert!(menu[0] >= 8.0 && menu[1] >= 8.0, "min margins: {menu:?}");
    assert!(
        menu[0] + menu[2] <= 312.0 && menu[1] + menu[3] <= 212.0,
        "inside viewport: {menu:?}"
    );
    assert_eq!(element(&rt, "edge-menu-items").scroll_axes, [false, true]);
}

fn tall_flyout_view(_: &DialogState, _: &mut Cx<DialogState>) -> El {
    col().child(
        Flyout::<DialogState>::new(WinUiTheme::dark())
            .key("tall-flyout")
            .content(el().key("tall-flyout-content").size(100.0, 1200.0))
            .build_surface(),
    )
}

#[test]
fn flyout_tall_content_uses_scroll_viewport_within_max_height() {
    let rt = test_runtime(Default::default(), tall_flyout_view, (420.0, 820.0), true);

    assert!(rect(&rt, "tall-flyout")[3] <= 758.0);
    let scroll = element(&rt, "tall-flyout-content-scroll");
    assert_eq!(scroll.scroll_axes, [false, true]);
    assert!(scroll.clips);
    assert!(scroll.rect[3] < 1200.0);
}

fn tall_dialog_view(_: &DialogState, _: &mut Cx<DialogState>) -> El {
    col().child(
        ContentDialog::<DialogState>::new(WinUiTheme::dark())
            .key("tall-dialog")
            .title("Tall dialog")
            .content(el().size(100.0, 1200.0))
            .close_button("Close", |_| {})
            .build_card(),
    )
}

#[test]
fn content_dialog_tall_body_uses_scroll_viewport_within_max_height() {
    let rt = test_runtime(Default::default(), tall_dialog_view, (640.0, 820.0), true);

    assert!(rect(&rt, "tall-dialog")[3] <= 756.0);
    let scroll = element(&rt, "tall-dialog-body-scroll");
    assert_eq!(scroll.scroll_axes, [false, true]);
    assert!(scroll.clips);
    assert!(scroll.rect[3] < 1200.0);
}

fn menu_leading_lane_view(_: &DialogState, _: &mut Cx<DialogState>) -> El {
    col()
        .child(
            MenuFlyout::<DialogState>::new(WinUiTheme::dark())
                .key("plain-menu")
                .item("plain-item", "Plain lane command", |_| {})
                .build_surface(),
        )
        .child(
            MenuFlyout::<DialogState>::new(WinUiTheme::dark())
                .key("icon-menu")
                .entry(
                    MenuFlyoutEntry::<DialogState>::item("icon-item", "Icon lane command", |_| {})
                        .with_icon(IconSource::Fluent(FluentIcon::Save)),
                )
                .build_surface(),
        )
}

#[test]
fn menu_leading_lane_is_reserved_only_when_an_entry_needs_it() {
    let rt = test_runtime(
        Default::default(),
        menu_leading_lane_view,
        (420.0, 180.0),
        true,
    );

    let text_x = |text: &str| {
        rt.elements()
            .into_iter()
            .find(|entry| entry.text.as_deref() == Some(text))
            .unwrap_or_else(|| panic!("missing text {text}"))
            .rect[0]
    };
    assert!(
        (text_x("Icon lane command") - text_x("Plain lane command") - 28.0).abs() < 0.01,
        "plain x {}, icon x {}",
        text_x("Plain lane command"),
        text_x("Icon lane command")
    );
}
