#![forbid(unsafe_code)]

use rune::{AppSpec, Cx, El, TextEdit, col, el, row, spacer, text};
use winui_controls_core::{IconSource, Severity};
use winui_controls_rest::{navigation as nav, status as st};
use winui_controls_text::AutoSuggestBox;
use winui_icons::FluentIcon;
use winui_tokens::{AccentPalette, FontPreference, ThemeMode, WinUiTheme, WinUiType};

mod fonts {
    pub const MEDEO_SANS: &[u8] = include_bytes!("../../../assets/fonts/MedeoSans[opsz,wght].ttf");
    pub const MEDEO_MONO: &[u8] = include_bytes!("../../../assets/fonts/MedeoMono[wght].ttf");
    pub const MEDEO_FONTS: &[&[u8]] = &[MEDEO_SANS, MEDEO_MONO];
    pub const MEDEO_SANS_FAMILY: &str = "Medeo Sans";
    pub const MEDEO_MONO_FAMILY: &str = "Medeo Mono";
}

struct NavStatusState {
    search_edit: TextEdit,
    embedded_selected: String,
    embedded_pane_open: bool,
    tab_selected: String,
    closed_tabs: Vec<String>,
    breadcrumb_items: Vec<String>,
    selector_selected: String,
    pips_page: usize,
}

impl Default for NavStatusState {
    fn default() -> Self {
        Self {
            search_edit: TextEdit::new(""),
            embedded_selected: "home".into(),
            embedded_pane_open: true,
            tab_selected: "overview".into(),
            closed_tabs: Vec::new(),
            breadcrumb_items: vec![
                "Home".into(),
                "Library".into(),
                "WinUI".into(),
                "Controls".into(),
            ],
            selector_selected: "recent".into(),
            pips_page: 2,
        }
    }
}

struct State {
    dark: bool,
    nav: NavStatusState,
}

fn initial_state() -> State {
    let args: Vec<String> = std::env::args().collect();
    let light = args
        .windows(2)
        .any(|pair| pair[0] == "--theme" && pair[1] == "light");
    State {
        dark: !light,
        nav: NavStatusState::default(),
    }
}

fn theme(state: &State) -> WinUiTheme {
    WinUiTheme::new(
        if state.dark {
            ThemeMode::Dark
        } else {
            ThemeMode::Light
        },
        AccentPalette::WINDOWS_BLUE,
    )
    .with_fonts(FontPreference::SegoeUi)
}

fn typeface() -> WinUiType {
    WinUiType::new(FontPreference::SegoeUi)
}

fn caption(theme: &WinUiTheme, typeface: WinUiType, value: impl Into<String>) -> El {
    text(value)
        .font(typeface.caption)
        .color(theme.colors.text_secondary)
}

fn body_copy(theme: &WinUiTheme, typeface: WinUiType, value: impl Into<String>) -> El {
    text(value)
        .font(typeface.body)
        .color(theme.colors.text_secondary)
        .wrap()
}

fn heading(
    theme: &WinUiTheme,
    typeface: WinUiType,
    title: &'static str,
    subtitle: &'static str,
) -> El {
    col()
        .gap(4.0)
        .child(
            text(title)
                .font(typeface.title_large)
                .color(theme.colors.text_primary),
        )
        .child(
            text(subtitle)
                .font(typeface.body)
                .color(theme.colors.text_secondary),
        )
}

fn sheet(
    theme: &WinUiTheme,
    typeface: WinUiType,
    title: &'static str,
    subtitle: &'static str,
    body: El,
) -> El {
    col()
        .key("ctl-navstatus-sheet")
        .w_full()
        .h_full()
        .padding(20.0)
        .gap(16.0)
        .fill(theme.colors.solid_bg_base)
        .child(heading(theme, typeface, title, subtitle))
        .child(body)
}

