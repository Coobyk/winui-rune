use winui_rune::controls::{
    basic_input as bi, collections as co, datetime as dt, dialogs as dg, layout as ly, menus as mn,
    navigation as nav, status as st, text as tx,
};
use winui_rune::prelude::*;
use winui_rune::rune::{El, TextEdit, col, el, row, text};

use crate::state::{NorthStarScene, State};

fn flex(element: El, weight: f32) -> El {
    element.grow(weight).shrink().min_w(0.0)
}

fn sheet_card(theme: &WinUiTheme, key: &'static str, height: f32, content: El) -> El {
    col()
        .key(key)
        .h(height)
        .padding(16.0)
        .radius(8.0)
        .fill(theme.colors.card_bg_default)
        .border(1.0, theme.colors.card_stroke_default)
        .child(content.w_full().min_w(0.0))
}

fn flex_sheet_card(
    theme: &WinUiTheme,
    key: &'static str,
    weight: f32,
    height: f32,
    content: El,
) -> El {
    flex(sheet_card(theme, key, height, content), weight)
}

fn full_sheet_card(theme: &WinUiTheme, key: &'static str, height: f32, content: El) -> El {
    sheet_card(theme, key, height, content).w_full()
}

fn caption(state: &State, theme: &WinUiTheme, value: impl Into<String>) -> El {
    text(value)
        .font(state.typeface().caption)
        .color(theme.colors.text_secondary)
}

fn body_copy(state: &State, theme: &WinUiTheme, value: impl Into<String>) -> El {
    text(value)
        .font(state.typeface().body)
        .color(theme.colors.text_secondary)
        .wrap()
}

fn section_header(state: &State, theme: &WinUiTheme, value: &'static str) -> El {
    text(value)
        .font(state.typeface().body_strong)
        .color(theme.colors.text_primary)
        .mb(10.0)
}

fn heading(state: &State, theme: &WinUiTheme, title: &'static str, subtitle: &'static str) -> El {
    col()
        .gap(4.0)
        .child(
            text(title)
                .font(state.typeface().title_large)
                .color(theme.colors.text_primary),
        )
        .child(
            text(subtitle)
                .font(state.typeface().body)
                .color(theme.colors.text_secondary),
        )
}

fn sheet(state: &State, title: &'static str, subtitle: &'static str, body: El) -> El {
    let theme = state.theme();
    col()
        .key("northstar-sheet")
        .w_full()
        .h_full()
        .padding(20.0)
        .gap(16.0)
        .fill(theme.colors.solid_bg_base)
        .child(heading(state, &theme, title, subtitle))
        .child(body)
}

pub fn scene(state: &State) -> El {
    match state.northstar.unwrap_or(NorthStarScene::BasicInput) {
        NorthStarScene::BasicInput => basic_input(state),
        NorthStarScene::TextInputs => text_inputs(state),
        NorthStarScene::NavigationStatus => navigation_status(state),
        NorthStarScene::CollectionsLayout => collections_layout(state),
    }
}

