use rune::{Color, Cx, El, Env, Runtime, col, el};
use winui_icons::FluentIcon;
use winui_tokens::{AccentPalette, HighContrastScheme, WinUiTheme};

use crate::{IconSource, OverlayLayer, winui_root};

use super::*;

fn rect<S>(rt: &Runtime<S>, key: &str) -> [f32; 4] {
    rt.presented(key)
        .unwrap_or_else(|| panic!("missing {key}"))
        .0
}

fn assert_size(actual: [f32; 4], width: f32, height: f32) {
    assert!(
        (actual[2] - width).abs() < 0.01 && (actual[3] - height).abs() < 0.01,
        "size {actual:?} != {width}x{height}"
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

fn icon(icon: FluentIcon) -> IconSource {
    IconSource::Fluent(icon)
}

#[derive(Clone, Copy)]
struct ThemeCase {
    theme: WinUiTheme,
}

fn app_bar_matrix_view(s: &ThemeCase, _: &mut Cx<ThemeCase>) -> El {
    let theme = s.theme;
    col()
        .child(
            AppBarButton::<ThemeCase>::new("app-right", icon(FluentIcon::Add), "Add")
                .shortcut("Ctrl+A")
                .build(&theme),
        )
        .child(
            AppBarButton::<ThemeCase>::new("app-bottom", icon(FluentIcon::Edit), "Edit")
                .label_position(LabelPosition::Bottom)
                .build(&theme),
        )
        .child(
            AppBarButton::<ThemeCase>::new("app-collapsed", icon(FluentIcon::Share), "Share")
                .label_position(LabelPosition::Collapsed)
                .build(&theme),
        )
        .child(
            AppBarToggleButton::<ThemeCase>::new("app-toggle", icon(FluentIcon::Pin), "Pin")
                .label_position(LabelPosition::Collapsed)
                .checked(true)
                .build(&theme),
        )
        .child(AppBarSeparator::new().key("app-separator").build(&theme))
}

#[test]
fn app_bar_buttons_have_exact_geometry_across_light_dark_dynamic_accent_and_high_contrast() {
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
            app_bar_matrix_view,
            (360.0, 300.0),
            Env::new(theme.mode.is_dark(), 1.0),
        );
        rt.frame(0.0);
        assert_eq!(rect(&rt, "app-right")[3], 36.0);
        assert!(rect(&rt, "app-right")[2] >= 64.0);
        assert_size(rect(&rt, "app-bottom"), 64.0, 48.0);
        assert_size(rect(&rt, "app-collapsed"), 40.0, 36.0);
        assert_size(rect(&rt, "app-toggle"), 40.0, 36.0);
        assert_size(rect(&rt, "app-separator"), 1.0, 20.0);
    }
}

#[derive(Default)]
struct MenuTestState {
    presses: usize,
    toggles: Vec<bool>,
    disabled_presses: usize,
    open: bool,
    overflow_toggles: usize,
    dismisses: usize,
    settings: usize,
    flyout_invocations: usize,
    menu_invocations: usize,
    swipe_invocations: usize,
    revealed: Option<SwipeSide>,
    menu_open: Option<usize>,
}

fn app_bar_interaction_view(_: &MenuTestState, _: &mut Cx<MenuTestState>) -> El {
    let theme = WinUiTheme::dark();
    col()
        .child(
            AppBarButton::<MenuTestState>::new("press-me", icon(FluentIcon::Add), "Add")
                .on_press(|s: &mut MenuTestState| s.presses += 1)
                .build(&theme),
        )
        .child(
            AppBarToggleButton::<MenuTestState>::new("toggle-me", icon(FluentIcon::Pin), "Pin")
                .on_toggle(|s: &mut MenuTestState, value| s.toggles.push(value))
                .build(&theme),
        )
        .child(
            AppBarButton::<MenuTestState>::new("disabled-me", icon(FluentIcon::Delete), "Delete")
                .disabled(true)
                .on_press(|s: &mut MenuTestState| s.disabled_presses += 1)
                .build(&theme),
        )
}