fn view(state: &State, _: &mut Cx<State>) -> El {
    let theme = theme(state);
    let typeface = typeface();
    let ns = &state.nav;

    let search = AutoSuggestBox::<State>::new("ns-nav-search", &ns.search_edit)
        .fonts(FontPreference::SegoeUi)
        .label("Search")
        .placeholder("Search")
        .on_edit(|s: &mut State| &mut s.nav.search_edit)
        .build(&theme);
    let nav_content = nav::NavigationView::<State>::new(theme)
        .key("ns-navigation-view")
        .pane_display_mode(nav::PaneDisplayMode::Left)
        .pane_open(ns.embedded_pane_open)
        .open_pane_length(260.0)
        .header("North Star")
        .search_box(search)
        .items(vec![
            nav::NavItem::item("home", "Home", Some(IconSource::Fluent(FluentIcon::Home))),
            nav::NavItem::item("library", "Library", Some(IconSource::Fluent(FluentIcon::Library))),
            nav::NavItem::item(
                "favorites",
                "Favorites",
                Some(IconSource::Fluent(FluentIcon::Favorite)),
            ),
            nav::NavItem::item(
                "downloads",
                "Downloads",
                Some(IconSource::Fluent(FluentIcon::Download)),
            ),
            nav::NavItem::Separator,
            nav::NavItem::item(
                "settings",
                "Settings",
                Some(IconSource::Fluent(FluentIcon::Settings)),
            ),
        ])
        .footer_items(vec![
            nav::NavItem::item("account", "Account", Some(IconSource::Fluent(FluentIcon::Person))),
            nav::NavItem::item("help", "Help", Some(IconSource::Fluent(FluentIcon::Help))),
        ])
        .selected(ns.embedded_selected.clone())
        .content(
            col()
                .w_full()
                .h_full()
                .padding(24.0)
                .gap(12.0)
                .child(
                    text("Selected content")
                        .font(typeface.subtitle)
                        .color(theme.colors.text_primary)
                        .wrap(),
                )
                .child(body_copy(
                    &theme,
                    typeface,
                    "The expanded pane shows the native selected-item vertical pill, icon foregrounds, search box, separator, footer items, typography, hover sizing, and content layer fill.",
                )),
        )
        .on_select(|s: &mut State, id| {
            s.nav.embedded_selected = id;
        })
        .on_toggle_pane(|s: &mut State| {
            s.nav.embedded_pane_open = !s.nav.embedded_pane_open;
        })
        .build()
        .w_full()
        .h_full();

    let tab_items = [
        ("overview", "Overview", false),
        ("controls", "Controls", true),
        ("tokens", "Tokens", true),
    ]
    .into_iter()
    .filter(|(id, _, _)| !ns.closed_tabs.iter().any(|closed| closed.as_str() == *id))
    .map(|(id, label, closable)| nav::TabItem::new(id, label).closable(closable))
    .collect::<Vec<_>>();
    let tabs = nav::TabView::<State>::new(theme)
        .key("ns-tabs")
        .tabs(tab_items)
        .selected(ns.tab_selected.clone())
        .content(
            col().w_full().h_full().padding(12.0).child(
                text("Native TabView strip and selected tab geometry")
                    .font(typeface.caption)
                    .color(theme.colors.text_secondary),
            ),
        )
        .on_select(|s: &mut State, id| {
            s.nav.tab_selected = id;
        })
        .on_close(|s: &mut State, id| {
            let ns = &mut s.nav;
            if !ns.closed_tabs.contains(&id) {
                ns.closed_tabs.push(id.clone());
            }
            if ns.tab_selected == id {
                ns.tab_selected = "overview".into();
            }
        })
        .build();

    let wayfinding = col()
        .gap(8.0)
        .child(
            nav::BreadcrumbBar::<State>::new(theme)
                .key("ns-crumbs")
                .items(ns.breadcrumb_items.clone())
                .on_item_clicked(|s: &mut State, index| {
                    s.nav.breadcrumb_items.truncate(index + 1);
                })
                .build(),
        )
        .child(
            nav::SelectorBar::<State>::new(theme)
                .key("ns-selector")
                .items(vec![
                    nav::SelectorBarItem::new("recent", "Recent")
                        .icon(IconSource::Fluent(FluentIcon::Clock)),
                    nav::SelectorBarItem::new("shared", "Shared")
                        .icon(IconSource::Fluent(FluentIcon::Share)),
                    nav::SelectorBarItem::new("favorites", "Favorites")
                        .icon(IconSource::Fluent(FluentIcon::Favorite)),
                ])
                .selected(ns.selector_selected.clone())
                .on_select(|s: &mut State, id| {
                    s.nav.selector_selected = id;
                })
                .build(),
        )
        .child(
            nav::PipsPager::<State>::new(theme)
                .key("ns-pips")
                .number_of_pages(5)
                .selected_page(ns.pips_page)
                .on_page_changed(|s: &mut State, page| {
                    s.nav.pips_page = page;
                })
                .build(),
        );

    let infos = col().gap(8.0).children(vec![
        st::InfoBar::<State>::new("ns-info", Severity::Informational)
            .title("Information")
            .message("Informational status message")
            .closable(false)
            .is_open(true)
            .build(&theme),
        st::InfoBar::<State>::new("ns-success", Severity::Success)
            .title("Success")
            .message("Operation completed successfully")
            .closable(false)
            .is_open(true)
            .build(&theme),
    ]);
    let infos_right = col().gap(8.0).children(vec![
        st::InfoBar::<State>::new("ns-warning", Severity::Warning)
            .title("Warning")
            .message("Review this setting before continuing")
            .closable(false)
            .is_open(true)
            .build(&theme),
        st::InfoBar::<State>::new("ns-error", Severity::Error)
            .title("Error")
            .message("Something needs attention")
            .closable(false)
            .is_open(true)
            .build(&theme),
    ]);

    let progress = col()
        .gap(16.0)
        .child(
            text("Progress")
                .font(typeface.body_strong)
                .color(theme.colors.text_primary),
        )
        .child(
            row()
                .center_y()
                .pt(9.0)
                .child(caption(&theme, typeface, "Determinate").w(100.0))
                .child(el().w(36.5).h(1.0).a11y_hidden())
                .child(
                    st::ProgressBar::determinate("ns-progress", 0.64)
                        .width(360.0)
                        .label("Determinate")
                        .build(&theme),
                ),
        )
        .child(
            row()
                .center_y()
                .child(caption(&theme, typeface, "Indeterminate").w(100.0))
                .child(el().w(36.5).h(1.0).a11y_hidden())
                .child(
                    st::ProgressBar::indeterminate("ns-indeterminate")
                        .width(360.0)
                        .animated(false)
                        .phase(0.152)
                        .label("Indeterminate")
                        .build(&theme),
                ),
        )
        .child(row().gap(24.0).pt(6.0).children(vec![
            col()
                .gap(8.0)
                .items_center()
                .child(
                    st::ProgressRing::indeterminate("ns-ring")
                        .size(56.0)
                        .animated(false)
                        .phase(0.333)
                        .label("ProgressRing")
                        .build(&theme),
                )
                .child(caption(&theme, typeface, "ProgressRing")),
            col()
                .gap(8.0)
                .items_center()
                .child(
                    st::ProgressRing::determinate("ns-ring64", 0.64)
                        .size(56.0)
                        .animated(false)
                        .label("64 percent")
                        .build(&theme),
                )
                .child(caption(&theme, typeface, "64 percent")),
        ]));

    let identity = col()
        .gap(16.0)
        .child(
            text("Badges and identity")
                .font(typeface.body_strong)
                .color(theme.colors.text_primary),
        )
        .child(row().gap(28.0).pt(9.0).children(vec![
            col()
                .gap(8.0)
                .items_center()
                .child(st::InfoBadge::new("ns-badge-dot").build(&theme))
                .child(caption(&theme, typeface, "Dot")),
            col()
                .gap(8.0)
                .items_center()
                .child(st::InfoBadge::value("ns-badge-value", 10).build(&theme))
                .child(caption(&theme, typeface, "Value")),
            col()
                .gap(8.0)
                .items_center()
                .child(st::InfoBadge::value("ns-badge-large", 99).build(&theme))
                .child(caption(&theme, typeface, "Large")),
        ]))
        .child(
            el().h(1.0)
                .w_full()
                .fill(theme.colors.divider_stroke_default),
        )
        .child(
            row()
                .gap(16.0)
                .center_y()
                .child(
                    st::PersonPicture::new("ns-person")
                        .initials("AK")
                        .size(72.0)
                        .build(&theme),
                )
                .child(
                    col()
                        .gap(4.0)
                        .child(
                            text("PersonPicture")
                                .font(typeface.body_strong)
                                .color(theme.colors.text_primary),
                        )
                        .child(caption(
                            &theme,
                            typeface,
                            "Initials-based avatar, circular clipping",
                        )),
                ),
        );

    let fixed_card = |key: &'static str, width: f32, height: f32, padding: f32, content: El| {
        col()
            .key(key)
            .size(width, height)
            .padding(padding)
            .radius(8.0)
            .fill(theme.colors.card_bg_default)
            .border(1.0, theme.colors.card_stroke_default)
            .child(content.w_full().h_full().min_w(0.0).min_h(0.0))
    };
    let wayfinding_centered = col()
        .h_full()
        .child(spacer())
        .child(wayfinding)
        .child(spacer());
    let info_columns = row()
        .gap(12.0)
        .child(col().w(504.5).child(infos))
        .child(col().w(492.5).child(infos_right));

    sheet(
        &theme,
        typeface,
        "Navigation and status",
        "Expanded navigation, tabs, breadcrumbs, selectors, status, progress, and identity",
        row().w_full().h(732.0).gap(20.0).mt(-4.0).children(vec![
            fixed_card("ns-nav-card", 490.0, 732.0, 0.0, nav_content),
            col().w(1035.0).h_full().gap(16.0).children(vec![
                row().w_full().gap(16.0).children(vec![
                    fixed_card("ns-tabs-card", 567.0, 142.0, 10.0, tabs),
                    fixed_card(
                        "ns-wayfinding-card",
                        452.0,
                        142.0,
                        10.0,
                        wayfinding_centered,
                    ),
                ]),
                fixed_card("ns-infobars-card", 1035.0, 222.0, 12.0, info_columns),
                row().w_full().gap(16.0).children(vec![
                    fixed_card("ns-progress-card", 567.0, 336.0, 16.0, progress),
                    fixed_card("ns-identity-card", 452.0, 336.0, 16.0, identity),
                ]),
            ]),
        ]),
    )
}

fn main() {
    let spec = AppSpec::<State> {
        min_size: Some((1585.0, 860.0)),
        fonts: fonts::MEDEO_FONTS,
        families: (fonts::MEDEO_SANS_FAMILY, fonts::MEDEO_MONO_FAMILY),
        ..AppSpec::new("ctl-navstatus", (1585.0, 860.0), initial_state, view)
    };
    rune::run(spec);
}