fn basic_input(state: &State) -> El {
    let theme = state.theme();
    let buttons = col()
        .gap(8.0)
        .child(section_header(state, &theme, "Buttons"))
        .child(row().gap(8.0).children(vec![
            bi::Button::<State>::new("ns-standard", "Standard")
                .width(112.0)
                .build(&theme),
            bi::Button::<State>::new("ns-accent", "Accent")
                .variant(bi::ButtonVariant::Accent)
                .width(112.0)
                .build(&theme),
            bi::Button::<State>::new("ns-disabled", "Disabled")
                .disabled(true)
                .width(112.0)
                .build(&theme),
        ]))
        .child(bi::HyperlinkButton::<State>::new("ns-link", "HyperlinkButton").build(&theme))
        .child(
            bi::ToggleButton::<State>::new("ns-toggle", "ToggleButton")
                .checked(true)
                .width(170.0)
                .build(&theme),
        )
        .child(
            bi::DropDownButton::<State>::new("ns-drop", "DropDownButton")
                .width(190.0)
                .build(&theme),
        )
        .child(
            bi::SplitButton::<State>::new("ns-split", "SplitButton")
                .width(190.0)
                .build(&theme),
        )
        .child(
            caption(
                state,
                &theme,
                "Standard, accent, disabled, hyperlink, toggle, dropdown, and split variants.",
            )
            .wrap(),
        );

    let selection = col()
        .gap(8.0)
        .child(section_header(state, &theme, "Selection"))
        .child(bi::CheckBox::<State>::new("ns-check-off", "Unchecked").build(&theme))
        .child(
            bi::CheckBox::<State>::new("ns-check-on", "Checked")
                .checked(true)
                .build(&theme),
        )
        .child(
            bi::CheckBox::<State>::new("ns-check-ind", "Indeterminate")
                .indeterminate()
                .build(&theme),
        )
        .child(
            bi::CheckBox::<State>::new("ns-check-disabled", "Disabled")
                .checked(true)
                .disabled(true)
                .build(&theme),
        )
        .child(el().h(1.0).w_full().fill(theme.colors.card_stroke_default))
        .child(bi::RadioButton::<State>::new("ns-radio-off", "RadioButton unchecked").build(&theme))
        .child(
            bi::RadioButton::<State>::new("ns-radio-on", "RadioButton checked")
                .checked(true)
                .build(&theme),
        )
        .child(
            bi::RadioButton::<State>::new("ns-radio-disabled", "RadioButton disabled")
                .disabled(true)
                .build(&theme),
        );

    let switches = col()
        .gap(8.0)
        .child(section_header(state, &theme, "Switches and sliders"))
        .child(
            bi::ToggleSwitch::<State>::new("ns-switch-off")
                .header("ToggleSwitch off")
                .on(false)
                .build(&theme),
        )
        .child(
            bi::ToggleSwitch::<State>::new("ns-switch-on")
                .header("ToggleSwitch on")
                .on(true)
                .build(&theme),
        )
        .child(
            bi::ToggleSwitch::<State>::new("ns-switch-disabled")
                .header("ToggleSwitch disabled")
                .on(true)
                .disabled(true)
                .build(&theme),
        )
        .child(caption(state, &theme, "Horizontal slider with ticks"))
        .child(
            bi::Slider::<State>::new("ns-slider", 60.0)
                .width(330.0)
                .range(0.0, 100.0)
                .tick_placement(bi::TickPlacement::Outside)
                .tick_frequency(20.0)
                .build(&theme),
        );

    let mut combo_overlays = OverlayLayer::new();
    let combo_column = col()
        .grow(1.0)
        .shrink()
        .min_w(0.0)
        .gap(8.0)
        .child(section_header(state, &theme, "ComboBox"))
        .child(
            bi::ComboBox::<State>::new("ns-combo-selected")
                .header("Choose an item")
                .items([
                    bi::ComboBoxItem::new("Selected item"),
                    bi::ComboBoxItem::new("Second item"),
                    bi::ComboBoxItem::new("Third item"),
                ])
                .selected(Some(0))
                .width(250.0)
                .build(&theme, &mut combo_overlays),
        )
        .child(
            bi::ComboBox::<State>::new("ns-combo-disabled")
                .placeholder("Disabled ComboBox")
                .items([bi::ComboBoxItem::new("Disabled ComboBox")])
                .disabled(true)
                .width(250.0)
                .build(&theme, &mut combo_overlays),
        );
    let rating_column = col()
        .grow(1.0)
        .shrink()
        .min_w(0.0)
        .gap(8.0)
        .child(section_header(state, &theme, "RatingControl"))
        .child(
            bi::RatingControl::<State>::new("ns-rating")
                .value(Some(3.0))
                .caption("312 ratings")
                .build(&theme),
        )
        .child(
            bi::RatingControl::<State>::new("ns-rating-disabled")
                .disabled(true)
                .build(&theme),
        )
        .child(caption(
            state,
            &theme,
            "Interactive and disabled rating states",
        ));
    let combo_rating = row()
        .w_full()
        .gap(18.0)
        .children(vec![combo_column, rating_column]);

    let language = col()
        .gap(8.0)
        .child(section_header(
            state,
            &theme,
            "Focus, rest, pressed, and disabled visual language",
        ))
        .child(body_copy(
            state,
            &theme,
            "Every control on this sheet is a native Microsoft.UI.Xaml control rendered by the installed Windows App SDK. The capture is intended as a pixel reference for control geometry, foreground/background fills, borders, corner radii, focus visuals, and state layering.",
        ))
        .child(row().gap(10.0).children(vec![
            bi::Button::<State>::new("ns-rest", "Rest")
                .width(120.0)
                .build(&theme),
            bi::Button::<State>::new("ns-accent-rest", "Accent rest")
                .variant(bi::ButtonVariant::Accent)
                .width(130.0)
                .build(&theme),
            bi::ToggleButton::<State>::new("ns-toggled-on", "Toggled on")
                .checked(true)
                .width(130.0)
                .build(&theme),
        ]));

    sheet(
        state,
        "Basic input",
        "Core WinUI 3 input controls and states",
        col()
            .w_full()
            .gap(16.0)
            .child(row().w_full().gap(16.0).children(vec![
                flex_sheet_card(&theme, "ns-buttons-card", 560.0, 370.0, buttons),
                flex_sheet_card(&theme, "ns-selection-card", 470.0, 370.0, selection),
                flex_sheet_card(&theme, "ns-switch-card", 477.0, 370.0, switches),
            ]))
            .child(row().w_full().gap(16.0).children(vec![
                flex_sheet_card(&theme, "ns-combo-rating-card", 560.0, 292.0, combo_rating),
                flex_sheet_card(&theme, "ns-language-card", 961.0, 292.0, language),
            ])),
    )
}

