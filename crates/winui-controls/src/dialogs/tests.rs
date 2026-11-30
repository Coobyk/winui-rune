use rune::{Align, Color, Cx, El, ElementInfo, Env, Key, KeyEvent, Mods, Runtime, Side, col, el};
use winui_icons::FluentIcon;
use winui_tokens::{AccentPalette, HighContrastScheme, WinUiTheme};

use super::*;
use crate::IconSource;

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
    let mut rt = Runtime::new(
        DialogState::default(),
        dialog_card_view,
        (640.0, 420.0),
        Env::new(true, 1.0),
    );
    rt.frame(0.0);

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
    let mut rt = Runtime::new(
        DialogState::default(),
        dialog_body_view,
        (640.0, 420.0),
        Env::new(false, 1.0),
    );
    rt.frame(0.0);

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
    let mut overlays = crate::OverlayLayer::new();
    ContentDialog::<DialogState>::new(theme)
        .key("dialog")
        .title("Delete file?")
        .primary_button("Delete", |s: &mut DialogState| s.primary += 1)
        .close_button("Cancel", |s: &mut DialogState| s.close += 1)
        .light_dismiss(true)
        .on_dismiss(|s: &mut DialogState| s.dismiss += 1)
        .mount(&mut overlays);
    crate::winui_root(
        &theme,
        col().w_full().h_full().fill(theme.colors.solid_bg_base),
        overlays,
    )
}

#[test]
fn content_dialog_mount_centers_over_smoke_and_reports_button_and_backdrop_actions() {
    let mut rt = Runtime::new(
        DialogState::default(),
        dialog_mount_view,
        (640.0, 420.0),
        Env::new(true, 1.0),
    );
    rt.frame(0.0);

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
    let mut rt = Runtime::new(
        DialogState::default(),
        flyout_surface_view,
        (500.0, 300.0),
        Env::new(true, 1.0),
    );
    rt.frame(0.0);

    let surface = rect(&rt, "flyout");
    assert_size(surface, 96.0, 42.0);
    assert_eq!(element(&rt, "flyout").inset, [16.0, 15.0, 16.0, 17.0]);
    let content = rect(&rt, "flyout-content");
    assert!((content[0] - surface[0] - 16.0).abs() < 1.01);
    assert!((content[1] - surface[1] - 15.0).abs() < 1.01);
}

