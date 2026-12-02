use rune::{Color, Cx, El, Env, Key, KeyEvent, Mods, Runtime, Tx, col, el};
use winui_icons::FluentIcon;
use winui_tokens::{AccentPalette, HighContrastScheme, WinUiTheme};

use winui_controls_core::{IconSource, OverlayLayer, winui_root};

use crate::dialogs::{MenuFlyout, MenuFlyoutEntry};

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

fn keypress<S>(rt: &mut Runtime<S>, key: Key) {
    rt.key(KeyEvent {
        key,
        mods: Mods::default(),
    });
    rt.frame(1.0 / 60.0);
    rt.frame(1.0 / 60.0);
}

fn focus_key<S>(rt: &mut Runtime<S>, key: &str) {
    rt.update(|_, tx| tx.focus(key, true));
    rt.frame(1.0 / 60.0);
    rt.frame(1.0 / 60.0);
}

fn focused<S>(rt: &Runtime<S>) -> Option<String> {
    rt.presented_focus_key().map(str::to_owned)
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

    assert_eq!(rect(&rt, "cmd")[3], 48.0);
    assert_eq!(rect(&rt, "add")[3], 36.0);
    assert_size(rect(&rt, "cmd-overflow-button"), 40.0, 48.0);
    assert!(rt.presented("cmd-overflow-light-dismiss").is_some());
    assert!(rt.presented("cmd-overflow-menu").is_some());
    assert!(rt.presented("cmd-overflow-menu-settings").is_some());
    assert!(rt.presented("cmd-overflow-menu-pin").is_some());
    let overflow_surface = rect(&rt, "cmd-overflow-menu");
    let overflow_row = rect(&rt, "cmd-overflow-menu-settings");
    assert!((overflow_row[0] - overflow_surface[0] - 4.0).abs() < 0.01);
    assert!(
        (overflow_surface[0] + overflow_surface[2] - overflow_row[0] - overflow_row[2] - 4.0).abs()
            < 0.01
    );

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

#[derive(Default)]
struct SpillState {
    open: bool,
    secondary: bool,
    presses: usize,
}

fn command_bar_spill_view(s: &SpillState, _: &mut Cx<SpillState>) -> El {
    let theme = WinUiTheme::dark();
    let mut overlays = OverlayLayer::new();
    let secondary = if s.secondary {
        vec![CommandBarItem::button(
            "settings",
            icon(FluentIcon::Settings),
            "Settings",
            |_: &mut SpillState| {},
        )]
    } else {
        Vec::new()
    };
    let bar = CommandBar::<SpillState>::new(theme)
        .key("spill")
        .primary_commands(vec![
            CommandBarItem::button("one", icon(FluentIcon::Add), "One", |_: &mut SpillState| {}),
            CommandBarItem::button(
                "two",
                icon(FluentIcon::Edit),
                "Two",
                |_: &mut SpillState| {},
            ),
            CommandBarItem::button(
                "three",
                icon(FluentIcon::Share),
                "Three",
                |s: &mut SpillState| s.presses += 1,
            ),
            CommandBarItem::button(
                "four",
                icon(FluentIcon::Delete),
                "Four",
                |_: &mut SpillState| {},
            ),
        ])
        .secondary_commands(secondary)
        .max_visible_primary(2)
        .overflow_open(s.open)
        .build(&mut overlays);
    winui_root(&theme, col().w_full().h_full().child(bar), overlays)
}

fn spill_runtime(secondary: bool) -> Runtime<SpillState> {
    let mut rt = Runtime::new(
        SpillState {
            open: true,
            secondary,
            presses: 0,
        },
        command_bar_spill_view,
        (520.0, 240.0),
        Env::new(true, 1.0),
    );
    rt.frame(0.0);
    rt.frame(1.0 / 60.0);
    rt
}

#[test]
fn command_bar_spills_excess_primary_commands_into_overflow_above_secondary_commands() {
    let mut rt = spill_runtime(true);
    assert!(rt.presented("one").is_some());
    assert!(rt.presented("two").is_some());
    assert!(rt.presented("three").is_none());
    assert!(rt.presented("spill-overflow-menu-three").is_some());
    assert!(rt.presented("spill-overflow-menu-four").is_some());
    assert!(rt.presented("spill-overflow-menu-separator-2").is_some());
    assert!(rt.presented("spill-overflow-menu-settings").is_some());
    assert!(
        rect(&rt, "spill-overflow-menu-four")[1] < rect(&rt, "spill-overflow-menu-settings")[1],
        "spilled primary commands must precede secondary commands"
    );

    click(&mut rt, "spill-overflow-menu-three");
    assert_eq!(rt.state.presses, 1);

    let rt = spill_runtime(false);
    assert!(rt.presented("spill-overflow-button").is_some());
    assert!(rt.presented("spill-overflow-menu-three").is_some());
    assert!(rt.presented("spill-overflow-menu-separator-2").is_none());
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
    let flyout_surface = rect(&rt, "cbf");
    let primary = rect(&rt, "cbf-primary");
    assert!((primary[0] - flyout_surface[0] - 4.0).abs() < 0.01);
    assert!((primary[1] - flyout_surface[1] - 2.0).abs() < 0.01);
    let expand = rect(&rt, "cbf-expand-button");
    assert!((primary[0] + primary[2] - expand[0] - expand[2]).abs() < 0.01);
    let secondary_row = rect(&rt, "cbf-secondary-select-all");
    assert!((secondary_row[0] - flyout_surface[0] - 4.0).abs() < 0.01);
    assert!(
        (flyout_surface[0] + flyout_surface[2] - secondary_row[0] - secondary_row[2] - 4.0).abs()
            < 0.01
    );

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

    assert_eq!(rect(&rt, "mb")[3], 40.0);
    assert_eq!(rect(&rt, "file-trigger")[3], 32.0);
    assert_eq!(rect(&rt, "edit-trigger")[3], 32.0);
    assert!((rect(&rt, "file-trigger")[1] - rect(&rt, "mb")[1] - 4.0).abs() < 0.01);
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

#[derive(Default)]
struct LaneMenuState {
    mode: usize,
}

fn lane_menu_view(s: &LaneMenuState, _: &mut Cx<LaneMenuState>) -> El {
    let theme = WinUiTheme::light();
    let mut overlays = OverlayLayer::new();
    let entries: Vec<MenuBarEntry<LaneMenuState>> = match s.mode {
        0 => vec![
            MenuBarEntry::item("new", "New", |_: &mut LaneMenuState| {}),
            MenuBarEntry::item("open", "Open", |_: &mut LaneMenuState| {}),
        ],
        1 => vec![
            MenuBarEntry::item("save", "Save", |_: &mut LaneMenuState| {})
                .with_icon(icon(FluentIcon::Save)),
            MenuBarEntry::item("plain", "Plain", |_: &mut LaneMenuState| {}),
        ],
        _ => vec![
            MenuBarEntry::item("plain", "Plain", |_: &mut LaneMenuState| {}),
            MenuBarEntry::toggle(
                "toggle",
                "Toggle",
                false,
                |_: &mut LaneMenuState, _: bool| {},
            ),
        ],
    };
    let bar = MenuBar::<LaneMenuState>::new(theme)
        .key("lane")
        .item(
            MenuBarItem::new("File")
                .key("lane-trigger")
                .entries(entries),
        )
        .open_menu(Some(0))
        .build(&mut overlays);
    winui_root(&theme, col().w_full().h_full().child(bar), overlays)
}

fn lane_runtime(mode: usize) -> Runtime<LaneMenuState> {
    let mut rt = Runtime::new(
        LaneMenuState { mode },
        lane_menu_view,
        (420.0, 260.0),
        Env::new(false, 1.0),
    );
    rt.frame(0.0);
    rt.frame(1.0 / 60.0);
    rt
}

#[test]
fn menu_rows_reserve_leading_lane_only_when_menu_has_icons_or_marks() {
    let rt = lane_runtime(0);
    assert!(rt.presented("lane-menu-0-new-leading").is_none());
    assert!(rt.presented("lane-menu-0-open-leading").is_none());
    let surface = rect(&rt, "lane-menu-0");
    let row = rect(&rt, "lane-menu-0-new");
    assert!(
        (row[0] - surface[0] - 4.0).abs() < 0.01,
        "row left inset must be exactly the item margin: surface={surface:?} row={row:?}"
    );
    assert!(
        (surface[0] + surface[2] - row[0] - row[2] - 4.0).abs() < 0.01,
        "row right inset must be exactly the item margin: surface={surface:?} row={row:?}"
    );

    let rt = lane_runtime(1);
    assert!(rt.presented("lane-menu-0-save-leading").is_some());
    assert!(rt.presented("lane-menu-0-plain-leading").is_some());

    let rt = lane_runtime(2);
    assert!(rt.presented("lane-menu-0-plain-leading").is_some());
    assert!(rt.presented("lane-menu-0-toggle-leading").is_some());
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

fn inactive_swipe_action_view(_: &MenuTestState, _: &mut Cx<MenuTestState>) -> El {
    let theme = WinUiTheme::dark();
    let item = SwipeItem::<MenuTestState>::new(
        "hidden-delete",
        "Delete",
        theme.colors.system_critical,
        |s: &mut MenuTestState| s.swipe_invocations += 1,
    );
    let hidden_action = swipe_control::swipe_item_element::<MenuTestState>(
        item,
        "swipe-hit-test",
        SwipeSide::Left,
        0,
        76.0,
        &theme,
        None,
        true,
        false,
    )
    .absolute(0.0, 0.0);

    el().key("swipe-hit-test-root")
        .size(100.0, 50.0)
        .child(
            el().key("underlay")
                .absolute(0.0, 0.0)
                .size(100.0, 50.0)
                .fill(theme.colors.control_fill_default)
                .hit()
                .on_press(|s: &mut MenuTestState| s.presses += 1),
        )
        .child(hidden_action)
}

#[test]
fn inactive_swipe_actions_do_not_hit_test_or_invoke() {
    let mut rt = Runtime::new(
        MenuTestState::default(),
        inactive_swipe_action_view,
        (120.0, 70.0),
        Env::new(true, 1.0),
    );
    rt.frame(0.0);

    click(&mut rt, "underlay");
    assert_eq!(rt.state.presses, 1);
    assert_eq!(rt.state.swipe_invocations, 0);
}

#[test]
fn swipe_control_tracks_pointer_drag_live_and_springs_back_below_threshold() {
    let mut rt = Runtime::new(
        MenuTestState::default(),
        swipe_view,
        (260.0, 80.0),
        Env::new(true, 1.0),
    );
    rt.frame(0.0);

    rt.pointer_down(120.0, 24.0);
    rt.frame(1.0 / 60.0);
    rt.pointer_move(150.0, 24.0);
    rt.frame(1.0 / 60.0);
    let dragged = rect(&rt, "swipe-content")[0];
    assert!(
        (dragged - 30.0).abs() < 1.0,
        "content should follow the pointer before the reveal threshold: x={dragged}"
    );
    assert_eq!(rt.state.revealed, None);

    rt.pointer_up(150.0, 24.0);
    rt.frame(1.0 / 60.0);
    assert_eq!(rt.state.revealed, None);
    rt.settle_all();
    rt.frame(1.0 / 60.0);
    assert!(rect(&rt, "swipe-content")[0].abs() < 0.01);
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

#[test]
fn menu_bar_dropdown_arrows_wrap_home_end_and_enter_invokes() {
    let initial = MenuTestState {
        menu_open: Some(0),
        ..MenuTestState::default()
    };
    let mut rt = Runtime::new(initial, menu_bar_view, (520.0, 300.0), Env::new(false, 1.0));
    rt.frame(0.0);
    rt.frame(1.0 / 60.0);

    focus_key(&mut rt, "file-trigger");
    assert_eq!(focused(&rt).as_deref(), Some("file-trigger"));

    // Down on the trigger of an already-open menu highlights its first item.
    keypress(&mut rt, Key::Down);
    assert_eq!(focused(&rt).as_deref(), Some("mb-menu-0-save"));

    keypress(&mut rt, Key::Down);
    assert_eq!(focused(&rt).as_deref(), Some("mb-menu-0-autosave"));
    keypress(&mut rt, Key::Down);
    assert_eq!(focused(&rt).as_deref(), Some("mb-menu-0-sort-name"));
    // Wraps past the separator and the disabled row back to the first item.
    keypress(&mut rt, Key::Down);
    assert_eq!(focused(&rt).as_deref(), Some("mb-menu-0-save"));
    keypress(&mut rt, Key::Up);
    assert_eq!(focused(&rt).as_deref(), Some("mb-menu-0-sort-name"));

    keypress(&mut rt, Key::End);
    assert_eq!(focused(&rt).as_deref(), Some("mb-menu-0-sort-name"));
    keypress(&mut rt, Key::Home);
    assert_eq!(focused(&rt).as_deref(), Some("mb-menu-0-save"));

    keypress(&mut rt, Key::Enter);
    assert_eq!(rt.state.menu_invocations, 1);
    assert_eq!(rt.state.menu_open, None);
    rt.settle_all();
    rt.frame(1.0 / 60.0);
    assert!(rt.presented("mb-menu-0").is_none());
    assert_eq!(focused(&rt).as_deref(), Some("file-trigger"));
}

#[test]
fn menu_bar_arrows_switch_the_open_dropdown_and_escape_dismisses() {
    let initial = MenuTestState {
        menu_open: Some(0),
        ..MenuTestState::default()
    };
    let mut rt = Runtime::new(initial, menu_bar_view, (520.0, 300.0), Env::new(false, 1.0));
    rt.frame(0.0);
    rt.frame(1.0 / 60.0);

    focus_key(&mut rt, "file-trigger");
    keypress(&mut rt, Key::Down);
    assert_eq!(focused(&rt).as_deref(), Some("mb-menu-0-save"));

    // Right inside the open dropdown switches to the next top-level menu.
    keypress(&mut rt, Key::Right);
    assert_eq!(rt.state.menu_open, Some(1));
    assert!(rt.presented("mb-menu-1").is_some());
    assert_eq!(focused(&rt).as_deref(), Some("mb-menu-1-undo"));

    // Left switches back to the previous menu's first item.
    keypress(&mut rt, Key::Left);
    assert_eq!(rt.state.menu_open, Some(0));
    assert!(rt.presented("mb-menu-0").is_some());
    assert_eq!(focused(&rt).as_deref(), Some("mb-menu-0-save"));

    // Escape dismisses the dropdown and returns focus to the trigger.
    keypress(&mut rt, Key::Escape);
    assert_eq!(rt.state.menu_open, None);
    assert_eq!(rt.state.dismisses, 1);
    rt.settle_all();
    rt.frame(1.0 / 60.0);
    assert!(rt.presented("mb-menu-0").is_none());
    assert_eq!(focused(&rt).as_deref(), Some("file-trigger"));
}

#[test]
fn command_bar_overflow_arrows_wrap_enter_invokes_and_escape_dismisses() {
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

    focus_key(&mut rt, "cmd-overflow-button");
    keypress(&mut rt, Key::Down);
    assert_eq!(focused(&rt).as_deref(), Some("cmd-overflow-menu-settings"));
    keypress(&mut rt, Key::Down);
    assert_eq!(focused(&rt).as_deref(), Some("cmd-overflow-menu-pin"));
    // Up/Down wrap through the overflow entries.
    keypress(&mut rt, Key::Down);
    assert_eq!(focused(&rt).as_deref(), Some("cmd-overflow-menu-settings"));
    keypress(&mut rt, Key::Up);
    assert_eq!(focused(&rt).as_deref(), Some("cmd-overflow-menu-pin"));
    keypress(&mut rt, Key::Home);
    assert_eq!(focused(&rt).as_deref(), Some("cmd-overflow-menu-settings"));

    // Enter invokes the highlighted command and closes the overflow.
    keypress(&mut rt, Key::Enter);
    assert_eq!(rt.state.settings, 1);
    assert!(!rt.state.open);
    assert_eq!(rt.state.dismisses, 1);
    rt.settle_all();
    rt.frame(1.0 / 60.0);
    assert_eq!(focused(&rt).as_deref(), Some("cmd-overflow-button"));

    // Reopen and Escape dismisses back to the ellipsis button.
    click(&mut rt, "cmd-overflow-button");
    assert!(rt.state.open);
    rt.frame(1.0 / 60.0);
    focus_key(&mut rt, "cmd-overflow-button");
    keypress(&mut rt, Key::Down);
    assert_eq!(focused(&rt).as_deref(), Some("cmd-overflow-menu-settings"));
    keypress(&mut rt, Key::Escape);
    assert!(!rt.state.open);
    assert_eq!(rt.state.dismisses, 2);
    rt.settle_all();
    rt.frame(1.0 / 60.0);
    assert_eq!(focused(&rt).as_deref(), Some("cmd-overflow-button"));
}

#[derive(Default)]
struct FlyoutNavState {
    open: bool,
    sub_open: bool,
    invocations: usize,
    dismisses: usize,
}

fn menu_flyout_nav_view(s: &FlyoutNavState, _: &mut Cx<FlyoutNavState>) -> El {
    let theme = WinUiTheme::dark();
    let mut overlays = OverlayLayer::new();
    if s.open {
        MenuFlyout::<FlyoutNavState>::new(theme)
            .key("mf")
            .item("copy", "Copy", |s: &mut FlyoutNavState| {
                s.invocations += 1;
                s.open = false;
            })
            .item("dup", "Duplicate", |s: &mut FlyoutNavState| {
                s.invocations += 1;
                s.open = false;
            })
            .separator()
            .toggle("wrap", "Word wrap", false, |_: &mut FlyoutNavState| {})
            .entry(
                MenuFlyoutEntry::sub_item("more", "More", |s: &mut FlyoutNavState| {
                    s.sub_open = true;
                })
                .submenu_focus("sub-rename"),
            )
            .entry(MenuFlyoutEntry::item("off", "Disabled", |_| {}).disabled(true))
            .on_dismiss(|s: &mut FlyoutNavState| {
                s.open = false;
                s.sub_open = false;
                s.dismisses += 1;
            })
            .mount("trigger", &mut overlays);
        if s.sub_open {
            MenuFlyout::<FlyoutNavState>::new(theme)
                .key("mf-sub")
                .submenu(true)
                .item("sub-rename", "Rename", |s: &mut FlyoutNavState| {
                    s.invocations += 1;
                    s.sub_open = false;
                    s.open = false;
                })
                .item("sub-delete", "Delete", |s: &mut FlyoutNavState| {
                    s.invocations += 1;
                    s.sub_open = false;
                    s.open = false;
                })
                .on_dismiss(|s: &mut FlyoutNavState| {
                    s.sub_open = false;
                })
                .mount("more", &mut overlays);
        }
    }
    winui_root(
        &theme,
        col().child(
            el().key("trigger")
                .size(120.0, 32.0)
                .role("button")
                .focusable(true)
                .press_on_return()
                .hit()
                .on_press_tx(|s: &mut FlyoutNavState, tx: &mut Tx| {
                    if !s.open {
                        s.open = true;
                        if tx.by_keys() {
                            tx.focus_when_shown("copy", true);
                        }
                    } else {
                        s.open = false;
                    }
                }),
        ),
        overlays,
    )
}

#[test]
fn menu_flyout_keyboard_open_arrows_submenu_and_escape() {
    let mut rt = Runtime::new(
        FlyoutNavState::default(),
        menu_flyout_nav_view,
        (420.0, 300.0),
        Env::new(true, 1.0),
    );
    rt.frame(0.0);
    rt.frame(1.0 / 60.0);

    // Enter on the trigger opens the flyout and focuses its first item.
    focus_key(&mut rt, "trigger");
    keypress(&mut rt, Key::Enter);
    assert!(rt.state.open);
    assert_eq!(focused(&rt).as_deref(), Some("copy"));

    keypress(&mut rt, Key::Down);
    assert_eq!(focused(&rt).as_deref(), Some("dup"));
    keypress(&mut rt, Key::Down);
    assert_eq!(focused(&rt).as_deref(), Some("wrap"));
    keypress(&mut rt, Key::Down);
    assert_eq!(focused(&rt).as_deref(), Some("more"));
    // Wraps past the disabled row back to the first item.
    keypress(&mut rt, Key::Down);
    assert_eq!(focused(&rt).as_deref(), Some("copy"));
    keypress(&mut rt, Key::Up);
    assert_eq!(focused(&rt).as_deref(), Some("more"));

    // Right opens the cascade submenu and focuses its first item.
    keypress(&mut rt, Key::Right);
    assert!(rt.state.sub_open);
    assert!(rt.presented("mf-sub").is_some());
    assert_eq!(focused(&rt).as_deref(), Some("sub-rename"));

    // Left closes the cascade back to the parent menu's subitem row.
    keypress(&mut rt, Key::Left);
    assert!(!rt.state.sub_open);
    rt.settle_all();
    rt.frame(1.0 / 60.0);
    assert!(rt.presented("mf-sub").is_none());
    assert_eq!(focused(&rt).as_deref(), Some("more"));

    // Reopen the cascade with Right, then Escape closes it the same way.
    keypress(&mut rt, Key::Right);
    assert!(rt.state.sub_open);
    assert_eq!(focused(&rt).as_deref(), Some("sub-rename"));
    keypress(&mut rt, Key::Escape);
    assert!(!rt.state.sub_open);
    rt.settle_all();
    rt.frame(1.0 / 60.0);
    assert_eq!(focused(&rt).as_deref(), Some("more"));

    // Escape on the parent flyout dismisses it and returns focus to the trigger.
    keypress(&mut rt, Key::Escape);
    assert!(!rt.state.open);
    assert_eq!(rt.state.dismisses, 1);
    rt.settle_all();
    rt.frame(1.0 / 60.0);
    assert!(rt.presented("mf").is_none());
    assert_eq!(focused(&rt).as_deref(), Some("trigger"));
}
