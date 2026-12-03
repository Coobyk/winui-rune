use rune::{Color, Cx, El, ElementInfo, Env, Runtime, col, el, text};
use winui_icons::FluentIcon;
use winui_tokens::{AccentPalette, HighContrastScheme, WinUiTheme};

use winui_controls_core::IconSource;

use super::*;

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

fn text_element<S>(rt: &Runtime<S>, text: &str) -> ElementInfo {
    rt.elements()
        .into_iter()
        .find(|entry| entry.text.as_deref() == Some(text))
        .unwrap_or_else(|| panic!("missing text {text}"))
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
            (actual - expected).abs() < 0.015,
            "channel {channel}: {actual:?} != {expected:?}"
        );
    }
}

fn assert_rect(actual: [f32; 4], expected: [f32; 4]) {
    for index in 0..4 {
        assert!(
            (actual[index] - expected[index]).abs() < 0.01,
            "rect {actual:?} != {expected:?} at {index}"
        );
    }
}

fn assert_size(actual: [f32; 4], width: f32, height: f32) {
    assert!(
        (actual[2] - width).abs() < 0.01 && (actual[3] - height).abs() < 0.01,
        "size {:?} != [{width}, {height}]",
        &actual[2..]
    );
}

fn click<S>(rt: &mut Runtime<S>, key: &str) {
    let r = rect(rt, key);
    let (x, y) = (r[0] + r[2] * 0.5, r[1] + r[3] * 0.5);
    rt.pointer_down(x, y);
    rt.pointer_up(x, y);
    rt.frame(1.0 / 60.0);
}

fn settle<S>(rt: &mut Runtime<S>) {
    for _ in 0..240 {
        if !rt.frame(1.0 / 60.0) {
            break;
        }
    }
}

fn nav_items(expanded: bool) -> Vec<NavItem> {
    vec![
        NavItem::item("home", "Home", Some(IconSource::Fluent(FluentIcon::Home))),
        NavItem::item(
            "library",
            "Library",
            Some(IconSource::Fluent(FluentIcon::Library)),
        ),
        NavItem::group(
            "favorites",
            "Favorites",
            Some(IconSource::Fluent(FluentIcon::Favorite)),
            vec![NavItem::item(
                "favorite-recent",
                "Recent",
                Some(IconSource::Fluent(FluentIcon::Clock)),
            )],
            expanded,
        ),
        NavItem::Separator,
        NavItem::Header("System".into()),
        NavItem::item(
            "settings",
            "Settings",
            Some(IconSource::Fluent(FluentIcon::Settings)),
        ),
    ]
}

fn footer_items() -> Vec<NavItem> {
    vec![
        NavItem::item(
            "account",
            "Account",
            Some(IconSource::Fluent(FluentIcon::Person)),
        ),
        NavItem::item("help", "Help", Some(IconSource::Fluent(FluentIcon::Help))),
    ]
}

#[derive(Default)]
struct NavState {
    selected: String,
    pane_open: bool,
    group_expanded: bool,
    group_toggles: usize,
    pane_toggles: usize,
    backs: usize,
}

impl NavState {
    fn new() -> Self {
        Self {
            selected: "home".into(),
            pane_open: true,
            group_expanded: true,
            group_toggles: 0,
            pane_toggles: 0,
            backs: 0,
        }
    }
}

fn wire_navigation_view(
    s: &NavState,
    theme: WinUiTheme,
    mode: PaneDisplayMode,
) -> NavigationView<NavState> {
    NavigationView::new(theme)
        .key("nav")
        .pane_display_mode(mode)
        .pane_open(s.pane_open)
        .pane_title("North Star")
        .back_button(true)
        .search_box(
            el().key("nav-search-box")
                .fill(winui_tokens::rgb8(0x33, 0x33, 0x33)),
        )
        .items(nav_items(s.group_expanded))
        .footer_items(footer_items())
        .selected(s.selected.clone())
        .header("North Star")
        .content(
            el().key("nav-page")
                .fill(winui_tokens::rgb8(0x22, 0x22, 0x22)),
        )
        .on_select(|s: &mut NavState, id| s.selected = id)
        .on_toggle_pane(|s: &mut NavState| {
            s.pane_open = !s.pane_open;
            s.pane_toggles += 1;
        })
        .on_toggle_group(|s: &mut NavState, id| {
            if id == "favorites" {
                s.group_expanded = !s.group_expanded;
            }
            s.group_toggles += 1;
        })
        .on_back(|s: &mut NavState| s.backs += 1)
}