fn flyout_mount_view(_: &DialogState, _: &mut Cx<DialogState>) -> El {
    let theme = WinUiTheme::light();
    let mut overlays = crate::OverlayLayer::new();
    Flyout::<DialogState>::new(theme)
        .key("flyout")
        .content(el().size(20.0, 10.0))
        .light_dismiss(true)
        .on_dismiss(|s: &mut DialogState| s.dismiss += 1)
        .mount("anchor", &mut overlays);
    crate::winui_root(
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
    let mut rt = Runtime::new(
        DialogState::default(),
        flyout_mount_view,
        (500.0, 300.0),
        Env::new(false, 1.0),
    );
    rt.frame(0.0);

    assert_size(rect(&rt, "flyout-scrim"), 500.0, 300.0);
    let flyout = rect(&rt, "flyout");
    assert_size(flyout, 96.0, 42.0);
    assert_pos(flyout, 102.0, 136.0);

    click(&mut rt, "flyout");
    assert_eq!(rt.state.dismiss, 0);
    click_point(&mut rt, 10.0, 10.0);
    assert_eq!(rt.state.dismiss, 1);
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
    let mut rt = Runtime::new(
        DialogState::default(),
        menu_surface_view,
        (500.0, 420.0),
        Env::new(true, 1.0),
    );
    rt.frame(0.0);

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
}

fn menu_mount_view(_: &DialogState, _: &mut Cx<DialogState>) -> El {
    let theme = WinUiTheme::dark();
    let mut overlays = crate::OverlayLayer::new();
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
    crate::winui_root(
        &theme,
        el().w_full().h_full().fill(theme.colors.solid_bg_base),
        overlays,
    )
}

#[test]
fn menu_mount_at_positions_context_menu_and_light_dismisses_outside() {
    let mut rt = Runtime::new(
        DialogState::default(),
        menu_mount_view,
        (500.0, 300.0),
        Env::new(true, 1.0),
    );
    rt.frame(0.0);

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
    let mut rt = Runtime::new(
        DialogState::default(),
        teaching_tip_view,
        (500.0, 400.0),
        Env::new(false, 1.0),
    );
    rt.frame(0.0);

    let tip = rect(&rt, "tip");
    assert_eq!(tip[2], 320.0);
    let hero = rect(&rt, "tip-hero");
    assert!((hero[0] - tip[0]).abs() < 1.01);
    assert!((hero[1] - tip[1]).abs() < 1.01);
    assert_eq!(rect(&rt, "tip-hero-visual")[3], 64.0);
    assert_size(rect(&rt, "tip-tail"), 16.0, 8.0);
    assert!((rect(&rt, "tip-tail")[1] - (tip[1] + tip[3])).abs() < 0.01);
    assert_size(rect(&rt, "tip-dismiss"), 32.0, 32.0);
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
    let mut overlays = crate::OverlayLayer::new();
    TeachingTip::<DialogState>::new(theme)
        .key("tip")
        .title("Tip")
        .subtitle("Anchored teaching tip")
        .light_dismiss(true)
        .on_close(|s: &mut DialogState| s.dismiss += 1)
        .mount("anchor", &mut overlays);
    crate::winui_root(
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
    let mut rt = Runtime::new(
        DialogState::default(),
        teaching_mount_view,
        (560.0, 360.0),
        Env::new(true, 1.0),
    );
    rt.frame(0.0);

    assert_size(rect(&rt, "tip-scrim"), 560.0, 360.0);
    let tip = rect(&rt, "tip");
    assert_eq!(tip[2], 320.0);
    assert!(tip[1] >= 116.0);
    click_point(&mut rt, 10.0, 330.0);
    assert_eq!(rt.state.dismiss, 1);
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
    let mut rt = Runtime::new(
        DialogState::default(),
        tooltip_view,
        (420.0, 200.0),
        Env::new(true, 1.0),
    );
    rt.frame(0.0);

    let tip = rect(&rt, "tooltip");
    assert!(tip[2] <= 320.0);
    assert_eq!(element(&rt, "tooltip").inset, [9.0, 6.0, 9.0, 8.0]);
    let content = rect(&rt, "tooltip-content");
    assert!((content[0] - tip[0] - 9.0).abs() < 1.01);
    assert!((content[1] - tip[1] - 6.0).abs() < 1.01);
}

fn tooltip_mount_view(_: &DialogState, _: &mut Cx<DialogState>) -> El {
    let theme = WinUiTheme::light();
    let mut overlays = crate::OverlayLayer::new();
    Tooltip::new(theme)
        .key("tooltip")
        .text("Tooltip text")
        .mount("anchor", Side::Top, &mut overlays);
    crate::winui_root(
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
    let mut rt = Runtime::new(
        DialogState::default(),
        tooltip_mount_view,
        (460.0, 280.0),
        Env::new(false, 1.0),
    );
    rt.frame(0.0);

    let tooltip = rect(&rt, "tooltip");
    let anchor = rect(&rt, "anchor");
    assert!(tooltip[1] + tooltip[3] <= anchor[1] - 3.99);
    assert!(tooltip[2] <= 320.0);
}

fn popup_view(_: &DialogState, _: &mut Cx<DialogState>) -> El {
    let theme = WinUiTheme::dark();
    let mut overlays = crate::OverlayLayer::new();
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
    crate::winui_root(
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
    let mut rt = Runtime::new(
        DialogState::default(),
        popup_view,
        (480.0, 300.0),
        Env::new(true, 1.0),
    );
    rt.frame(0.0);

    assert_size(rect(&rt, "absolute-popup-scrim"), 480.0, 300.0);
    let absolute = rect(&rt, "absolute-popup");
    assert_pos(absolute, 150.0, 90.0);
    assert_size(absolute, 80.0, 40.0);

    let anchored = rect(&rt, "anchored-popup");
    assert_pos(anchored, 126.0, 20.0);
    assert_size(anchored, 80.0, 40.0);

    click(&mut rt, "absolute-popup");
    assert_eq!(rt.state.dismiss, 0);
    click_point(&mut rt, 10.0, 260.0);
    assert_eq!(rt.state.dismiss, 1);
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
        let mut rt = Runtime::new(
            ThemeCase { theme },
            dialog_matrix_view,
            (520.0, 1120.0),
            Env::new(theme.mode.is_dark(), 1.0),
        );
        rt.frame(0.0);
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
        assert_color_close(zone.fill, theme.colors.solid_bg_tertiary);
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
        assert_eq!(tip.border_color, Some(theme.colors.surface_stroke_flyout));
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
            theme.colors.acrylic_default_fallback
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
    let mut rt = Runtime::new(
        DialogState::default(),
        compact_menu_view,
        (360.0, 160.0),
        Env::new(true, 1.0),
    );
    rt.frame(0.0);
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
    let mut rt = Runtime::new(
        DialogState::default(),
        element_body_dialog_view,
        (620.0, 420.0),
        Env::new(false, 1.0),
    );
    rt.frame(0.0);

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
    let mut rt = Runtime::new(
        DialogState::default(),
        three_button_dialog_view,
        (700.0, 420.0),
        Env::new(true, 1.0),
    );
    rt.frame(0.0);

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
