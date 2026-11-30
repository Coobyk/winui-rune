use winui_rune::controls::navigation as nav;
use winui_rune::prelude::*;
use winui_rune::rune::{El, col, el, text};

use crate::state::{Page, State};

use super::{caption, section_card, wrap_row};

fn icon(i: FluentIcon) -> IconSource {
    IconSource::Fluent(i)
}

pub fn page(state: &State, theme: &WinUiTheme) -> El {
    let n = &state.navigation;
    let nav_items = vec![
        nav::NavItem::item("home", "Home", Some(icon(FluentIcon::Home))),
        nav::NavItem::item("library", "Library", Some(icon(FluentIcon::Library))),
        nav::NavItem::group(
            "favorites",
            "Favorites",
            Some(icon(FluentIcon::Favorite)),
            vec![nav::NavItem::item(
                "recent",
                "Recent",
                Some(icon(FluentIcon::Clock)),
            )],
            true,
        ),
        nav::NavItem::Separator,
        nav::NavItem::item("settings", "Settings", Some(icon(FluentIcon::Settings))),
    ];
    let embedded = nav::NavigationView::<State>::new(*theme)
        .key("embedded-nav")
        .pane_display_mode(n.embedded_mode)
        .pane_open(n.embedded_pane_open)
        .pane_title("Gallery")
        .search_box(
            el().key("embedded-nav-search")
                .h(28.0)
                .fill(theme.colors.control_fill_default),
        )
        .items(nav_items)
        .footer_items(vec![nav::NavItem::item(
            "account",
            "Account",
            Some(icon(FluentIcon::Person)),
        )])
        .selected(n.embedded_selected.clone())
        .content(
            col()
                .padding(20.0)
                .gap(8.0)
                .fill(theme.colors.layer_fill_default)
                .child(
                    text("Embedded NavigationView content")
                        .font(state.typeface().subtitle)
                        .color(theme.colors.text_primary),
                ),
        )
        .on_select(|s: &mut State, id| s.navigation.embedded_selected = id)
        .on_toggle_pane(|s: &mut State| {
            s.navigation.embedded_pane_open = !s.navigation.embedded_pane_open
        })
        .on_toggle_group(|_s: &mut State, _| {})
        .build()
        .h(360.0);

    let mut tabs = vec![
        nav::TabItem::new("overview", "Overview").closable(false),
        nav::TabItem::new("controls", "Controls"),
        nav::TabItem::new("tokens", "Tokens"),
    ];
    for index in 0..n.extra_tabs {
        tabs.push(nav::TabItem::new(
            format!("extra-{index}"),
            format!("Document {}", index + 1),
        ));
    }
    tabs.retain(|tab| !n.closed_tabs.iter().any(|closed| closed == &tab.id));
    let tab_view = nav::TabView::<State>::new(*theme)
        .key("tabs-demo")
        .tabs(tabs)
        .selected(n.tab_selected.clone())
        .add_button(true)
        .content(
            el().key("tabs-demo-content")
                .fill(theme.colors.card_bg_secondary)
                .child(caption(theme, "Select, close, and add tabs live.").padding(16.0)),
        )
        .on_select(|s: &mut State, id| s.navigation.tab_selected = id)
        .on_close(|s: &mut State, id| s.navigation.closed_tabs.push(id))
        .on_add(|s: &mut State| {
            let id = format!("extra-{}", s.navigation.extra_tabs);
            s.navigation.extra_tabs += 1;
            s.navigation.tab_selected = id;
        })
        .build()
        .h(190.0);

    let selectors = col()
        .gap(18.0)
        .child(
            nav::BreadcrumbBar::<State>::new(*theme)
                .key("crumbs-demo")
                .items(vec![
                    "Home".into(),
                    "Library".into(),
                    "WinUI".into(),
                    "Controls".into(),
                ])
                .on_item_clicked(|_, _| {})
                .build(),
        )
        .child(
            nav::SelectorBar::<State>::new(*theme)
                .key("selector-demo")
                .items(vec![
                    nav::SelectorBarItem::new("recent", "Recent").icon(icon(FluentIcon::Clock)),
                    nav::SelectorBarItem::new("shared", "Shared").icon(icon(FluentIcon::Share)),
                    nav::SelectorBarItem::new("favorites", "Favorites")
                        .icon(icon(FluentIcon::Favorite)),
                ])
                .selected(n.selector_selected.clone())
                .on_select(|s: &mut State, id| s.navigation.selector_selected = id)
                .build(),
        )
        .child(
            nav::Pivot::<State>::new(*theme)
                .key("pivot-demo")
                .items(vec![
                    nav::PivotItem::new(
                        "one",
                        "First",
                        el().key("pivot-one")
                            .padding(8.0)
                            .child(caption(theme, "First pivot content")),
                    ),
                    nav::PivotItem::new(
                        "two",
                        "Second",
                        el().key("pivot-two")
                            .padding(8.0)
                            .child(caption(theme, "Second pivot content")),
                    ),
                ])
                .selected(n.pivot_selected.clone())
                .on_select(|s: &mut State, id| s.navigation.pivot_selected = id)
                .build()
                .h(130.0),
        )
        .child(
            nav::PipsPager::<State>::new(*theme)
                .key("pips-demo")
                .number_of_pages(8)
                .selected_page(n.pips_page)
                .max_visible_pips(5)
                .on_page_changed(|s: &mut State, page| s.navigation.pips_page = page)
                .build(),
        );

    let mode_card = col()
        .gap(12.0)
        .child(caption(theme, "Pane display modes"))
        .child(wrap_row(vec![
            basic_input::Button::<State>::new("nav-mode-left", "Left")
                .variant(if n.embedded_mode == nav::PaneDisplayMode::Left {
                    basic_input::ButtonVariant::Accent
                } else {
                    basic_input::ButtonVariant::Standard
                })
                .on_press(|s: &mut State| {
                    s.navigation.embedded_mode = nav::PaneDisplayMode::Left;
                    s.navigation.embedded_pane_open = true;
                })
                .build(theme),
            basic_input::Button::<State>::new("nav-mode-compact", "Compact")
                .variant(if n.embedded_mode == nav::PaneDisplayMode::LeftCompact {
                    basic_input::ButtonVariant::Accent
                } else {
                    basic_input::ButtonVariant::Standard
                })
                .on_press(|s: &mut State| {
                    s.navigation.embedded_mode = nav::PaneDisplayMode::LeftCompact;
                    s.navigation.embedded_pane_open = false;
                })
                .build(theme),
            basic_input::Button::<State>::new("nav-mode-top", "Top")
                .variant(if n.embedded_mode == nav::PaneDisplayMode::Top {
                    basic_input::ButtonVariant::Accent
                } else {
                    basic_input::ButtonVariant::Standard
                })
                .on_press(|s: &mut State| s.navigation.embedded_mode = nav::PaneDisplayMode::Top)
                .build(theme),
        ]))
        .child(embedded);

    super::page_shell(
        state,
        Page::Navigation,
        vec![
            section_card(theme, "nav-embedded-card", "NavigationView", mode_card),
            section_card(theme, "nav-tabs-card", "TabView", tab_view),
            section_card(
                theme,
                "nav-wayfinding-card",
                "BreadcrumbBar, SelectorBar, Pivot, and PipsPager",
                selectors,
            ),
        ],
    )
}