fn expanded_nav_view(s: &NavState, _: &mut Cx<NavState>) -> El {
    wire_navigation_view(s, WinUiTheme::dark(), PaneDisplayMode::Left).build()
}

#[test]
fn navigation_view_left_expanded_layout_items_footer_and_callbacks() {
    let mut rt = Runtime::new(
        NavState::new(),
        expanded_nav_view,
        (760.0, 500.0),
        Env::new(true, 1.0),
    );
    rt.frame(0.0);

    assert_rect(rect(&rt, "nav"), [0.0, 0.0, 760.0, 500.0]);
    assert_rect(rect(&rt, "nav-pane"), [0.0, 0.0, 320.0, 500.0]);
    assert_rect(rect(&rt, "nav-content-host"), [320.0, 0.0, 440.0, 500.0]);
    assert_rect(rect(&rt, "nav-pane-header"), [0.0, 5.5, 320.0, 40.0]);
    assert_rect(rect(&rt, "nav-search-area"), [0.0, 45.5, 320.0, 40.0]);
    assert_rect(rect(&rt, "nav-search-box"), [16.0, 49.5, 288.0, 32.0]);
    // Item buttons span the 320 pane minus the symmetric 4 px `NavigationViewItemButtonMargin`
    // horizontal edges; the content presenter inside is inset a further 4 px left / 8 px right.
    assert_size(rect(&rt, "nav-item-home"), 312.0, 36.0);
    assert_size(rect(&rt, "nav-selection-pill"), 3.0, 16.0);
    assert!(rt.presented("nav-item-favorite-recent").is_some());
    assert!(rect(&rt, "nav-item-help")[1] > 440.0);
    // Separators use the native 0,3,0,4 margin around the 1 px line: 8 px tall slot.
    assert_size(rect(&rt, "nav-separator-main-0-3"), 320.0, 8.0);

    click(&mut rt, "nav-item-library");
    assert_eq!(rt.state.selected, "library");
    assert_eq!(rt.state.group_toggles, 0);

    click(&mut rt, "nav-item-favorites");
    assert_eq!(rt.state.group_toggles, 1);
    assert!(!rt.state.group_expanded);
    settle(&mut rt);
    assert!(rt.presented("nav-item-favorite-recent").is_none());

    click(&mut rt, "nav-pane-toggle");
    assert_eq!(rt.state.pane_toggles, 1);
    assert!(!rt.state.pane_open);
    settle(&mut rt);
    assert_size(rect(&rt, "nav-pane"), 48.0, 500.0);

    click(&mut rt, "nav-back");
    assert_eq!(rt.state.backs, 1);
}

fn compact_nav_view(s: &NavState, _: &mut Cx<NavState>) -> El {
    let mut state = NavState {
        selected: s.selected.clone(),
        pane_open: false,
        group_expanded: s.group_expanded,
        group_toggles: s.group_toggles,
        pane_toggles: s.pane_toggles,
        backs: s.backs,
    };
    state.pane_open = s.pane_open;
    wire_navigation_view(&state, WinUiTheme::light(), PaneDisplayMode::LeftCompact).build()
}