#[test]
fn app_bar_button_and_toggle_callbacks_and_disabled_behavior_work() {
    let mut rt = Runtime::new(
        MenuTestState::default(),
        app_bar_interaction_view,
        (260.0, 160.0),
        Env::new(true, 1.0),
    );
    rt.frame(0.0);
    click(&mut rt, "press-me");
    click(&mut rt, "toggle-me");
    click(&mut rt, "disabled-me");
    assert_eq!(rt.state.presses, 1);
    assert_eq!(rt.state.toggles, vec![true]);
    assert_eq!(rt.state.disabled_presses, 0);
}

fn command_bar_view(s: &MenuTestState, _: &mut Cx<MenuTestState>) -> El {
    let theme = WinUiTheme::dark();
    let mut overlays = OverlayLayer::new();
    let bar = CommandBar::<MenuTestState>::new(theme)
        .key("cmd")
        .content(el().key("cmd-content").size(72.0, 24.0))
        .primary_commands(vec![
            CommandBarItem::button(
                "add",
                icon(FluentIcon::Add),
                "Add",
                |s: &mut MenuTestState| {
                    s.presses += 1;
                },
            ),
            CommandBarItem::toggle(
                "bold",
                icon(FluentIcon::Font),
                "Bold",
                true,
                |s: &mut MenuTestState, value| s.toggles.push(value),
            ),
            CommandBarItem::separator(),
            CommandBarItem::button("share", icon(FluentIcon::Share), "Share", |_| {}),
        ])
        .secondary_commands(vec![
            CommandBarItem::button(
                "settings",
                icon(FluentIcon::Settings),
                "Settings",
                |s: &mut MenuTestState| s.settings += 1,
            )
            .with_shortcut("Ctrl+,"),
            CommandBarItem::toggle(
                "pin",
                icon(FluentIcon::Pin),
                "Pin to top",
                true,
                |s: &mut MenuTestState, value| s.toggles.push(value),
            ),
        ])
        .overflow_open(s.open)
        .on_overflow_toggle(|s: &mut MenuTestState| {
            s.open = !s.open;
            s.overflow_toggles += 1;
        })
        .on_overflow_dismiss(|s: &mut MenuTestState| {
            s.open = false;
            s.dismisses += 1;
        })
        .build(&mut overlays);

    winui_root(&theme, col().w_full().h_full().child(bar), overlays)
}

#[test]
fn command_bar_hosts_primary_commands_and_mounts_overflow_menu() {
    let initial = MenuTestState {
        open: true,
        ..MenuTestState::default()
    };
    let mut rt = Runtime::new(
        initial,
        command_bar_view,
        (560.0, 240.0),
        Env::new(true, 1.0),
    );
    rt.frame(0.0);
    rt.frame(1.0 / 60.0);

    assert_eq!(rect(&rt, "cmd")[3], 40.0);
    assert_eq!(rect(&rt, "add")[3], 36.0);
    assert_size(rect(&rt, "cmd-overflow-button"), 40.0, 36.0);
    assert!(rt.presented("cmd-overflow-light-dismiss").is_some());
    assert!(rt.presented("cmd-overflow-menu").is_some());
    assert!(rt.presented("cmd-overflow-menu-settings").is_some());
    assert!(rt.presented("cmd-overflow-menu-pin").is_some());

    click(&mut rt, "cmd-overflow-menu-settings");
    assert_eq!(rt.state.settings, 1);
    assert_eq!(rt.state.dismisses, 1);
    assert!(!rt.state.open);
    rt.frame(1.0 / 60.0);
    rt.settle_all();
    rt.frame(1.0 / 60.0);
    assert!(rt.presented("cmd-overflow-menu").is_none());

    click(&mut rt, "cmd-overflow-button");
    assert_eq!(rt.state.overflow_toggles, 1);
    assert!(rt.state.open);
    rt.frame(1.0 / 60.0);
    assert!(rt.presented("cmd-overflow-menu").is_some());
}