fn text_inputs(state: &State) -> El {
    let theme = state.theme();
    let typeface = state.typeface();
    let ramp_entries = [
        (
            "Caption 12/16",
            typeface.caption,
            "The quick brown fox jumps over the lazy dog",
        ),
        (
            "Body 14/20",
            typeface.body,
            "The quick brown fox jumps over the lazy dog",
        ),
        (
            "BodyStrong",
            typeface.body_strong,
            "The quick brown fox jumps over the lazy dog",
        ),
        (
            "BodyLarge",
            typeface.body_large,
            "The quick brown fox jumps over the lazy dog",
        ),
        (
            "Subtitle 20/28",
            typeface.subtitle,
            "The quick brown fox jumps over the lazy dog",
        ),
        ("Title 28/36", typeface.title, "The quick brown fox jumps"),
        ("TitleLarge", typeface.title_large, "The quick brown fox"),
    ];
    let mut ramp = col()
        .gap(8.0)
        .child(section_header(state, &theme, "Type ramp"));
    for (label, font, sample) in ramp_entries {
        ramp.push_child(
            row()
                .gap(18.0)
                .center_y()
                .child(caption(state, &theme, label).w(110.0))
                .child(text(sample).font(font).color(theme.colors.text_primary)),
        );
    }
    ramp.push_child(el().h(1.0).w_full().fill(theme.colors.card_stroke_default));
    ramp.push_child(caption(state, &theme, "Display 68/92 SemiBold"));
    ramp.push_child(
        text("Display")
            .font(typeface.display)
            .color(theme.colors.text_primary),
    );

    let disabled_text = TextEdit::new("Disabled text");
    let boxes = col()
        .grow(1.0)
        .shrink()
        .min_w(0.0)
        .gap(8.0)
        .child(section_header(state, &theme, "TextBox"))
        .child(
            tx::TextBox::<State>::new("ns-tb-placeholder", &state.text_input.single_line)
                .fonts(state.font_preference)
                .header("Placeholder")
                .placeholder("Enter text here")
                .width(330.0)
                .build(&theme),
        )
        .child(
            tx::TextBox::<State>::new("ns-tb-filled", &state.text_input.filled)
                .fonts(state.font_preference)
                .header("Filled")
                .width(330.0)
                .build(&theme),
        )
        .child(
            tx::TextBox::<State>::new("ns-tb-disabled", &disabled_text)
                .fonts(state.font_preference)
                .header("Disabled")
                .disabled(true)
                .width(330.0)
                .build(&theme),
        )
        .child(
            tx::TextBox::<State>::new("ns-tb-multiline", &state.text_input.multiline)
                .fonts(state.font_preference)
                .header("Multiline")
                .multiline(true)
                .width(330.0)
                .min_height(78.0)
                .build(&theme),
        );
    let specialized = col()
        .grow(1.0)
        .shrink()
        .min_w(0.0)
        .gap(8.0)
        .child(section_header(state, &theme, "Specialized input"))
        .child(
            tx::PasswordBox::<State>::new("ns-password", &state.text_input.password)
                .fonts(state.font_preference)
                .header("PasswordBox")
                .width(330.0)
                .build(&theme),
        )
        .child(
            tx::NumberBox::<State>::new("ns-number", &state.text_input.number)
                .fonts(state.font_preference)
                .header("NumberBox with inline spin buttons")
                .width(330.0)
                .build(&theme),
        )
        .child(
            tx::AutoSuggestBox::<State>::new("ns-suggest", &state.text_input.suggest)
                .fonts(state.font_preference)
                .header("AutoSuggestBox")
                .width(330.0)
                .build(&theme),
        );

    let anatomy = row().w_full().gap(30.0).children(vec![
        col()
            .grow(1.0)
            .shrink()
            .min_w(0.0)
            .gap(8.0)
            .child(section_header(state, &theme, "Input anatomy"))
            .child(body_copy(
                state,
                &theme,
                "The input surfaces use the native control fill, stroke, elevation border, corner radius, caret, selection, placeholder, header, and disabled treatments supplied by WinUI.",
            )),
        col()
            .w(330.0)
            .gap(8.0)
            .child(
                tx::TextBox::<State>::new("ns-focus-target", &state.text_input.single_line)
                .fonts(state.font_preference)
                    .header("Focus visual target")
                    .placeholder("Click or tab into this field")
                    .width(330.0)
                    .build(&theme),
            )
            .child(
                tx::TextBox::<State>::new("ns-description-input", &state.text_input.single_line)
                .fonts(state.font_preference)
                    .header("With description")
                    .placeholder("Additional input")
                    .width(330.0)
                    .build(&theme),
            )
            .child(
                caption(
                    state,
                    &theme,
                    "Placeholder, filled, disabled, and multiline states are represented.",
                )
                .w_full()
                .wrap(),
            ),
    ]);

    sheet(
        state,
        "Text and textual input",
        "Official WinUI type ramp and native text input controls",
        row().w_full().gap(16.0).children(vec![
            flex_sheet_card(&theme, "ns-type-card", 594.0, 680.0, ramp),
            flex(
                col()
                    .gap(16.0)
                    .child(full_sheet_card(
                        &theme,
                        "ns-inputs-card",
                        392.0,
                        row().w_full().gap(40.0).children(vec![boxes, specialized]),
                    ))
                    .child(full_sheet_card(&theme, "ns-anatomy-card", 274.0, anatomy)),
                927.0,
            ),
        ]),
    )
}