#[test]
fn navigation_view_compact_uses_48px_rail_and_search_icon() {
    let initial = NavState {
        pane_open: false,
        ..NavState::new()
    };
    let mut rt = Runtime::new(
        initial,
        compact_nav_view,
        (620.0, 420.0),
        Env::new(false, 1.0),
    );
    rt.frame(0.0);
    assert_size(rect(&rt, "nav-pane"), 48.0, 420.0);
    assert_rect(rect(&rt, "nav-content-host"), [48.0, 0.0, 572.0, 420.0]);
    assert!(rt.presented("nav-compact-search").is_some());
    assert!(rt.presented("nav-search-box").is_none());
    assert_size(rect(&rt, "nav-item-home"), 40.0, 36.0);

    click(&mut rt, "nav-compact-search");
    assert!(rt.state.pane_open);
    settle(&mut rt);
    assert_rect(rect(&rt, "nav-pane"), [0.0, 0.0, 320.0, 420.0]);
    assert_rect(rect(&rt, "nav-content-host"), [48.0, 0.0, 572.0, 420.0]);
    assert_rect(rect(&rt, "nav-pane-inline-space"), [0.0, 0.0, 48.0, 420.0]);
    assert_rect(rect(&rt, "nav-light-dismiss"), [0.0, 0.0, 620.0, 420.0]);
    assert_eq!(shadow_count(&rt, "nav-pane"), 2);
    assert_eq!(
        element(&rt, "nav-pane").border_color,
        Some(WinUiTheme::light().colors.surface_stroke_flyout)
    );

    click(&mut rt, "nav-item-library");
    assert_eq!(rt.state.selected, "library");

    rt.pointer_down(500.0, 210.0);
    rt.pointer_up(500.0, 210.0);
    rt.frame(1.0 / 60.0);
    assert!(!rt.state.pane_open);
}

fn minimal_closed_nav_view(s: &NavState, _: &mut Cx<NavState>) -> El {
    let mut state = NavState::new();
    state.pane_open = s.pane_open;
    state.selected = s.selected.clone();
    state.group_expanded = s.group_expanded;
    wire_navigation_view(&state, WinUiTheme::dark(), PaneDisplayMode::LeftMinimal).build()
}

#[test]
fn navigation_view_left_minimal_closed_reopens_and_open_overlays_content() {
    let initial = NavState {
        pane_open: false,
        ..NavState::new()
    };
    let mut rt = Runtime::new(
        initial,
        minimal_closed_nav_view,
        (620.0, 420.0),
        Env::new(true, 1.0),
    );
    rt.frame(0.0);
    assert_size(rect(&rt, "nav-pane"), 0.0, 420.0);
    assert_rect(rect(&rt, "nav-content-host"), [0.0, 0.0, 620.0, 420.0]);
    assert!(rt.presented("nav-minimal-header").is_some());
    assert!(rt.presented("nav-pane-toggle").is_some());

    click(&mut rt, "nav-pane-toggle");
    assert!(rt.state.pane_open);
    settle(&mut rt);
    assert_rect(rect(&rt, "nav-pane"), [0.0, 0.0, 320.0, 420.0]);
    assert_rect(rect(&rt, "nav-content-host"), [0.0, 0.0, 620.0, 420.0]);
    assert_rect(rect(&rt, "nav-light-dismiss"), [0.0, 0.0, 620.0, 420.0]);
    assert_eq!(shadow_count(&rt, "nav-pane"), 2);
    assert_eq!(
        element(&rt, "nav-pane").border_color,
        Some(WinUiTheme::dark().colors.surface_stroke_flyout)
    );

    rt.pointer_down(500.0, 210.0);
    rt.pointer_up(500.0, 210.0);
    rt.frame(1.0 / 60.0);
    assert!(!rt.state.pane_open);
    settle(&mut rt);
    assert_size(rect(&rt, "nav-pane"), 0.0, 420.0);
    assert!(rt.presented("nav-pane-toggle").is_some());

    assert_eq!(
        NavigationView::<()>::pane_width(PaneDisplayMode::LeftMinimal, false),
        0.0
    );
    assert_eq!(
        NavigationView::<()>::pane_width(PaneDisplayMode::LeftMinimal, true),
        0.0
    );
    assert_eq!(
        NavigationView::<()>::pane_width(PaneDisplayMode::Left, true),
        320.0
    );
    assert_eq!(
        NavigationView::<()>::pane_width(PaneDisplayMode::LeftCompact, true),
        48.0
    );
}

fn top_nav_view(s: &NavState, _: &mut Cx<NavState>) -> El {
    wire_navigation_view(s, WinUiTheme::dark(), PaneDisplayMode::Top).build()
}