fn command_bar_flyout_view(s: &MenuTestState, _: &mut Cx<MenuTestState>) -> El {
    let theme = WinUiTheme::dark();
    let mut overlays = OverlayLayer::new();
    CommandBarFlyout::<MenuTestState>::new(theme)
        .key("cbf")
        .primary_commands(vec![
            CommandBarItem::button(
                "cut",
                icon(FluentIcon::Cut),
                "Cut",
                |s: &mut MenuTestState| {
                    s.flyout_invocations += 1;
                },
            ),
            CommandBarItem::button(
                "copy",
                icon(FluentIcon::Copy),
                "Copy",
                |s: &mut MenuTestState| {
                    s.flyout_invocations += 1;
                },
            ),
            CommandBarItem::button("paste", icon(FluentIcon::Paste), "Paste", |_| {}),
            CommandBarItem::button("share", icon(FluentIcon::Share), "Share", |_| {}),
            CommandBarItem::button("delete", icon(FluentIcon::Delete), "Delete", |_| {}),
        ])
        .secondary_commands(vec![
            CommandBarItem::button(
                "select-all",
                icon(FluentIcon::CheckboxComposite),
                "Select all",
                |s: &mut MenuTestState| s.flyout_invocations += 1,
            )
            .with_shortcut("Ctrl+A"),
            CommandBarItem::button(
                "disabled-command",
                icon(FluentIcon::Remove),
                "Disabled command",
                |s: &mut MenuTestState| s.disabled_presses += 1,
            )
            .disabled(true),
        ])
        .expanded(s.open)
        .on_expand_toggle(|s: &mut MenuTestState| s.open = !s.open)
        .on_dismiss(|s: &mut MenuTestState| {
            s.open = false;
            s.dismisses += 1;
        })
        .mount("anchor", &mut overlays);

    winui_root(
        &theme,
        el().w_full()
            .h_full()
            .child(el().key("anchor").absolute(160.0, 110.0).size(120.0, 32.0)),
        overlays,
    )
}

#[test]
fn command_bar_flyout_mounts_compact_toolbar_and_expanded_secondary_menu() {
    let initial = MenuTestState {
        open: true,
        ..MenuTestState::default()
    };
    let mut rt = Runtime::new(
        initial,
        command_bar_flyout_view,
        (520.0, 320.0),
        Env::new(true, 1.0),
    );
    rt.frame(0.0);
    rt.frame(1.0 / 60.0);

    assert!(rt.presented("cbf-light-dismiss").is_some());
    assert!(rt.presented("cbf").is_some());
    assert_size(rect(&rt, "cut"), 40.0, 36.0);
    assert_size(rect(&rt, "copy"), 40.0, 36.0);
    assert_eq!(rect(&rt, "cbf-secondary-divider")[3], 1.0);
    assert!(rt.presented("cbf-secondary-select-all").is_some());

    click(&mut rt, "cbf-secondary-select-all");
    assert_eq!(rt.state.flyout_invocations, 1);
    assert_eq!(rt.state.dismisses, 1);
}

fn menu_bar_view(s: &MenuTestState, _: &mut Cx<MenuTestState>) -> El {
    let theme = WinUiTheme::light();
    let mut overlays = OverlayLayer::new();
    let file = MenuBarItem::new("File")
        .key("file-trigger")
        .entry(
            MenuBarEntry::item("save", "Save", |s: &mut MenuTestState| {
                s.menu_invocations += 1;
            })
            .with_icon(icon(FluentIcon::Save))
            .with_shortcut("Ctrl+S"),
        )
        .entry(MenuBarEntry::toggle(
            "autosave",
            "AutoSave",
            true,
            |s: &mut MenuTestState, value| s.toggles.push(value),
        ))
        .entry(MenuBarEntry::radio(
            "sort-name",
            "Sort by name",
            true,
            |s: &mut MenuTestState| s.menu_invocations += 1,
        ))
        .entry(MenuBarEntry::separator())
        .entry(
            MenuBarEntry::item("disabled-save", "Save as copy", |s: &mut MenuTestState| {
                s.disabled_presses += 1;
            })
            .disabled(true),
        );
    let edit = MenuBarItem::new("Edit")
        .key("edit-trigger")
        .entry(MenuBarEntry::item("undo", "Undo", |_| {}).with_shortcut("Ctrl+Z"));

    let bar = MenuBar::<MenuTestState>::new(theme)
        .key("mb")
        .items(vec![file, edit])
        .open_menu(s.menu_open)
        .on_menu_toggle(|s: &mut MenuTestState, index| {
            s.menu_open = if s.menu_open == Some(index) {
                None
            } else {
                Some(index)
            };
        })
        .on_dismiss(|s: &mut MenuTestState| {
            s.menu_open = None;
            s.dismisses += 1;
        })
        .build(&mut overlays);

    winui_root(&theme, col().w_full().h_full().child(bar), overlays)
}

