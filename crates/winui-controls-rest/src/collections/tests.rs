use rune::{Color, Cx, El, ElementInfo, Env, Key, KeyEvent, Mods, Runtime, col, el};
use winui_icons::FluentIcon;
use winui_tokens::{AccentPalette, HighContrastScheme, WinUiTheme};

use winui_controls_core::IconSource;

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

fn assert_close(actual: f32, expected: f32, what: &str) {
    assert!(
        (actual - expected).abs() < 0.01,
        "{what}: {actual} != {expected}"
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

fn element<S>(rt: &Runtime<S>, key: &str) -> ElementInfo {
    rt.elements()
        .into_iter()
        .find(|e| e.key.as_deref() == Some(key))
        .unwrap_or_else(|| panic!("missing element {key}"))
}

fn assert_color_close(actual: Color, expected: Color) {
    for (actual, expected, channel) in [
        (actual.r, expected.r, "r"),
        (actual.g, expected.g, "g"),
        (actual.b, expected.b, "b"),
        (actual.a, expected.a, "a"),
    ] {
        assert!(
            (actual - expected).abs() < 0.015,
            "channel {channel}: {actual:?} != {expected:?}"
        );
    }
}

fn tile(key: &str, width: f32, height: f32) -> El {
    el().key(key)
        .w_full()
        .h(height)
        .min_w(width.min(1.0))
        .fill(Color::TRANSPARENT)
}

#[derive(Default)]
struct ListState {
    selected: String,
    toggles: Vec<String>,
}

fn list_items() -> Vec<ListViewItem> {
    vec![
        ListViewItem::new("inbox", "Inbox").icon(IconSource::Fluent(FluentIcon::Mail)),
        ListViewItem::new("selected", "Selected item")
            .subtitle("Second line")
            .icon(IconSource::Fluent(FluentIcon::Checkmark)),
        ListViewItem::new("archive", "Archive").icon(IconSource::Fluent(FluentIcon::Folder)),
        ListViewItem::new("disabled", "Disabled item").disabled(true),
    ]
}

fn list_view(s: &ListState, _: &mut Cx<ListState>) -> El {
    let theme = WinUiTheme::dark();
    ListView::<ListState>::new("list")
        .width(240.0)
        .height(190.0)
        .items(list_items())
        .selected(s.selected.clone())
        .on_select(|s: &mut ListState, id| s.selected = id)
        .build(&theme)
}

#[test]
fn list_view_has_winui_item_geometry_selection_pill_and_callbacks() {
    let mut rt = Runtime::new(
        ListState {
            selected: "selected".into(),
            toggles: Vec::new(),
        },
        list_view,
        (240.0, 190.0),
        Env::new(true, 1.0),
    );
    rt.frame(0.0);

    let inbox = rect(&rt, "list-item-inbox");
    let selected = rect(&rt, "list-item-selected");
    assert_close(selected[0], 0.0, "selected x");
    assert_close(
        rect(&rt, "list-item-selected-visual")[0] - selected[0],
        5.0,
        "selection visual left inset",
    );
    assert_close(
        rect(&rt, "list-item-selected-visual")[3],
        36.0,
        "selection visual height",
    );
    assert_close(selected[1] - inbox[1], 40.0, "single-line row pitch");
    assert_close(inbox[3], 40.0, "single-line item height");
    assert_close(
        rect(&rt, "list-item-inbox-content")[0] - inbox[0],
        16.0,
        "item left padding",
    );
    assert!(
        selected[3] >= 40.0,
        "subtitle item height must respect the 40px minimum: {}",
        selected[3]
    );
    assert_size(
        rect(&rt, "list-item-selected-pill-host-indicator"),
        3.0,
        16.0,
    );
    assert_close(
        element(&rt, "list-item-selected-pill-host-indicator").radius,
        1.5,
        "selection pill radius",
    );
    assert!(rect(&rt, "list-item-archive")[1] > selected[1]);
    assert!(!element(&rt, "list-item-disabled").focusable);

    click(&mut rt, "list-item-archive");
    assert_eq!(rt.state.selected, "archive");
    assert!(
        rt.presented("list-item-archive-pill-host-indicator")
            .is_some()
    );

    let before = rt.state.selected.clone();
    keypress(&mut rt, Key::Enter);
    assert_eq!(
        rt.state.selected, before,
        "Enter activation should not panic or move selection"
    );

    click(&mut rt, "list-item-disabled");
    assert_eq!(rt.state.selected, "archive");
}

#[test]
fn list_view_keyboard_navigation_moves_selection_across_enabled_items() {
    let mut rt = Runtime::new(
        ListState::default(),
        list_view,
        (240.0, 190.0),
        Env::new(true, 1.0),
    );
    rt.frame(0.0);

    click(&mut rt, "list-item-inbox");
    assert_eq!(rt.state.selected, "inbox");
    keypress(&mut rt, Key::Down);
    assert_eq!(rt.state.selected, "selected");
    keypress(&mut rt, Key::Down);
    assert_eq!(rt.state.selected, "archive");
    keypress(&mut rt, Key::Down);
    assert_eq!(
        rt.state.selected, "archive",
        "Down at the end skips the disabled item and stays put"
    );
    keypress(&mut rt, Key::Up);
    assert_eq!(rt.state.selected, "selected");
    keypress(&mut rt, Key::End);
    assert_eq!(rt.state.selected, "archive");
    keypress(&mut rt, Key::Home);
    assert_eq!(rt.state.selected, "inbox");
}

fn multiple_list_view(s: &ListState, _: &mut Cx<ListState>) -> El {
    let theme = WinUiTheme::light();
    col()
        .child(
            ListView::<ListState>::new("multi-list")
                .width(240.0)
                .height(150.0)
                .items(list_items())
                .selection_mode(SelectionMode::Multiple)
                .selected_ids(s.toggles.clone())
                .on_toggle(|s: &mut ListState, id| {
                    if let Some(index) = s.toggles.iter().position(|existing| existing == &id) {
                        s.toggles.remove(index);
                    } else {
                        s.toggles.push(id);
                    }
                })
                .build(&theme),
        )
        .child(
            ListBox::<ListState>::new("list-box")
                .width(240.0)
                .height(130.0)
                .items(list_items())
                .selected(s.selected.clone())
                .on_select(|s: &mut ListState, id| s.selected = id)
                .build(&theme),
        )
}

#[test]
fn list_view_multiple_shows_checkboxes_and_listbox_is_compact_and_bordered() {
    let mut rt = Runtime::new(
        ListState::default(),
        multiple_list_view,
        (250.0, 270.0),
        Env::new(false, 1.0),
    );
    rt.frame(0.0);

    assert_size(rect(&rt, "multi-list-item-inbox-checkbox"), 20.0, 20.0);
    assert_close(
        rect(&rt, "multi-list-item-inbox")[3],
        40.0,
        "multiple row height",
    );
    click(&mut rt, "multi-list-item-archive");
    assert_eq!(rt.state.toggles, ["archive"]);
    assert_size(
        rect(&rt, "multi-list-item-archive-pill-host-indicator"),
        3.0,
        16.0,
    );

    assert_close(
        rect(&rt, "list-box-list-item-inbox")[3],
        32.0,
        "compact row height",
    );
    click(&mut rt, "list-box-list-item-archive");
    assert_eq!(rt.state.selected, "archive");
}

#[derive(Default)]
struct GridState {
    selected: String,
}

fn grid_view(s: &GridState, _: &mut Cx<GridState>) -> El {
    let theme = WinUiTheme::dark();
    GridView::<GridState>::new("grid")
        .width(320.0)
        .height(190.0)
        .columns(2)
        .gap(8.0)
        .items([
            GridViewItem::new("one", tile("tile-one", 1.0, 76.0)).selected(s.selected == "one"),
            GridViewItem::new("two", tile("tile-two", 1.0, 76.0)).selected(s.selected == "two"),
            GridViewItem::new("three", tile("tile-three", 1.0, 76.0))
                .selected(s.selected == "three"),
            GridViewItem::new("four", tile("tile-four", 1.0, 76.0)).selected(s.selected == "four"),
            GridViewItem::new("five", tile("tile-five", 1.0, 76.0)).disabled(true),
        ])
        .on_select(|s: &mut GridState, id| s.selected = id)
        .build(&theme)
}

#[test]
fn grid_view_lays_out_tiles_and_paints_accent_selection_badge() {
    let mut rt = Runtime::new(
        GridState {
            selected: "one".into(),
        },
        grid_view,
        (320.0, 190.0),
        Env::new(true, 1.0),
    );
    rt.frame(0.0);

    assert_size(rect(&rt, "grid-item-one-check"), 20.0, 20.0);
    assert!(rect(&rt, "grid-item-two")[0] > rect(&rt, "grid-item-one")[0]);
    assert_close(rect(&rt, "grid-item-one")[3], 76.0, "grid tile height");
    click(&mut rt, "grid-item-two");
    assert_eq!(rt.state.selected, "two");
    assert!(rt.presented("grid-item-two-check").is_some());

    keypress(&mut rt, Key::Right);
    assert_eq!(rt.state.selected, "three");
    keypress(&mut rt, Key::Left);
    assert_eq!(rt.state.selected, "two");
    keypress(&mut rt, Key::Down);
    assert_eq!(rt.state.selected, "four");
    keypress(&mut rt, Key::Up);
    assert_eq!(rt.state.selected, "two");
    keypress(&mut rt, Key::End);
    assert_eq!(
        rt.state.selected, "four",
        "End skips the disabled fifth tile"
    );
    keypress(&mut rt, Key::Home);
    assert_eq!(rt.state.selected, "one");
}

#[derive(Default)]
struct TreeState {
    expanded: bool,
    selected: String,
    toggles: usize,
}

fn tree_nodes(expanded: bool, selected: &str) -> Vec<TreeNode> {
    vec![
        TreeNode::branch(
            "work",
            "Work Documents",
            [
                TreeNode::new("spec", "XYZ Functional Spec")
                    .icon(IconSource::Fluent(FluentIcon::Document))
                    .selected(selected == "spec"),
                TreeNode::new("schedule", "Feature Schedule").disabled(true),
            ],
        )
        .icon(IconSource::Fluent(FluentIcon::Folder))
        .expanded(expanded)
        .selected(selected == "work"),
        TreeNode::branch(
            "personal",
            "Personal Documents",
            [TreeNode::new("contractor", "Contractor Contact Info")],
        )
        .icon(IconSource::Fluent(FluentIcon::Folder))
        .selected(selected == "personal"),
    ]
}

fn tree_view(s: &TreeState, _: &mut Cx<TreeState>) -> El {
    let theme = WinUiTheme::dark();
    TreeView::<TreeState>::new("tree")
        .width(320.0)
        .height(180.0)
        .nodes(tree_nodes(s.expanded, &s.selected))
        .on_select(|s: &mut TreeState, id| s.selected = id)
        .on_toggle_expand(|s: &mut TreeState, id| {
            if id == "work" {
                s.expanded = !s.expanded;
            }
            s.toggles += 1;
        })
        .build(&theme)
}

#[test]
fn tree_view_has_exact_hierarchy_geometry_selection_and_expand_callbacks() {
    let mut rt = Runtime::new(
        TreeState {
            expanded: true,
            selected: "work".into(),
            toggles: 0,
        },
        tree_view,
        (320.0, 180.0),
        Env::new(true, 1.0),
    );
    rt.frame(0.0);

    assert_close(rect(&rt, "tree-item-work")[3], 32.0, "tree row slot height");
    assert_size(rect(&rt, "tree-item-work-disclosure"), 40.0, 20.0);
    assert_size(rect(&rt, "tree-item-work-pill-host-indicator"), 3.0, 16.0);
    assert!(rt.presented("tree-item-spec").is_some());
    let parent_x = rect(&rt, "tree-item-work-disclosure")[0];
    let child_x = rect(&rt, "tree-item-spec-leaf-spacer")[0];
    assert_close(child_x - parent_x, 15.0, "depth indentation");
    assert_eq!(element(&rt, "tree-item-spec").level, Some(2));

    click(&mut rt, "tree-item-work-disclosure");
    rt.settle_all();
    rt.frame(1.0 / 60.0);
    assert_eq!(rt.state.toggles, 1);
    assert!(!rt.state.expanded);
    assert!(rt.presented("tree-item-spec").is_none());

    click(&mut rt, "tree-item-personal-disclosure");
    assert_eq!(rt.state.toggles, 2);
    assert_eq!(
        rt.state.selected, "work",
        "a non-selected node's chevron must not select the row"
    );

    click(&mut rt, "tree-item-work");
    assert_eq!(rt.state.selected, "work");
    assert_eq!(
        rt.state.toggles, 2,
        "row selection must not toggle expansion"
    );
}

#[test]
fn tree_view_keyboard_navigation_expands_collapses_and_moves_selection() {
    let mut rt = Runtime::new(
        TreeState {
            expanded: true,
            selected: "work".into(),
            toggles: 0,
        },
        tree_view,
        (320.0, 180.0),
        Env::new(true, 1.0),
    );
    rt.frame(0.0);

    click(&mut rt, "tree-item-work");
    keypress(&mut rt, Key::Down);
    assert_eq!(rt.state.selected, "spec");
    keypress(&mut rt, Key::Down);
    assert_eq!(
        rt.state.selected, "personal",
        "Down skips the disabled schedule node"
    );
    keypress(&mut rt, Key::Up);
    assert_eq!(rt.state.selected, "spec");
    keypress(&mut rt, Key::Left);
    assert_eq!(
        rt.state.toggles, 0,
        "Left on a leaf does not toggle anything"
    );
    keypress(&mut rt, Key::Up);
    assert_eq!(rt.state.selected, "work");
    keypress(&mut rt, Key::Left);
    assert_eq!(rt.state.toggles, 1);
    assert!(!rt.state.expanded);
    rt.settle_all();
    rt.frame(1.0 / 60.0);
    assert!(rt.presented("tree-item-spec").is_none());
    keypress(&mut rt, Key::Right);
    assert_eq!(rt.state.toggles, 2);
    assert!(rt.state.expanded);
    assert!(rt.presented("tree-item-spec").is_some());
}

#[derive(Default)]
struct FlipState {
    selected: usize,
    previous: usize,
    next: usize,
}

fn flip_view(s: &FlipState, _: &mut Cx<FlipState>) -> El {
    let theme = WinUiTheme::dark();
    FlipView::<FlipState>::new("flip")
        .width(300.0)
        .height(160.0)
        .selected(s.selected)
        .slides([
            el().key("slide-one")
                .w_full()
                .h_full()
                .fill(winui_tokens::rgb8(0x33, 0x44, 0x55)),
            el().key("slide-two")
                .w_full()
                .h_full()
                .fill(winui_tokens::rgb8(0x44, 0x33, 0x55)),
            el().key("slide-three")
                .w_full()
                .h_full()
                .fill(winui_tokens::rgb8(0x55, 0x44, 0x33)),
        ])
        .on_select(|s: &mut FlipState, index| s.selected = index)
        .on_previous(|s: &mut FlipState| s.previous += 1)
        .on_next(|s: &mut FlipState| s.next += 1)
        .build(&theme)
}

#[test]
fn flip_view_navigation_buttons_pips_and_bounds_are_correct() {
    assert_eq!(flip_view::adjacent_index(0, 3, false, false), None);
    assert_eq!(flip_view::adjacent_index(0, 3, false, true), Some(2));
    assert_eq!(flip_view::adjacent_index(2, 3, true, false), None);
    assert_eq!(flip_view::adjacent_index(2, 3, true, true), Some(0));
    assert_eq!(flip_view::adjacent_index(0, 0, true, true), None);

    let mut rt = Runtime::new(
        FlipState::default(),
        flip_view,
        (300.0, 160.0),
        Env::new(true, 1.0),
    );
    rt.frame(0.0);
    assert_size(rect(&rt, "flip-previous"), 20.0, 36.0);
    assert_size(rect(&rt, "flip-next"), 20.0, 36.0);
    assert!(!element(&rt, "flip-previous").focusable);
    assert_size(rect(&rt, "flip-pip-0"), 6.0, 6.0);
    assert_size(rect(&rt, "flip-pip-1"), 4.0, 4.0);

    click(&mut rt, "flip-next");
    assert_eq!(rt.state.selected, 1);
    assert_eq!(rt.state.next, 1);
    click(&mut rt, "flip-next");
    assert_eq!(rt.state.selected, 2);
    assert!(!element(&rt, "flip-next").focusable);
    click(&mut rt, "flip-next");
    assert_eq!(rt.state.selected, 2);
    assert_eq!(rt.state.next, 2);
    click(&mut rt, "flip-previous");
    assert_eq!(rt.state.selected, 1);
    assert_eq!(rt.state.previous, 1);
}

#[test]
fn items_repeater_vertical_horizontal_and_uniform_grid_layouts_are_correct() {
    fn view(_: &(), _: &mut Cx<()>) -> El {
        col()
            .padding(8.0)
            .gap(16.0)
            .child(
                ItemsRepeater::new("vertical")
                    .layout(RepeaterLayout::stack_vertical(6.0))
                    .items([
                        el().key("v0").size(40.0, 20.0),
                        el().key("v1").size(40.0, 20.0),
                    ])
                    .build(),
            )
            .child(
                ItemsRepeater::new("horizontal")
                    .layout(RepeaterLayout::stack_horizontal(7.0))
                    .items([
                        el().key("h0").size(30.0, 20.0),
                        el().key("h1").size(30.0, 20.0),
                    ])
                    .build(),
            )
            .child(
                ItemsRepeater::new("uniform")
                    .layout(RepeaterLayout::uniform_grid(100.0, 10.0))
                    .items([
                        el().key("u0").h(30.0).w_full(),
                        el().key("u1").h(30.0).w_full(),
                        el().key("u2").h(30.0).w_full(),
                    ])
                    .build(),
            )
    }
    let mut rt = Runtime::new((), view, (250.0, 260.0), Env::new(true, 1.0));
    rt.frame(0.0);
    assert_close(
        rect(&rt, "v1")[1] - rect(&rt, "v0")[1],
        26.0,
        "vertical pitch",
    );
    assert_close(
        rect(&rt, "h1")[0] - rect(&rt, "h0")[0],
        37.0,
        "horizontal pitch",
    );
    assert_close(
        rect(&rt, "u1")[0] - rect(&rt, "u0")[0],
        122.0,
        "uniform column pitch",
    );
    assert!(rect(&rt, "u2")[1] > rect(&rt, "u0")[1]);
}

#[derive(Default)]
struct ItemsState {
    selected: String,
}

fn items_view(s: &ItemsState, _: &mut Cx<ItemsState>) -> El {
    let theme = WinUiTheme::dark();
    ItemsView::<ItemsState>::new("items-view")
        .width(280.0)
        .height(150.0)
        .header_text("Items", &theme)
        .layout(RepeaterLayout::uniform_grid(120.0, 8.0))
        .items([
            ItemsViewItem::new("alpha", tile("alpha-tile", 1.0, 48.0)),
            ItemsViewItem::new("beta", tile("beta-tile", 1.0, 48.0)),
            ItemsViewItem::new("gamma", tile("gamma-tile", 1.0, 48.0)),
            ItemsViewItem::new("delta", tile("delta-tile", 1.0, 48.0)),
        ])
        .selected(s.selected.clone())
        .on_select(|s: &mut ItemsState, id| s.selected = id)
        .build(&theme)
}

#[test]
fn items_view_supports_header_selection_and_empty_state() {
    let mut rt = Runtime::new(
        ItemsState::default(),
        items_view,
        (280.0, 150.0),
        Env::new(true, 1.0),
    );
    rt.frame(0.0);
    assert!(rt.presented("items-view-header-text").is_some());
    click(&mut rt, "items-view-item-beta");
    assert_eq!(rt.state.selected, "beta");
    assert_size(
        rect(&rt, "items-view-item-beta-pill-host-indicator"),
        3.0,
        16.0,
    );

    keypress(&mut rt, Key::Right);
    assert_eq!(rt.state.selected, "gamma");
    keypress(&mut rt, Key::Left);
    assert_eq!(rt.state.selected, "beta");
    keypress(&mut rt, Key::Down);
    assert_eq!(rt.state.selected, "delta");
    keypress(&mut rt, Key::Up);
    assert_eq!(rt.state.selected, "beta");
    keypress(&mut rt, Key::End);
    assert_eq!(rt.state.selected, "delta");
    keypress(&mut rt, Key::Home);
    assert_eq!(rt.state.selected, "alpha");

    fn empty_view(_: &ItemsState, _: &mut Cx<ItemsState>) -> El {
        let theme = WinUiTheme::dark();
        ItemsView::<ItemsState>::new("empty-items")
            .width(200.0)
            .empty_text("Nothing here", &theme)
            .build(&theme)
    }
    let mut empty = Runtime::new(
        ItemsState::default(),
        empty_view,
        (200.0, 100.0),
        Env::new(true, 1.0),
    );
    empty.frame(0.0);
    assert!(empty.presented("empty-items-empty").is_some());
    assert!(empty.presented("empty-items-empty-text").is_some());
}

#[derive(Default)]
struct DataGridState {
    selected: String,
    sorts: Vec<(String, SortDirection)>,
}

fn grid_text(content: &str, theme: &WinUiTheme) -> El {
    data_grid_text_cell(content.to_string(), theme)
}

fn data_grid_view(s: &DataGridState, _: &mut Cx<DataGridState>) -> El {
    let theme = WinUiTheme::dark();
    DataGrid::<DataGridState>::new("data-grid")
        .width(320.0)
        .height(180.0)
        .columns([
            DataGridColumn::flex("name", "Name", 1.0).sortable(true),
            DataGridColumn::fixed("size", "Size", 80.0).sortable(true),
        ])
        .rows([
            DataGridRow::new("alpha")
                .cell(grid_text("Alpha", &theme).key("alpha-name-text"))
                .cell(grid_text("12 KB", &theme)),
            DataGridRow::new("beta")
                .cell(grid_text("Beta", &theme))
                .cell(grid_text("18 KB", &theme))
                .selected(s.selected == "beta"),
            DataGridRow::new("gamma")
                .cell(grid_text("Gamma", &theme))
                .cell(grid_text("7 KB", &theme))
                .selected(s.selected == "gamma"),
        ])
        .sort(Some("name".into()), SortDirection::Ascending)
        .on_select(|s: &mut DataGridState, id| s.selected = id)
        .on_sort(|s: &mut DataGridState, column, direction| {
            s.sorts.push((column, direction));
        })
        .build(&theme)
}

#[test]
fn data_grid_has_sticky_header_rows_sorting_selection_and_accent_pill() {
    let mut rt = Runtime::new(
        DataGridState {
            selected: "beta".into(),
            sorts: Vec::new(),
        },
        data_grid_view,
        (320.0, 180.0),
        Env::new(true, 1.0),
    );
    rt.frame(0.0);

    assert_close(rect(&rt, "data-grid-header")[3], 36.0, "header height");
    assert_close(rect(&rt, "data-grid-row-alpha")[3], 36.0, "row height");
    assert_close(
        rect(&rt, "data-grid-header-name")[2],
        240.0,
        "flex header width",
    );
    assert_close(
        rect(&rt, "data-grid-header-size")[2],
        80.0,
        "fixed header width",
    );
    assert_close(
        rect(&rt, "data-grid-header-name-content")[0],
        rect(&rt, "alpha-name-text")[0],
        "first-column header/body text x alignment",
    );
    assert!(rt.presented("data-grid-sort-name").is_some());
    assert_size(
        rect(&rt, "data-grid-row-beta-pill-host-indicator"),
        3.0,
        16.0,
    );

    click(&mut rt, "data-grid-header-name");
    assert_eq!(
        rt.state.sorts,
        [("name".to_string(), SortDirection::Descending)]
    );
    click(&mut rt, "data-grid-header-size");
    assert_eq!(
        rt.state.sorts,
        [
            ("name".to_string(), SortDirection::Descending),
            ("size".to_string(), SortDirection::Ascending),
        ]
    );
    click(&mut rt, "data-grid-row-gamma");
    assert_eq!(rt.state.selected, "gamma");
}

#[derive(Clone, Copy)]
struct ThemeCase {
    theme: WinUiTheme,
}

fn matrix_view(s: &ThemeCase, _: &mut Cx<ThemeCase>) -> El {
    let theme = s.theme;
    col()
        .padding(8.0)
        .gap(8.0)
        .child(
            ListView::<ThemeCase>::new("theme-list")
                .width(220.0)
                .height(88.0)
                .items([
                    ListViewItem::new("one", "One"),
                    ListViewItem::new("two", "Two"),
                ])
                .selected("one")
                .build(&theme),
        )
        .child(
            GridView::<ThemeCase>::new("theme-grid")
                .width(220.0)
                .height(88.0)
                .columns(2)
                .item(GridViewItem::new("one", tile("theme-grid-one", 1.0, 56.0)).selected(true))
                .item(GridViewItem::new("two", tile("theme-grid-two", 1.0, 56.0)))
                .build(&theme),
        )
        .child(
            TreeView::<ThemeCase>::new("theme-tree")
                .width(220.0)
                .height(80.0)
                .nodes([
                    TreeNode::branch("root", "Root", [TreeNode::new("leaf", "Leaf")])
                        .expanded(true)
                        .selected(true),
                ])
                .build(&theme),
        )
        .child(
            FlipView::<ThemeCase>::new("theme-flip")
                .width(220.0)
                .height(80.0)
                .slides([
                    el().key("flip-a").w_full().h_full(),
                    el().key("flip-b").w_full().h_full(),
                ])
                .build(&theme),
        )
        .child(
            ItemsView::<ThemeCase>::new("theme-items")
                .width(220.0)
                .height(86.0)
                .layout(RepeaterLayout::stack_vertical(2.0))
                .item(ItemsViewItem::new("one", tile("theme-item-one", 1.0, 28.0)))
                .selected("one")
                .build(&theme),
        )
        .child(
            DataGrid::<ThemeCase>::new("theme-data-grid")
                .width(220.0)
                .height(92.0)
                .column(DataGridColumn::flex("name", "Name", 1.0).sortable(true))
                .row(
                    DataGridRow::new("row")
                        .cell(data_grid_text_cell("Row", &theme))
                        .selected(true),
                )
                .sort(Some("name".into()), SortDirection::Ascending)
                .build(&theme),
        )
}

#[test]
fn all_collection_controls_mount_across_light_dark_dynamic_accent_and_high_contrast() {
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
            matrix_view,
            (240.0, 590.0),
            Env::new(theme.mode.is_dark(), 1.0),
        );
        rt.frame(0.0);
        assert!(rt.presented("theme-list-item-one").is_some());
        assert!(rt.presented("theme-grid-item-one-check").is_some());
        assert!(rt.presented("theme-tree-item-leaf").is_some());
        assert!(rt.presented("theme-flip-next").is_some());
        assert!(rt.presented("theme-items-item-one").is_some());
        assert!(rt.presented("theme-data-grid-row-row").is_some());
        assert_size(
            rect(&rt, "theme-list-item-one-pill-host-indicator"),
            3.0,
            16.0,
        );
        assert_color_close(
            element(&rt, "theme-list-item-one-pill-host-indicator").fill,
            theme.colors.accent_fill_default,
        );
    }
}