#[test]
fn navigation_view_top_mode_uses_48px_strip_and_horizontal_pill() {
    let mut rt = Runtime::new(
        NavState::new(),
        top_nav_view,
        (720.0, 420.0),
        Env::new(true, 1.0),
    );
    rt.frame(0.0);
    assert_rect(rect(&rt, "nav-pane"), [0.0, 0.0, 720.0, 48.0]);
    assert_rect(rect(&rt, "nav-content-host"), [0.0, 48.0, 720.0, 372.0]);
    assert_size(rect(&rt, "nav-top-pill"), 16.0, 3.0);
    let item = rect(&rt, "nav-item-home");
    let pill = rect(&rt, "nav-top-pill");
    assert!(
        ((pill[1] + pill[3]) - (item[1] + item[3])).abs() < 0.01,
        "top selection pill {pill:?} is not flush with item bottom {item:?}"
    );

    click(&mut rt, "nav-item-library");
    assert_eq!(rt.state.selected, "library");
}

#[derive(Default)]
struct TabsState {
    selected: String,
    closed: Vec<String>,
    added: usize,
}

impl TabsState {
    fn new() -> Self {
        Self {
            selected: "overview".into(),
            closed: Vec::new(),
            added: 0,
        }
    }
}

fn tab_items() -> Vec<TabItem> {
    vec![
        TabItem::new("overview", "Overview").closable(false),
        TabItem::new("controls", "Controls"),
        TabItem::new("tokens", "Tokens"),
    ]
}

fn tabs_view(s: &TabsState, _: &mut Cx<TabsState>) -> El {
    TabView::new(WinUiTheme::dark())
        .key("tabs")
        .tabs(tab_items())
        .selected(s.selected.clone())
        .add_button(true)
        .content(el().key("tab-page"))
        .on_select(|s: &mut TabsState, id| s.selected = id)
        .on_close(|s: &mut TabsState, id| s.closed.push(id))
        .on_add(|s: &mut TabsState| s.added += 1)
        .build()
}

#[test]
fn tab_view_geometry_select_close_and_add_callbacks() {
    let mut rt = Runtime::new(
        TabsState::new(),
        tabs_view,
        (640.0, 240.0),
        Env::new(true, 1.0),
    );
    rt.frame(0.0);
    assert_rect(rect(&rt, "tabs-strip"), [0.0, 0.0, 640.0, 40.0]);
    assert_rect(rect(&rt, "tabs-bottom-seam"), [0.0, 39.0, 640.0, 1.0]);
    assert_color_close(element(&rt, "tabs-bottom-seam").fill, Color::TRANSPARENT);
    assert_eq!(element(&rt, "tabs-items").scroll_axes, [true, false]);
    let selected = rect(&rt, "tabs-tab-overview");
    assert_eq!(selected[1], 8.0);
    assert_size(selected, selected[2], 32.0);
    assert!(selected[2] >= 100.0 && selected[2] <= 240.01);
    // Every closable tab keeps its close button in the layout, whether selected or not;
    // the non-closable "overview" tab never gets one.
    assert_size(rect(&rt, "tabs-tab-tokens-close"), 32.0, 24.0);
    assert_size(rect(&rt, "tabs-tab-tokens-close-inner"), 16.0, 16.0);
    assert_size(rect(&rt, "tabs-tab-controls-close"), 32.0, 24.0);
    assert!(rt.presented("tabs-tab-overview-close").is_none());
    assert_size(rect(&rt, "tabs-add"), 32.0, 24.0);
    assert_rect(rect(&rt, "tabs-content-panel"), [0.0, 40.0, 640.0, 200.0]);
    // The content surface shares the selected tab fill so header and page are continuous.
    assert_color_close(
        element(&rt, "tabs-content-panel").fill,
        element(&rt, "tabs-tab-overview").fill,
    );
    assert!(rt.presented("tab-page").is_some());
    assert!(rt.presented("tabs-divider-1").is_some());
    // The selected tab carries the 1,1,1,0 selected border in the surface stroke brush;
    // unselected tabs keep the uniform 1 px inset with a transparent brush.
    let selected_chrome = element(&rt, "tabs-tab-overview");
    assert_eq!(
        selected_chrome.border_color,
        Some(WinUiTheme::dark().colors.surface_stroke_default)
    );
    assert_color_close(
        element(&rt, "tabs-tab-controls").border_color.unwrap(),
        Color::TRANSPARENT,
    );

    click(&mut rt, "tabs-tab-controls");
    assert_eq!(rt.state.selected, "controls");
    assert!(rt.presented("tabs-tab-controls-close").is_some());
    assert!(rt.presented("tabs-tab-tokens-close").is_some());

    click(&mut rt, "tabs-tab-tokens");
    assert_eq!(rt.state.selected, "tokens");
    assert_size(rect(&rt, "tabs-tab-tokens-close"), 32.0, 24.0);
    click(&mut rt, "tabs-tab-tokens-close");
    assert_eq!(rt.state.closed, vec!["tokens"]);

    click(&mut rt, "tabs-add");
    assert_eq!(rt.state.added, 1);
}