fn navigation_status(state: &State) -> El {
    let theme = state.theme();
    let search_edit = TextEdit::new("");
    let search = tx::AutoSuggestBox::<State>::new("ns-nav-search", &search_edit)
        .fonts(state.font_preference)
        .label("Search")
        .placeholder("Search")
        .build(&theme);
    let nav_content = nav::NavigationView::<State>::new(theme)
        .key("ns-navigation-view")
        .pane_display_mode(nav::PaneDisplayMode::Left)
        .pane_open(state.navigation.embedded_pane_open)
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
        .selected(state.navigation.embedded_selected.clone())
        .content(
            col()
                .w_full()
                .h_full()
                .padding(20.0)
                .gap(8.0)
                .child(
                    text("North Star")
                        .font(state.typeface().title)
                        .color(theme.colors.text_primary),
                )
                .child(
                    text("Selected content")
                        .font(state.typeface().subtitle)
                        .color(theme.colors.text_primary)
                        .wrap(),
                )
                .child(body_copy(
                    state,
                    &theme,
                    "The expanded pane shows the native selected-item vertical pill, icon foregrounds, search box, separator, footer items, typography, hover sizing, and content layer fill.",
                )),
        )
        .on_select(|s: &mut State, id| s.navigation.embedded_selected = id)
        .on_toggle_pane(|s: &mut State| {
            s.navigation.embedded_pane_open = !s.navigation.embedded_pane_open
        })
        .build()
        .w_full()
        .h_full();

    let tabs = nav::TabView::<State>::new(theme)
        .key("ns-tabs")
        .tabs(vec![
            nav::TabItem::new("overview", "Overview").closable(false),
            nav::TabItem::new("controls", "Controls"),
            nav::TabItem::new("tokens", "Tokens"),
        ])
        .selected("overview")
        .content(
            col().w_full().h_full().padding(12.0).child(
                text("Native TabView strip and selected tab geometry")
                    .font(state.typeface().body)
                    .color(theme.colors.text_secondary),
            ),
        )
        .build();

    let wayfinding = col()
        .gap(14.0)
        .child(
            nav::BreadcrumbBar::<State>::new(theme)
                .key("ns-crumbs")
                .items(vec![
                    "Home".into(),
                    "Library".into(),
                    "WinUI".into(),
                    "Controls".into(),
                ])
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
                .selected("recent")
                .build(),
        )
        .child(
            nav::PipsPager::<State>::new(theme)
                .key("ns-pips")
                .number_of_pages(5)
                .selected_page(2)
                .build(),
        );

    let infos = col().gap(10.0).children(vec![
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
    let infos_right = col().gap(10.0).children(vec![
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
        .gap(10.0)
        .child(section_header(state, &theme, "Progress"))
        .child(
            row()
                .center_y()
                .gap(12.0)
                .child(caption(state, &theme, "Determinate").w(90.0))
                .child(
                    st::ProgressBar::determinate("ns-progress", 0.74)
                        .width(360.0)
                        .label("Determinate")
                        .build(&theme),
                ),
        )
        .child(
            row()
                .center_y()
                .gap(12.0)
                .child(caption(state, &theme, "Indeterminate").w(90.0))
                .child(
                    st::ProgressBar::indeterminate("ns-indeterminate")
                        .width(360.0)
                        .animated(false)
                        .label("Indeterminate")
                        .build(&theme),
                ),
        )
        .child(row().gap(24.0).children(vec![
            col()
                .gap(6.0)
                .items_center()
                .child(
                    st::ProgressRing::indeterminate("ns-ring")
                        .size(56.0)
                        .animated(false)
                        .label("ProgressRing")
                        .build(&theme),
                )
                .child(caption(state, &theme, "ProgressRing")),
            col()
                .gap(6.0)
                .items_center()
                .child(
                    st::ProgressRing::determinate("ns-ring64", 0.64)
                        .size(56.0)
                        .label("64 percent")
                        .build(&theme),
                )
                .child(caption(state, &theme, "64 percent")),
        ]));

    let identity = col()
        .gap(10.0)
        .child(section_header(state, &theme, "Badges and identity"))
        .child(row().gap(30.0).children(vec![
            col()
                .gap(6.0)
                .child(st::InfoBadge::new("ns-badge-dot").build(&theme))
                .child(caption(state, &theme, "Dot")),
            col()
                .gap(6.0)
                .child(st::InfoBadge::value("ns-badge-value", 10).build(&theme))
                .child(caption(state, &theme, "Value")),
            col()
                .gap(6.0)
                .child(st::InfoBadge::value("ns-badge-large", 99).build(&theme))
                .child(caption(state, &theme, "Large")),
        ]))
        .child(
            el().h(1.0)
                .w_full()
                .fill(theme.colors.divider_stroke_default),
        )
        .child(
            row()
                .gap(14.0)
                .center_y()
                .child(
                    st::PersonPicture::new("ns-person")
                        .initials("AK")
                        .size(72.0)
                        .build(&theme),
                )
                .child(
                    col()
                        .gap(5.0)
                        .child(
                            text("PersonPicture")
                                .font(state.typeface().body_strong)
                                .color(theme.colors.text_primary),
                        )
                        .child(caption(
                            state,
                            &theme,
                            "Initials-based avatar, circular clipping",
                        )),
                ),
        );

    sheet(
        state,
        "Navigation and status",
        "Expanded navigation, tabs, breadcrumbs, selectors, status, progress, and identity",
        row().w_full().gap(16.0).children(vec![
            flex_sheet_card(&theme, "ns-nav-card", 486.0, 720.0, nav_content),
            flex(
                col()
                    .gap(16.0)
                    .child(row().w_full().gap(16.0).children(vec![
                        flex_sheet_card(&theme, "ns-tabs-card", 556.0, 142.0, tabs),
                        flex_sheet_card(&theme, "ns-wayfinding-card", 443.0, 142.0, wayfinding),
                    ]))
                    .child(full_sheet_card(
                        &theme,
                        "ns-infobars-card",
                        210.0,
                        row().w_full().gap(16.0).children(vec![
                            flex(col().child(infos), 1.0),
                            flex(col().child(infos_right), 1.0),
                        ]),
                    ))
                    .child(row().w_full().gap(16.0).children(vec![
                        flex_sheet_card(&theme, "ns-progress-card", 556.0, 320.0, progress),
                        flex_sheet_card(&theme, "ns-identity-card", 443.0, 320.0, identity),
                    ])),
                1013.0,
            ),
        ]),
    )
}

fn collections_layout(state: &State) -> El {
    let theme = state.theme();
    let mut overlays = OverlayLayer::new();

    let mut list = co::ListView::<State>::new("ns-list")
        .selection_mode(co::SelectionMode::Single)
        .selected("selected")
        .height(240.0);
    for (id, label) in [
        ("inbox", "Inbox"),
        ("selected", "Selected item"),
        ("archive", "Archive"),
        ("sent", "Sent items"),
        ("deleted", "Deleted items"),
    ] {
        list = list.item(co::ListViewItem::new(id, label));
    }
    let tree = co::TreeView::<State>::new("ns-tree")
        .nodes(vec![
            co::TreeNode::branch(
                "work",
                "Work Documents",
                vec![
                    co::TreeNode::new("spec", "XYZ Functional Spec"),
                    co::TreeNode::new("schedule", "Feature Schedule"),
                ],
            )
            .expanded(true),
            co::TreeNode::branch(
                "personal",
                "Personal Documents",
                vec![
                    co::TreeNode::branch(
                        "home",
                        "Home Remodel",
                        vec![
                            co::TreeNode::new("contractor", "Contractor Contact Info"),
                            co::TreeNode::new("paint", "Paint Color Scheme"),
                        ],
                    )
                    .expanded(true),
                ],
            )
            .expanded(true),
        ])
        .height(250.0)
        .build(&theme);

    let command_strip = mn::CommandBar::<State>::new(theme)
        .key("ns-command-bar")
        .primary_commands(vec![
            mn::CommandBarItem::button(
                "ns-command-add",
                IconSource::Fluent(FluentIcon::Add),
                "Add",
                |_: &mut State| {},
            ),
            mn::CommandBarItem::button(
                "ns-command-edit",
                IconSource::Fluent(FluentIcon::Edit),
                "Edit",
                |_: &mut State| {},
            ),
            mn::CommandBarItem::button(
                "ns-command-share",
                IconSource::Fluent(FluentIcon::Share),
                "Share",
                |_: &mut State| {},
            ),
        ])
        .secondary_commands(vec![mn::CommandBarItem::button(
            "ns-command-settings",
            IconSource::Fluent(FluentIcon::Settings),
            "Settings",
            |_: &mut State| {},
        )])
        .build(&mut overlays);

    let collections = col()
        .gap(8.0)
        .child(command_strip)
        .child(
            row()
                .gap(18.0)
                .center_y()
                .child(caption(state, &theme, "ListView").w(190.0))
                .child(caption(state, &theme, "TreeView")),
        )
        .child(row().w_full().gap(20.0).children(vec![
            col().w(250.0).child(list.build(&theme)),
            flex(col().child(tree), 1.0),
        ]));

    let calendar = dt::CalendarView::<State>::new("ns-calendar", 2026, 11)
        .selected_date(dt::WinUiDate::new(2026, 11, 30).into())
        .build(&theme);
    let color = col()
        .gap(8.0)
        .child(section_header(state, &theme, "ColorPicker"))
        .child(
            bi::ColorPicker::<State>::new("ns-color", state.basic_input.color)
                .spectrum_size(250.0)
                .alpha_slider(false)
                .build(&theme),
        );

    let expander = col()
        .gap(10.0)
        .child(section_header(state, &theme, "Expander"))
        .child(row().w_full().gap(18.0).children(vec![
            flex(
                ly::Expander::<State>::new("ns-exp-collapsed", "Collapsed expander")
                    .expanded(false)
                    .content(caption(state, &theme, "Collapsed content"))
                    .build(&theme),
                1.0,
            ),
            flex(
                ly::Expander::<State>::new("ns-exp-expanded", "Expanded expander")
                    .expanded(true)
                    .content(
                        caption(
                            state,
                            &theme,
                            "Expanded content uses the native header chevron, spacing, card fill, and disclosure motion.",
                        )
                        .wrap(),
                    )
                    .build(&theme),
                1.0,
            ),
        ]))
        .child(caption(
            state,
            &theme,
            "Collapsed and expanded states are represented side by side.",
        ));

    let pickers = row().w_full().gap(14.0).children(vec![
        col()
            .gap(6.0)
            .child(caption(state, &theme, "DatePicker"))
            .child(
                dt::DatePicker::<State>::new("ns-date-picker")
                    .date(state.datetime.date)
                    .width(280.0)
                    .build(&theme, &mut overlays),
            ),
        col()
            .gap(6.0)
            .child(caption(state, &theme, "TimePicker"))
            .child(
                dt::TimePicker::<State>::new("ns-time-picker")
                    .time(state.datetime.time)
                    .width(210.0)
                    .build(&theme, &mut overlays),
            ),
    ]);

    let dialog_preview = dg::ContentDialog::<State>::new(theme)
        .key("ns-dialog")
        .title("Save your work?")
        .body("ContentDialog preview with native surface, text, and button composition.")
        .secondary_button("Cancel", |_: &mut State| {})
        .close_button("Save", |_: &mut State| {})
        .default_button(dg::DefaultButton::Close)
        .button_layout(dg::DialogButtonLayout::End)
        .build_card()
        .w_full();
    let menu_preview = col()
        .gap(6.0)
        .child(caption(state, &theme, "MenuFlyout preview"))
        .child(
            dg::MenuFlyout::<State>::new(theme)
                .key("ns-menu")
                .entry(dg::MenuFlyoutEntry::<State>::toggle(
                    "rating",
                    "By rating",
                    true,
                    |_: &mut State| {},
                ))
                .entry(dg::MenuFlyoutEntry::<State>::toggle(
                    "match",
                    "By match",
                    false,
                    |_: &mut State| {},
                ))
                .entry(dg::MenuFlyoutEntry::<State>::toggle(
                    "distance",
                    "By distance",
                    false,
                    |_: &mut State| {},
                ))
                .entry(dg::MenuFlyoutEntry::separator())
                .entry(
                    dg::MenuFlyoutEntry::<State>::item(
                        "disabled",
                        "Disabled item",
                        |_: &mut State| {},
                    )
                    .disabled(true),
                )
                .build_surface()
                .w_full(),
        );
    let tip_preview = dg::TeachingTip::<State>::new(theme)
        .key("ns-tip")
        .title("TeachingTip preview")
        .subtitle("Non-blocking targeted guidance with hero spacing, close affordance, and action buttons.")
        .action_button("Got it", |_: &mut State| {})
        .close_button("Not now", |_: &mut State| {})
        .build_card()
        .w_full();
    let popup_previews = row().w_full().gap(10.0).children(vec![
        flex(dialog_preview, 320.0),
        flex(menu_preview, 150.0),
        flex(tip_preview, 320.0),
    ]);

    sheet(
        state,
        "Collections, layout, pickers, and dialogs",
        "Native collection controls, calendar and color surfaces, command layout, and popup anatomy",
        col()
            .w_full()
            .gap(16.0)
            .child(row().w_full().gap(16.0).children(vec![
                flex_sheet_card(&theme, "ns-collections-card", 700.0, 410.0, collections),
                flex_sheet_card(
                    &theme,
                    "ns-calendar-card",
                    336.0,
                    410.0,
                    col()
                        .gap(8.0)
                        .child(section_header(state, &theme, "CalendarView"))
                        .child(calendar),
                ),
                flex_sheet_card(&theme, "ns-color-card", 487.0, 410.0, color),
            ]))
            .child(row().w_full().gap(16.0).children(vec![
                flex_sheet_card(&theme, "ns-expander-card", 680.0, 300.0, expander),
                flex_sheet_card(
                    &theme,
                    "ns-pickers-popups-card",
                    850.0,
                    300.0,
                    col().gap(10.0).child(pickers).child(popup_previews),
                ),
            ])),
    )
}