#[test]
fn menu_bar_renders_triggers_and_mounts_open_dropdown_entries() {
    let initial = MenuTestState {
        menu_open: Some(0),
        ..MenuTestState::default()
    };
    let mut rt = Runtime::new(initial, menu_bar_view, (520.0, 300.0), Env::new(false, 1.0));
    rt.frame(0.0);
    rt.frame(1.0 / 60.0);

    assert_eq!(rect(&rt, "mb")[3], 32.0);
    assert_eq!(rect(&rt, "file-trigger")[3], 32.0);
    assert_eq!(rect(&rt, "edit-trigger")[3], 32.0);
    assert!(rt.presented("mb-menu-0-light-dismiss").is_some());
    assert!(rt.presented("mb-menu-0").is_some());
    assert!(rt.presented("mb-menu-0-save").is_some());
    assert!(rt.presented("mb-menu-0-autosave").is_some());
    assert!(rt.presented("mb-menu-0-sort-name").is_some());
    assert!(rt.presented("mb-menu-0-separator-3").is_some());
    assert!(rt.presented("mb-menu-0-disabled-save").is_some());

    click(&mut rt, "mb-menu-0-save");
    assert_eq!(rt.state.menu_invocations, 1);
    assert_eq!(rt.state.dismisses, 1);
    assert_eq!(rt.state.menu_open, None);
    rt.frame(1.0 / 60.0);
    rt.settle_all();
    rt.frame(1.0 / 60.0);
    assert!(rt.presented("mb-menu-0").is_none());
}

fn swipe_items() -> (Vec<SwipeItem<MenuTestState>>, Vec<SwipeItem<MenuTestState>>) {
    let theme = WinUiTheme::dark();
    (
        vec![
            SwipeItem::new(
                "delete",
                "Delete",
                theme.colors.system_critical,
                |s: &mut MenuTestState| s.swipe_invocations += 1,
            )
            .icon(icon(FluentIcon::Delete)),
        ],
        vec![
            SwipeItem::new(
                "archive",
                "Archive",
                theme.colors.accent_fill_default,
                |s: &mut MenuTestState| s.swipe_invocations += 1,
            )
            .icon(icon(FluentIcon::Folder)),
        ],
    )
}

fn swipe_view(s: &MenuTestState, _: &mut Cx<MenuTestState>) -> El {
    let theme = WinUiTheme::dark();
    let (left, right) = swipe_items();
    let swipe = SwipeControl::<MenuTestState>::new(theme)
        .key("swipe")
        .width(240.0)
        .height(48.0)
        .content(
            el().key("swipe-body")
                .size(240.0, 48.0)
                .fill(theme.colors.control_fill_default),
        )
        .left_items(left)
        .right_items(right)
        .revealed_side(s.revealed)
        .on_reveal(|s: &mut MenuTestState, side| s.revealed = side)
        .build();
    col().w_full().h_full().child(swipe)
}

#[test]
fn swipe_control_reveals_left_and_right_action_strips_in_static_state() {
    let initial = MenuTestState {
        revealed: Some(SwipeSide::Left),
        ..MenuTestState::default()
    };
    let mut rt = Runtime::new(initial, swipe_view, (260.0, 80.0), Env::new(true, 1.0));
    rt.frame(0.0);
    rt.settle_all();

    assert_size(rect(&rt, "swipe"), 240.0, 48.0);
    assert_size(rect(&rt, "swipe-left-actions"), 76.0, 48.0);
    assert_size(rect(&rt, "swipe-right-actions"), 76.0, 48.0);
    assert!((rect(&rt, "swipe-content")[0] - 76.0).abs() < 0.01);
}