fn many_tabs_view(_: &TabsState, _: &mut Cx<TabsState>) -> El {
    TabView::<TabsState>::new(WinUiTheme::dark())
        .key("many-tabs")
        .tabs(
            (0..8)
                .map(|index| TabItem::new(format!("tab-{index}"), format!("Tab {index}")))
                .collect(),
        )
        .selected("tab-0")
        .add_button(true)
        .content(el())
        .build()
}

#[test]
fn tab_view_overflowing_tabs_keep_minimum_width_inside_horizontal_scroll() {
    let mut rt = Runtime::new(
        TabsState::new(),
        many_tabs_view,
        (420.0, 160.0),
        Env::new(true, 1.0),
    );
    rt.frame(0.0);
    assert_eq!(element(&rt, "many-tabs-items").scroll_axes, [true, false]);
    for index in 0..4 {
        let tab = rect(&rt, &format!("many-tabs-tab-tab-{index}"));
        assert!(
            tab[2] >= 100.0,
            "tab {index} squished below minimum width: {tab:?}"
        );
    }
}

#[derive(Default)]
struct BreadcrumbState {
    clicks: Vec<usize>,
}

fn breadcrumb_view(_: &BreadcrumbState, _: &mut Cx<BreadcrumbState>) -> El {
    BreadcrumbBar::new(WinUiTheme::light())
        .key("crumbs")
        .items(vec![
            "Home".into(),
            "Library".into(),
            "WinUI".into(),
            "Controls".into(),
        ])
        .on_item_clicked(|s: &mut BreadcrumbState, index| s.clicks.push(index))
        .build()
}

#[test]
fn breadcrumb_bar_clicks_intermediate_items_but_not_current_item() {
    let mut rt = Runtime::new(
        BreadcrumbState::default(),
        breadcrumb_view,
        (420.0, 60.0),
        Env::new(false, 1.0),
    );
    rt.frame(0.0);
    assert_size(
        rect(&rt, "crumbs-item-3"),
        rect(&rt, "crumbs-item-3")[2],
        26.0,
    );
    let theme = WinUiTheme::light();
    for label in ["Home", "Library", "Controls"] {
        let text = text_element(&rt, label);
        assert_eq!(text.text_style.unwrap().weight, 400.0);
        assert_color_close(text.text_color.unwrap(), theme.colors.text_primary);
    }

    let library = rect(&rt, "crumbs-item-1");
    rt.pointer_move(library[0] + library[2] * 0.5, library[1] + library[3] * 0.5);
    settle(&mut rt);
    assert_color_close(
        text_element(&rt, "Library").text_color.unwrap(),
        theme.colors.text_secondary,
    );

    click(&mut rt, "crumbs-item-1");
    assert_eq!(rt.state.clicks, vec![1]);
    click(&mut rt, "crumbs-item-3");
    assert_eq!(rt.state.clicks, vec![1]);
}

#[derive(Default)]
struct SelectorState {
    selected: String,
}

impl SelectorState {
    fn new() -> Self {
        Self {
            selected: "recent".into(),
        }
    }
}

fn selector_items() -> Vec<SelectorBarItem> {
    vec![
        SelectorBarItem::new("recent", "Recent").icon(IconSource::Fluent(FluentIcon::Clock)),
        SelectorBarItem::new("shared", "Shared").icon(IconSource::Fluent(FluentIcon::Share)),
        SelectorBarItem::new("favorites", "Favorites")
            .icon(IconSource::Fluent(FluentIcon::Favorite)),
        SelectorBarItem::new("disabled", "Disabled").enabled(false),
    ]
}

