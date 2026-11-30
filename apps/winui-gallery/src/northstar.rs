use winui_rune::controls::{
    basic_input as bi, collections as co, datetime as dt, dialogs as dg, layout as ly,
    navigation as nav, status as st, text as tx,
};
use winui_rune::prelude::*;
use winui_rune::rune::{Color, El, col, el, row, text};

use crate::state::{NorthStarScene, State};

fn sheet_card(theme: &WinUiTheme, key: &'static str, width: f32, height: f32, content: El) -> El {
    col()
        .key(key)
        .w(width)
        .h(height)
        .padding(18.0)
        .gap(12.0)
        .radius(8.0)
        .fill(theme.colors.card_bg_default)
        .border(1.0, theme.colors.card_stroke_default)
        .child(content)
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
                .font(state.typeface().caption)
                .color(theme.colors.text_secondary),
        )
}

fn sheet(state: &State, title: &'static str, subtitle: &'static str, body: El) -> El {
    let theme = state.theme();
    col()
        .key("northstar-sheet")
        .w_full()
        .h_full()
        .padding(24.0)
        .gap(14.0)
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

fn caption(theme: &WinUiTheme, value: impl Into<String>) -> El {
    text(value)
        .font(WinUiType::medeo().caption)
        .color(theme.colors.text_secondary)
}

fn basic_input(state: &State) -> El {
    let theme = state.theme();
    let buttons = col()
        .gap(14.0)
        .child(caption(&theme, "Buttons"))
        .child(row().gap(8.0).children(vec![
                bi::Button::<State>::new("ns-standard", "Standard").build(&theme),
                bi::Button::<State>::new("ns-accent", "Accent")
                    .variant(bi::ButtonVariant::Accent)
                    .build(&theme),
                bi::Button::<State>::new("ns-disabled", "Disabled")
                    .disabled(true)
                    .build(&theme),
            ]))
        .child(bi::HyperlinkButton::<State>::new("ns-link", "HyperlinkButton").build(&theme))
        .child(
            bi::ToggleButton::<State>::new("ns-toggle", "ToggleButton")
                .checked(true)
                .width(150.0)
                .build(&theme),
        )
        .child(
            bi::DropDownButton::<State>::new("ns-drop", "DropDownButton")
                .width(166.0)
                .build(&theme),
        )
        .child(
            bi::SplitButton::<State>::new("ns-split", "SplitButton")
                .width(166.0)
                .build(&theme),
        )
        .child(caption(
            &theme,
            "Standard, accent, disabled, hyperlink, toggle, dropdown, and split variants.",
        ));
    let selection = col()
        .gap(12.0)
        .child(caption(&theme, "Selection"))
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
        .child(el().h(1.0).fill(theme.colors.card_stroke_default))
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
        .gap(12.0)
        .child(caption(&theme, "Switches and sliders"))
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
        .child(
            bi::Slider::<State>::new("ns-slider", 72.0)
                .header("Horizontal slider with ticks")
                .range(0.0, 100.0)
                .tick_placement(bi::TickPlacement::BottomRight)
                .tick_frequency(25.0)
                .build(&theme),
        );
    let combo_rating = row().gap(18.0).children(vec![
        col()
            .gap(10.0)
            .child(caption(&theme, "ComboBox"))
            .child(caption(&theme, "Choose an item"))
            .child(
                el().key("ns-combo-1")
                    .w(210.0)
                    .h(32.0)
                    .padding(8.0)
                    .fill(theme.colors.control_fill_default)
                    .radius(4.0)
                    .border(1.0, theme.colors.control_stroke_default)
                    .child(caption(&theme, "Selected item")),
            )
            .child(
                el().key("ns-combo-2")
                    .w(210.0)
                    .h(32.0)
                    .padding(8.0)
                    .fill(theme.colors.control_fill_disabled)
                    .radius(4.0)
                    .child(caption(&theme, "Disabled ComboBox")),
            ),
        col()
            .gap(12.0)
            .child(caption(&theme, "RatingControl"))
            .child(
                bi::RatingControl::<State>::new("ns-rating")
                    .value(Some(3.0))
                    .caption("312 ratings")
                    .build(&theme),
            )
            .child(
                bi::RatingControl::<State>::new("ns-rating-disabled")
                    .disabled(true)
                    .caption("Interactive and disabled rating states")
                    .build(&theme),
            ),
    ]);
    let language = col()
        .gap(14.0)
        .child(caption(&theme, "Focus, rest, pressed, and disabled visual language"))
        .child(text("Every control on this sheet is a native Microsoft.UI.Xaml control rendered by the installed Windows App SDK. The capture is intended as a pixel reference for control geometry, foreground/background fills, borders, corner radii, focus visuals, and state layering.").font(state.typeface().body).color(theme.colors.text_secondary).wrap())
        .child(row().gap(10.0).children(vec![
            bi::Button::<State>::new("ns-rest", "Rest").build(&theme),
            bi::Button::<State>::new("ns-accent-rest", "Accent rest").variant(bi::ButtonVariant::Accent).build(&theme),
            bi::ToggleButton::<State>::new("ns-toggled-on", "Toggled on").checked(true).width(110.0).build(&theme),
        ]));
    sheet(
        state,
        "Basic input",
        "Core WinUI 3 input controls and states",
        col()
            .gap(14.0)
            .child(row().gap(14.0).children(vec![
                sheet_card(&theme, "ns-buttons-card", 560.0, 370.0, buttons),
                sheet_card(&theme, "ns-selection-card", 470.0, 370.0, selection),
                sheet_card(&theme, "ns-switch-card", 477.0, 370.0, switches),
            ]))
            .child(row().gap(14.0).children(vec![
                sheet_card(&theme, "ns-combo-rating-card", 560.0, 292.0, combo_rating),
                sheet_card(&theme, "ns-language-card", 961.0, 292.0, language),
            ])),
    )
}

fn text_inputs(state: &State) -> El {
    let theme = state.theme();
    let ramp_entries = [
        (
            "Caption 12/16",
            WinUiType::medeo().caption,
            "The quick brown fox jumps over the lazy dog",
        ),
        (
            "Body 14/20",
            WinUiType::medeo().body,
            "The quick brown fox jumps over the lazy dog",
        ),
        (
            "BodyStrong",
            WinUiType::medeo().body_strong,
            "The quick brown fox jumps over the lazy dog",
        ),
        (
            "BodyLarge",
            WinUiType::medeo().body_large,
            "The quick brown fox jumps over the lazy dog",
        ),
        (
            "Subtitle 20/28",
            WinUiType::medeo().subtitle,
            "The quick brown fox jumps over the lazy dog",
        ),
        (
            "Title 28/36",
            WinUiType::medeo().title,
            "The quick brown fox jumps",
        ),
        (
            "TitleLarge",
            WinUiType::medeo().title_large,
            "The quick brown fox",
        ),
    ];
    let mut ramp = col().gap(10.0).child(caption(&theme, "Type ramp"));
    for (label, font, sample) in ramp_entries {
        ramp.push_child(
            row()
                .gap(18.0)
                .center_y()
                .child(caption(&theme, label).w(110.0))
                .child(text(sample).font(font).color(theme.colors.text_primary)),
        );
    }
    ramp.push_child(el().h(1.0).fill(theme.colors.card_stroke_default));
    ramp.push_child(caption(&theme, "Display 68/92 SemiBold"));
    ramp.push_child(
        text("Display")
            .font(state.typeface().display)
            .color(theme.colors.text_primary),
    );
    let boxes = col()
        .gap(10.0)
        .child(caption(&theme, "TextBox"))
        .child(
            tx::TextBox::<State>::new("ns-tb-placeholder", &state.text_input.single_line)
                .header("Placeholder")
                .placeholder("Enter text here")
                .width(320.0)
                .build(&theme),
        )
        .child(
            tx::TextBox::<State>::new("ns-tb-filled", &state.text_input.filled)
                .header("Filled")
                .width(320.0)
                .build(&theme),
        )
        .child(
            tx::TextBox::<State>::new("ns-tb-disabled", &state.text_input.filled)
                .header("Disabled")
                .disabled(true)
                .width(320.0)
                .build(&theme),
        )
        .child(
            tx::TextBox::<State>::new("ns-tb-multiline", &state.text_input.multiline)
                .header("Multiline")
                .multiline(true)
                .width(320.0)
                .build(&theme),
        );
    let specialized = col()
        .gap(10.0)
        .child(caption(&theme, "Specialized input"))
        .child(
            tx::PasswordBox::<State>::new("ns-password", &state.text_input.password)
                .header("PasswordBox")
                .width(330.0)
                .build(&theme),
        )
        .child(
            tx::NumberBox::<State>::new("ns-number", &state.text_input.number)
                .header("NumberBox with inline spin buttons")
                .width(330.0)
                .build(&theme),
        )
        .child(
            tx::AutoSuggestBox::<State>::new("ns-suggest", &state.text_input.suggest)
                .header("AutoSuggestBox")
                .width(330.0)
                .build(&theme),
        );
    let anatomy = row()
        .gap(30.0)
        .children(vec![
            col().grow(1.0).gap(12.0).child(caption(&theme, "Input anatomy")).child(text("The input surfaces use the native control fill, stroke, elevation border, corner radius, caret, selection, placeholder, header, and disabled treatments supplied by WinUI.").font(state.typeface().body).color(theme.colors.text_secondary).wrap()),
            col().w(320.0).gap(10.0).child(caption(&theme, "Focus visual target")).child(tx::TextBox::<State>::new("ns-focus-target", &state.text_input.single_line).placeholder("Click or tab into this field").width(320.0).build(&theme)).child(caption(&theme, "With description")).child(tx::TextBox::<State>::new("ns-description-input", &state.text_input.single_line).placeholder("Additional input").width(320.0).build(&theme)).child(caption(&theme, "Placeholder, filled, disabled, and multiline states are represented.")),
        ]);
    sheet(
        state,
        "Text and textual input",
        "Official WinUI type ramp and native text input controls",
        col().gap(14.0).child(row().gap(14.0).children(vec![
            sheet_card(&theme, "ns-type-card", 594.0, 680.0, ramp),
            col().grow(1.0).gap(14.0).children(vec![
                sheet_card(
                    &theme,
                    "ns-inputs-card",
                    927.0,
                    392.0,
                    row().gap(40.0).children(vec![boxes, specialized]),
                ),
                sheet_card(&theme, "ns-anatomy-card", 927.0, 274.0, anatomy),
            ]),
        ])),
    )
}

fn navigation_status(state: &State) -> El {
    let theme = state.theme();
    let nav_content = row().h_full().children(vec![
        col().w(240.0).h_full().padding(14.0).gap(8.0).fill(theme.colors.layer_fill_default).child(el().h(32.0).fill(theme.colors.control_fill_default).radius(4.0).padding(8.0).child(caption(&theme, "Search"))).child(nav_row(&theme, FluentIcon::Home, "Home", true)).child(nav_row(&theme, FluentIcon::Library, "Library", false)).child(nav_row(&theme, FluentIcon::Favorite, "Favorites", false)).child(nav_row(&theme, FluentIcon::Download, "Downloads", false)).child(nav_row(&theme, FluentIcon::Settings, "Settings", false)).child(el().grow(1.0)).child(el().h(1.0).fill(theme.colors.divider_stroke_default)).child(nav_row(&theme, FluentIcon::Person, "Account", false)).child(nav_row(&theme, FluentIcon::Help, "Help", false)),
        col().grow(1.0).center().gap(18.0).fill(theme.colors.card_bg_secondary).child(text("North Star").font(state.typeface().title).color(theme.colors.text_primary)).child(col().w(210.0).gap(8.0).child(text("Selected content").font(state.typeface().subtitle).color(theme.colors.text_primary)).child(caption(&theme, "The expanded pane shows the native selected-item vertical pill, icon foregrounds, search box, separator, footer items, typography, hover sizing, and content layer fill.").max_w(210.0).wrap())),
    ]);
    let tabs = nav::TabView::<State>::new(theme)
        .key("ns-tabs")
        .tabs(vec![
            nav::TabItem::new("overview", "Overview").closable(false),
            nav::TabItem::new("controls", "Controls"),
            nav::TabItem::new("tokens", "Tokens"),
        ])
        .selected("overview")
        .content(el().h(48.0))
        .build();
    let wayfinding = col()
        .gap(18.0)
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
                .number_of_pages(6)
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
        .gap(16.0)
        .child(caption(&theme, "Progress"))
        .child(
            st::ProgressBar::determinate("ns-progress", 0.74)
                .width(330.0)
                .label("Determinate")
                .build(&theme),
        )
        .child(
            st::ProgressBar::indeterminate("ns-indeterminate")
                .width(330.0)
                .animated(false)
                .build(&theme),
        )
        .child(row().gap(24.0).children(vec![
                st::ProgressRing::indeterminate("ns-ring")
                    .size(32.0)
                    .build(&theme),
                st::ProgressRing::determinate("ns-ring64", 0.64)
                    .label("64 percent")
                    .build(&theme),
            ]));
    let identity = col()
        .gap(18.0)
        .child(caption(&theme, "Badges and identity"))
        .child(row().gap(30.0).children(vec![
                col()
                    .gap(6.0)
                    .child(st::InfoBadge::new("ns-badge-dot").build(&theme))
                    .child(caption(&theme, "Dot")),
                col()
                    .gap(6.0)
                    .child(st::InfoBadge::value("ns-badge-value", 10).build(&theme))
                    .child(caption(&theme, "Value")),
                col()
                    .gap(6.0)
                    .child(st::InfoBadge::value("ns-badge-large", 120).build(&theme))
                    .child(caption(&theme, "Large")),
            ]))
        .child(
            row()
                .gap(14.0)
                .center_y()
                .child(
                    st::PersonPicture::new("ns-person")
                        .initials("AK")
                        .size(70.0)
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
                        .child(caption(&theme, "Initials-based avatar, circular clipping")),
                ),
        );
    sheet(
        state,
        "Navigation and status",
        "Expanded navigation, tabs, breadcrumbs, selectors, status, progress, and identity",
        row().gap(14.0).children(vec![
            sheet_card(&theme, "ns-nav-card", 486.0, 720.0, nav_content),
            col().grow(1.0).gap(14.0).children(vec![
                row().gap(14.0).children(vec![
                    sheet_card(&theme, "ns-tabs-card", 556.0, 142.0, tabs),
                    sheet_card(&theme, "ns-wayfinding-card", 443.0, 142.0, wayfinding),
                ]),
                sheet_card(
                    &theme,
                    "ns-infobars-card",
                    1013.0,
                    210.0,
                    row().gap(14.0).children(vec![
                        col().grow(1.0).child(infos),
                        col().grow(1.0).child(infos_right),
                    ]),
                ),
                row().gap(14.0).children(vec![
                    sheet_card(&theme, "ns-progress-card", 556.0, 320.0, progress),
                    sheet_card(&theme, "ns-identity-card", 443.0, 320.0, identity),
                ]),
            ]),
        ]),
    )
}

fn nav_row(theme: &WinUiTheme, icon: FluentIcon, label: &'static str, selected: bool) -> El {
    row()
        .key(format!("ns-nav-{label}"))
        .h(34.0)
        .center_y()
        .gap(12.0)
        .padding(8.0)
        .radius(5.0)
        .fill(if selected {
            theme.colors.subtle_fill_secondary
        } else {
            Color::TRANSPARENT
        })
        .child(icon.el(
            16.0,
            if selected {
                theme.colors.accent_fill_default
            } else {
                theme.colors.text_primary
            },
        ))
        .child(
            text(label)
                .font(WinUiType::medeo().body)
                .color(theme.colors.text_primary),
        )
}

fn collections_layout(state: &State) -> El {
    let theme = state.theme();
    let mut list = co::ListView::<State>::new("ns-list")
        .selection_mode(co::SelectionMode::Single)
        .selected("selected")
        .height(240.0);
    for (id, label, _selected) in [
        ("inbox", "Inbox", false),
        ("selected", "Selected item", true),
        ("archive", "Archive", false),
        ("sent", "Sent items", false),
        ("deleted", "Deleted items", false),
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
    let command_strip = row().gap(4.0).children(vec![
        el().grow(1.0),
        bi::Button::<State>::new("ns-command-add", "Add")
            .variant(bi::ButtonVariant::Subtle)
            .leading_icon(IconSource::Fluent(FluentIcon::Add))
            .build(&theme),
        bi::Button::<State>::new("ns-command-edit", "Edit")
            .variant(bi::ButtonVariant::Subtle)
            .leading_icon(IconSource::Fluent(FluentIcon::Edit))
            .build(&theme),
        bi::Button::<State>::new("ns-command-share", "Share")
            .variant(bi::ButtonVariant::Subtle)
            .leading_icon(IconSource::Fluent(FluentIcon::Share))
            .build(&theme),
        bi::Button::<State>::new("ns-command-more", "")
            .variant(bi::ButtonVariant::Subtle)
            .leading_icon(IconSource::Fluent(FluentIcon::More))
            .build(&theme),
    ]);
    let collections = col()
        .gap(8.0)
        .child(command_strip)
        .child(
            row()
                .gap(18.0)
                .center_y()
                .child(caption(&theme, "ListView").w(190.0))
                .child(caption(&theme, "TreeView")),
        )
        .child(row().gap(20.0).children(vec![
            col().w(250.0).child(list.build(&theme)),
            col().grow(1.0).child(tree),
        ]));
    let calendar = dt::CalendarView::<State>::new("ns-calendar", 2026, 11)
        .selected_date(winui_rune::controls::datetime::WinUiDate::new(2026, 11, 30).into())
        .width(290.0)
        .build(&theme);
    let color = col().gap(8.0).child(caption(&theme, "ColorPicker")).child(
        bi::ColorPicker::<State>::new("ns-color", state.basic_input.color)
            .spectrum_size(250.0)
            .alpha_slider(false)
            .build(&theme),
    );
    let expander = col().gap(14.0).child(caption(&theme, "Expander")).child(row().gap(18.0).children(vec![ly::Expander::<State>::new("ns-exp-collapsed", "Collapsed expander").expanded(false).content(caption(&theme, "Collapsed content")).build(&theme).w(320.0), ly::Expander::<State>::new("ns-exp-expanded", "Expanded expander").expanded(true).content(caption(&theme, "Expanded content uses the native header chevron, spacing, card fill, and disclosure motion.").max_w(245.0).wrap()).build(&theme).w(320.0)])).child(caption(&theme, "Collapsed and expanded states are represented side by side."));
    let pickers = col().gap(10.0).child(row().gap(14.0).children(vec![
            col().child(caption(&theme, "DatePicker")).child(
                el().w(190.0)
                    .h(30.0)
                    .fill(theme.colors.control_fill_default)
                    .radius(4.0)
                    .center()
                    .child(caption(&theme, "month       day       year")),
            ),
            col().child(caption(&theme, "TimePicker")).child(
                el().w(190.0)
                    .h(30.0)
                    .fill(theme.colors.control_fill_default)
                    .radius(4.0)
                    .center()
                    .child(caption(&theme, "hour       minute       AM")),
            ),
        ]));
    let popup_previews = row().gap(10.0).children(vec![
        dg::ContentDialog::<State>::new(theme).key("ns-dialog").title("Save your work?").body("ContentDialog preview with native surface, text, and button composition.").primary_button("Save", |_| {}).close_button("Cancel", |_| {}).build_card().w(320.0),
        dg::MenuFlyout::<State>::new(theme).key("ns-menu").entry(dg::MenuFlyoutEntry::<State>::toggle("rating", "By rating", true, |_| {})).entry(dg::MenuFlyoutEntry::<State>::toggle("match", "By match", false, |_| {})).entry(dg::MenuFlyoutEntry::<State>::toggle("distance", "By distance", false, |_| {})).entry(dg::MenuFlyoutEntry::separator()).entry(dg::MenuFlyoutEntry::<State>::item("disabled", "Disabled item", |_| {}).disabled(true)).build_surface().w(150.0),
        dg::TeachingTip::<State>::new(theme).key("ns-tip").title("TeachingTip preview").subtitle("Non-blocking targeted guidance with hero spacing, close affordance, and action buttons.").action_button("Got it", |_| {}).close_button("Not now", |_| {}).build_card().w(270.0),
    ]);
    sheet(
        state,
        "Collections, layout, pickers, and dialogs",
        "Native collection controls, calendar and color surfaces, command layout, and popup anatomy",
        col()
            .gap(14.0)
            .child(row().gap(14.0).children(vec![
                    sheet_card(&theme, "ns-collections-card", 720.0, 410.0, collections),
                    sheet_card(
                        &theme,
                        "ns-calendar-card",
                        300.0,
                        410.0,
                        col()
                            .gap(8.0)
                            .child(caption(&theme, "CalendarView"))
                            .child(calendar),
                    ),
                    sheet_card(&theme, "ns-color-card", 487.0, 410.0, color),
                ]))
            .child(row().gap(14.0).children(vec![
                sheet_card(&theme, "ns-expander-card", 720.0, 270.0, expander),
                sheet_card(
                    &theme,
                    "ns-pickers-popups-card",
                    803.0,
                    270.0,
                    col().gap(10.0).child(pickers).child(popup_previews),
                ),
            ])),
    )
}