#[test]
fn swipe_control_pointer_swipe_reveals_actions_and_invocation_closes() {
    let mut rt = Runtime::new(
        MenuTestState::default(),
        swipe_view,
        (260.0, 80.0),
        Env::new(true, 1.0),
    );
    rt.frame(0.0);

    rt.pointer_down(120.0, 24.0);
    rt.frame(1.0 / 60.0);
    rt.pointer_move(190.0, 24.0);
    rt.frame(1.0 / 60.0);
    rt.pointer_up(190.0, 24.0);
    rt.frame(1.0 / 60.0);
    assert_eq!(rt.state.revealed, Some(SwipeSide::Left));
    rt.settle_all();

    click(&mut rt, "swipe-left-item-delete");
    assert_eq!(rt.state.swipe_invocations, 1);
    assert_eq!(rt.state.revealed, None);
}

fn full_theme_matrix_view(s: &ThemeCase, _: &mut Cx<ThemeCase>) -> El {
    let theme = s.theme;
    let mut overlays = OverlayLayer::new();
    let command_bar = CommandBar::<ThemeCase>::new(theme)
        .key("matrix-cmd")
        .primary_command(CommandBarItem::button(
            "matrix-add",
            icon(FluentIcon::Add),
            "Add",
            |_| {},
        ))
        .secondary_command(
            CommandBarItem::button(
                "matrix-settings",
                icon(FluentIcon::Settings),
                "Settings",
                |_| {},
            )
            .with_shortcut("Ctrl+,"),
        )
        .overflow_open(true)
        .build(&mut overlays);

    let menu_bar = MenuBar::<ThemeCase>::new(theme)
        .key("matrix-mb")
        .item(
            MenuBarItem::new("File").entry(
                MenuBarEntry::item("matrix-save", "Save", |_| {})
                    .with_icon(icon(FluentIcon::Save))
                    .with_shortcut("Ctrl+S"),
            ),
        )
        .open_menu(Some(0))
        .build(&mut overlays);

    let flyout = CommandBarFlyout::<ThemeCase>::new(theme)
        .key("matrix-cbf")
        .primary_command(CommandBarItem::button(
            "matrix-copy",
            icon(FluentIcon::Copy),
            "Copy",
            |_| {},
        ))
        .secondary_command(CommandBarItem::button(
            "matrix-select-all",
            icon(FluentIcon::CheckboxComposite),
            "Select all",
            |_| {},
        ))
        .expanded(true)
        .build_surface();

    let swipe = SwipeControl::<ThemeCase>::new(theme)
        .key("matrix-swipe")
        .width(180.0)
        .height(44.0)
        .content(
            el().key("matrix-swipe-content")
                .size(180.0, 44.0)
                .fill(theme.colors.control_fill_default),
        )
        .left_item(
            SwipeItem::new(
                "matrix-delete",
                "Delete",
                theme.colors.system_critical,
                |_| {},
            )
            .icon(icon(FluentIcon::Delete)),
        )
        .revealed_side(Some(SwipeSide::Left))
        .build();

    winui_root(
        &theme,
        col()
            .w_full()
            .h_full()
            .child(command_bar)
            .child(menu_bar)
            .child(flyout)
            .child(swipe),
        overlays,
    )
}

#[test]
fn command_flyout_menu_bar_and_swipe_mount_across_all_theme_schemes() {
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
            full_theme_matrix_view,
            (560.0, 560.0),
            Env::new(theme.mode.is_dark(), 1.0),
        );
        rt.frame(0.0);
        rt.frame(1.0 / 60.0);

        assert!(rt.presented("matrix-cmd-overflow-menu").is_some());
        assert!(
            rt.presented("matrix-cmd-overflow-menu-matrix-settings")
                .is_some()
        );
        assert!(rt.presented("matrix-mb-menu-0").is_some());
        assert!(rt.presented("matrix-mb-menu-0-matrix-save").is_some());
        assert!(rt.presented("matrix-cbf").is_some());
        assert!(
            rt.presented("matrix-cbf-secondary-matrix-select-all")
                .is_some()
        );
        assert!(
            rt.presented("matrix-swipe-left-item-matrix-delete")
                .is_some()
        );
    }
}