fn selector_view(s: &SelectorState, _: &mut Cx<SelectorState>) -> El {
    SelectorBar::new(WinUiTheme::dark())
        .key("selector")
        .items(selector_items())
        .selected(s.selected.clone())
        .on_select(|s: &mut SelectorState, id| s.selected = id)
        .build()
}

#[test]
fn selector_bar_has_exact_pill_geometry_and_selects_enabled_items() {
    let mut rt = Runtime::new(
        SelectorState::new(),
        selector_view,
        (520.0, 80.0),
        Env::new(true, 1.0),
    );
    rt.frame(0.0);
    assert_size(rect(&rt, "selector-selection-pill"), 16.0, 3.0);
    assert_size(
        rect(&rt, "selector-item-recent"),
        rect(&rt, "selector-item-recent")[2],
        40.0,
    );
    let theme = WinUiTheme::dark();
    let selected_text = text_element(&rt, "Recent");
    assert_eq!(selected_text.text_style.unwrap().weight, 400.0);
    assert_color_close(selected_text.text_color.unwrap(), theme.colors.text_primary);
    assert_color_close(
        text_element(&rt, "Shared").text_color.unwrap(),
        theme.colors.text_primary,
    );

    let shared = rect(&rt, "selector-item-shared");
    rt.pointer_move(shared[0] + shared[2] * 0.5, shared[1] + shared[3] * 0.5);
    settle(&mut rt);
    assert_color_close(
        element(&rt, "selector-item-shared").fill,
        Color::TRANSPARENT,
    );
    assert_color_close(
        text_element(&rt, "Shared").text_color.unwrap(),
        theme.colors.text_secondary,
    );

    click(&mut rt, "selector-item-shared");
    assert_eq!(rt.state.selected, "shared");
    click(&mut rt, "selector-item-disabled");
    assert_eq!(rt.state.selected, "shared");
}

#[derive(Default)]
struct PivotState {
    selected: String,
}

impl PivotState {
    fn new() -> Self {
        Self {
            selected: "one".into(),
        }
    }
}

fn pivot_view(s: &PivotState, _: &mut Cx<PivotState>) -> El {
    Pivot::new(WinUiTheme::dark())
        .key("pivot")
        .title("Pivot title")
        .items(vec![
            PivotItem::new("one", "First", el().key("pivot-page-one")),
            PivotItem::new("two", "Second", el().key("pivot-page-two")),
        ])
        .selected(s.selected.clone())
        .on_select(|s: &mut PivotState, id| s.selected = id)
        .build()
}

#[test]
fn pivot_renders_subtitle_headers_underline_and_selected_content() {
    let mut rt = Runtime::new(
        PivotState::new(),
        pivot_view,
        (500.0, 220.0),
        Env::new(true, 1.0),
    );
    rt.frame(0.0);
    assert_size(rect(&rt, "pivot-headers"), 500.0, 48.0);
    let pill = rect(&rt, "pivot-selection-pill");
    assert_eq!(pill[3], 3.0);
    assert_eq!(pill[2], rect(&rt, "pivot-header-one")[2] - 24.0);
    assert!(rt.presented("pivot-content-one").is_some());
    assert!(rt.presented("pivot-page-one").is_some());
    assert!(rt.presented("pivot-page-two").is_none());

    click(&mut rt, "pivot-header-two");
    assert_eq!(rt.state.selected, "two");
    settle(&mut rt);
    assert!(rt.presented("pivot-content-two").is_some());
    assert!(rt.presented("pivot-content-one").is_none());
    assert!(rt.presented("pivot-page-two").is_some());
}

#[derive(Default)]
struct PipsState {
    page: usize,
}

fn pips_view(s: &PipsState, _: &mut Cx<PipsState>) -> El {
    PipsPager::new(WinUiTheme::dark())
        .key("pips")
        .number_of_pages(8)
        .selected_page(s.page)
        .max_visible_pips(5)
        .navigation_buttons(true)
        .on_page_changed(|s: &mut PipsState, page| s.page = page)
        .build()
}

#[test]
fn pips_pager_windows_pips_invokes_pages_and_chevrons() {
    assert_eq!(visible_pip_range(8, 5, 0), 0..5);
    assert_eq!(visible_pip_range(8, 5, 4), 2..7);
    assert_eq!(visible_pip_range(8, 5, 7), 3..8);
    assert_eq!(visible_pip_range(3, 5, 1), 0..3);
    assert_eq!(visible_pip_range(0, 5, 0), 0..0);

    let mut rt = Runtime::new(
        PipsState { page: 4 },
        pips_view,
        (300.0, 60.0),
        Env::new(true, 1.0),
    );
    rt.frame(0.0);
    assert!(rt.presented("pips-pip-0").is_none());
    assert!(rt.presented("pips-pip-1").is_none());
    for page in 2..=6 {
        assert_size(rect(&rt, &format!("pips-pip-{page}")), 12.0, 24.0);
    }
    assert!(rt.presented("pips-pip-7").is_none());

    click(&mut rt, "pips-pip-5");
    assert_eq!(rt.state.page, 5);
    click(&mut rt, "pips-next");
    assert_eq!(rt.state.page, 6);
    click(&mut rt, "pips-previous");
    assert_eq!(rt.state.page, 5);
}

fn vertical_pips_view(s: &PipsState, _: &mut Cx<PipsState>) -> El {
    PipsPager::new(WinUiTheme::light())
        .key("vpips")
        .number_of_pages(4)
        .selected_page(s.page)
        .orientation(winui_controls_core::Orientation::Vertical)
        .navigation_buttons(true)
        .on_page_changed(|s: &mut PipsState, page| s.page = page)
        .build()
}

#[test]
fn pips_pager_vertical_targets_match_winui_orientation() {
    let mut rt = Runtime::new(
        PipsState { page: 1 },
        vertical_pips_view,
        (80.0, 200.0),
        Env::new(false, 1.0),
    );
    rt.frame(0.0);
    assert_size(rect(&rt, "vpips-pip-0"), 24.0, 12.0);
    assert_size(rect(&rt, "vpips-previous"), 24.0, 24.0);
    assert_size(rect(&rt, "vpips-next"), 24.0, 24.0);
}

fn default_pips_view(s: &PipsState, _: &mut Cx<PipsState>) -> El {
    PipsPager::<PipsState>::new(WinUiTheme::dark())
        .key("default-pips")
        .number_of_pages(4)
        .selected_page(s.page)
        .build()
}

#[test]
fn pips_pager_hides_navigation_buttons_by_default() {
    let mut rt = Runtime::new(
        PipsState { page: 1 },
        default_pips_view,
        (180.0, 60.0),
        Env::new(true, 1.0),
    );
    rt.frame(0.0);
    assert!(rt.presented("default-pips-previous").is_none());
    assert!(rt.presented("default-pips-next").is_none());
    assert!(rt.presented("default-pips-pip-0").is_some());
}

fn empty_window_pips_view(_: &PipsState, _: &mut Cx<PipsState>) -> El {
    PipsPager::<PipsState>::new(WinUiTheme::dark())
        .key("empty-pips")
        .number_of_pages(8)
        .selected_page(4)
        .max_visible_pips(0)
        .build()
}

#[test]
fn pips_pager_zero_max_visible_pips_is_an_empty_window() {
    assert_eq!(visible_pip_range(8, 0, 4), 0..0);
    let mut rt = Runtime::new(
        PipsState::default(),
        empty_window_pips_view,
        (180.0, 60.0),
        Env::new(true, 1.0),
    );
    rt.frame(0.0);
    assert!(rt.presented("empty-pips").is_some());
    assert!(rt.presented("empty-pips-pip-0").is_none());
    assert!(rt.presented("empty-pips-pip-7").is_none());
}

#[test]
fn pips_pager_clamps_out_of_range_selection_for_rendering_and_callbacks() {
    let mut rt = Runtime::new(
        PipsState { page: 20 },
        pips_view,
        (300.0, 60.0),
        Env::new(true, 1.0),
    );
    rt.frame(0.0);
    assert!(rt.presented("pips-pip-2").is_none());
    assert!(rt.presented("pips-pip-7").is_some());

    click(&mut rt, "pips-previous");
    assert_eq!(rt.state.page, 6);
    click(&mut rt, "pips-next");
    assert_eq!(rt.state.page, 7);
}

#[derive(Clone, Copy)]
struct ThemeCase {
    theme: WinUiTheme,
}

fn themed_navigation_view(s: &ThemeCase, _: &mut Cx<ThemeCase>) -> El {
    let theme = s.theme;
    col()
        .child(
            NavigationView::<()>::new(theme)
                .key("hc-nav")
                .pane_display_mode(PaneDisplayMode::Top)
                .items(vec![NavItem::item("home", "Home", None)])
                .selected("home")
                .content(el())
                .build()
                .h(180.0),
        )
        .child(
            TabView::<()>::new(theme)
                .key("hc-tabs")
                .tabs(vec![TabItem::new("one", "One")])
                .selected("one")
                .content(el())
                .build()
                .h(100.0),
        )
        .child(
            BreadcrumbBar::<()>::new(theme)
                .key("hc-crumbs")
                .items(vec!["Home".into(), "Controls".into()])
                .build(),
        )
        .child(
            SelectorBar::<()>::new(theme)
                .key("hc-selector")
                .items(vec![SelectorBarItem::new("one", "One")])
                .selected("one")
                .build(),
        )
        .child(
            Pivot::<()>::new(theme)
                .key("hc-pivot")
                .items(vec![PivotItem::new("one", "One", el())])
                .selected("one")
                .build()
                .h(100.0),
        )
        .child(
            PipsPager::<()>::new(theme)
                .key("hc-pips")
                .number_of_pages(3)
                .selected_page(1)
                .build(),
        )
}

#[test]
fn navigation_controls_construct_across_all_high_contrast_schemes() {
    for scheme in [
        HighContrastScheme::Aquatic,
        HighContrastScheme::Desert,
        HighContrastScheme::Dusk,
        HighContrastScheme::NightSky,
    ] {
        let theme = WinUiTheme::high_contrast(scheme);
        let mut rt = Runtime::new(
            ThemeCase { theme },
            themed_navigation_view,
            (640.0, 520.0),
            Env::new(theme.mode.is_dark(), 1.0),
        );
        rt.frame(0.0);
        for key in [
            "hc-nav",
            "hc-tabs",
            "hc-crumbs",
            "hc-selector",
            "hc-pivot",
            "hc-pips",
        ] {
            assert!(rt.presented(key).is_some(), "missing {key} in {scheme:?}");
        }
    }
}

fn dynamic_accent_view(s: &ThemeCase, _: &mut Cx<ThemeCase>) -> El {
    col()
        .child(
            SelectorBar::<()>::new(s.theme)
                .key("accent-selector")
                .items(vec![
                    SelectorBarItem::new("one", "One"),
                    SelectorBarItem::new("two", "Two"),
                ])
                .selected("two")
                .build(),
        )
        .child(text("dynamic accent"))
}

#[test]
fn tab_view_geometry_is_scale_independent_at_fractional_scales() {
    // Layout is expressed in logical points: fractional device scales must not change
    // effective geometry, only rasterization.
    for scale in [1.0, 1.25, 1.5, 1.75] {
        let mut rt = Runtime::new(
            TabsState::new(),
            tabs_view,
            (640.0, 240.0),
            Env::new(true, scale),
        );
        rt.frame(0.0);
        assert_rect(rect(&rt, "tabs-strip"), [0.0, 0.0, 640.0, 40.0]);
        assert_size(rect(&rt, "tabs-tab-tokens-close"), 32.0, 24.0);
        assert_size(rect(&rt, "tabs-tab-tokens-close-inner"), 16.0, 16.0);
        assert_rect(rect(&rt, "tabs-content-panel"), [0.0, 40.0, 640.0, 200.0]);
    }
}

#[test]
fn dynamic_accent_themes_construct_animated_selection_pills() {
    let theme = WinUiTheme::dark().with_accent(AccentPalette::PURPLE);
    assert_eq!(
        theme.colors.accent_fill_default,
        AccentPalette::PURPLE.light2
    );
    let mut rt = Runtime::new(
        ThemeCase { theme },
        dynamic_accent_view,
        (300.0, 100.0),
        Env::new(true, 1.0),
    );
    rt.frame(0.0);
    assert_size(rect(&rt, "accent-selector-selection-pill"), 16.0, 3.0);
}
