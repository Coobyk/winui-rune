use winui_rune::controls::{
    basic_input as bi, collections as co, datetime as dt, dialogs as dg, layout as ly, menus as mn,
    navigation as nav, status as st, text as tx,
};
use winui_rune::prelude::*;
use winui_rune::rune::{Align, El, Side, TextEdit, col, el, row, spacer, text};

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
    let ns = &state.northstar_state.basic_input;
    let buttons = col()
        .gap(12.0)
        .child(section_header(state, &theme, "Buttons"))
        .child(row().gap(10.0).children(vec![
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
                .checked(ns.toggle_checked)
                .width(170.0)
                .on_toggle(|s: &mut State, checked| {
                    s.northstar_state.basic_input.toggle_checked = checked;
                })
                .build(&theme),
        )
        .child(
            bi::DropDownButton::<State>::new("ns-drop", "DropDownButton")
                .width(190.0)
                .expanded(ns.dropdown_open)
                .on_press(|s: &mut State| {
                    let ns = &mut s.northstar_state.basic_input;
                    ns.dropdown_open = !ns.dropdown_open;
                    if ns.dropdown_open {
                        ns.split_dropdown_open = false;
                        ns.combo_open = false;
                    }
                })
                .build(&theme),
        )
        .child(
            bi::SplitButton::<State>::new("ns-split", "SplitButton")
                .width(190.0)
                .expanded(ns.split_dropdown_open)
                .on_primary_press(|_: &mut State| {})
                .on_dropdown_press(|s: &mut State| {
                    let ns = &mut s.northstar_state.basic_input;
                    ns.split_dropdown_open = !ns.split_dropdown_open;
                    if ns.split_dropdown_open {
                        ns.dropdown_open = false;
                        ns.combo_open = false;
                    }
                })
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
        .gap(12.0)
        .child(section_header(state, &theme, "Selection"))
        .child(
            bi::CheckBox::<State>::new("ns-check-off", "Unchecked")
                .check_state(ns.check_unchecked)
                .on_change(|s: &mut State, value| {
                    s.northstar_state.basic_input.check_unchecked = value;
                })
                .build(&theme),
        )
        .child(
            bi::CheckBox::<State>::new("ns-check-on", "Checked")
                .check_state(ns.check_checked)
                .on_change(|s: &mut State, value| {
                    s.northstar_state.basic_input.check_checked = value;
                })
                .build(&theme),
        )
        .child(
            bi::CheckBox::<State>::new("ns-check-ind", "Indeterminate")
                .check_state(ns.check_indeterminate)
                .on_change(|s: &mut State, value| {
                    s.northstar_state.basic_input.check_indeterminate = value;
                })
                .build(&theme),
        )
        .child(
            bi::CheckBox::<State>::new("ns-check-disabled", "Disabled")
                .checked(true)
                .disabled(true)
                .build(&theme),
        )
        .child(el().h(1.0).w_full().fill(theme.colors.card_stroke_default))
        .child(
            col()
                .role("radiogroup")
                .focus_group()
                .gap(12.0)
                .child(
                    bi::RadioButton::<State>::new("ns-radio-off", "RadioButton unchecked")
                        .checked(ns.radio_selection == "off")
                        .on_change(|s: &mut State, checked| {
                            if checked {
                                s.northstar_state.basic_input.radio_selection = "off".into();
                            }
                        })
                        .build(&theme),
                )
                .child(
                    bi::RadioButton::<State>::new("ns-radio-on", "RadioButton checked")
                        .checked(ns.radio_selection == "on")
                        .on_change(|s: &mut State, checked| {
                            if checked {
                                s.northstar_state.basic_input.radio_selection = "on".into();
                            }
                        })
                        .build(&theme),
                ),
        )
        .child(
            bi::RadioButton::<State>::new("ns-radio-disabled", "RadioButton disabled")
                .disabled(true)
                .build(&theme),
        );

    let switches = col()
        .gap(14.0)
        .child(section_header(state, &theme, "Switches and sliders"))
        .child(
            bi::ToggleSwitch::<State>::new("ns-switch-off")
                .header("ToggleSwitch off")
                .on(ns.switch_off_value)
                .on_change(|s: &mut State, on| {
                    s.northstar_state.basic_input.switch_off_value = on;
                })
                .build(&theme),
        )
        .child(
            bi::ToggleSwitch::<State>::new("ns-switch-on")
                .header("ToggleSwitch on")
                .on(ns.switch_on_value)
                .on_change(|s: &mut State, on| {
                    s.northstar_state.basic_input.switch_on_value = on;
                })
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
            bi::Slider::<State>::new("ns-slider", ns.slider_value)
                .width(330.0)
                .range(0.0, 100.0)
                .tick_placement(bi::TickPlacement::Outside)
                .tick_frequency(20.0)
                .on_change(|s: &mut State, value| {
                    s.northstar_state.basic_input.slider_value = value;
                })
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
                    bi::ComboBoxItem::new("First item"),
                    bi::ComboBoxItem::new("Selected item"),
                    bi::ComboBoxItem::new("Third item"),
                    bi::ComboBoxItem::new("Disabled item").disabled(true),
                ])
                .selected(ns.combo_selected)
                .open(ns.combo_open)
                .width(250.0)
                .on_toggle(|s: &mut State| {
                    let ns = &mut s.northstar_state.basic_input;
                    ns.combo_open = !ns.combo_open;
                    if ns.combo_open {
                        ns.dropdown_open = false;
                        ns.split_dropdown_open = false;
                    }
                })
                .on_close(|s: &mut State| {
                    s.northstar_state.basic_input.combo_open = false;
                })
                .on_select(|s: &mut State, index| {
                    s.northstar_state.basic_input.combo_selected = Some(index);
                })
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
                .value(ns.rating)
                .caption("312 ratings")
                .on_change(|s: &mut State, rating| {
                    s.northstar_state.basic_input.rating = rating;
                })
                .build(&theme),
        )
        .child(
            bi::RatingControl::<State>::new("ns-rating-disabled")
                .value(Some(4.0))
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
                .checked(ns.language_toggle_checked)
                .width(130.0)
                .on_toggle(|s: &mut State, checked| {
                    s.northstar_state.basic_input.language_toggle_checked = checked;
                })
                .build(&theme),
        ]));

    if ns.dropdown_open {
        dg::MenuFlyout::<State>::new(theme)
            .key("ns-drop-menu")
            .entry(dg::MenuFlyoutEntry::item(
                "ns-drop-menu-first",
                "First command",
                |s: &mut State| {
                    s.northstar_state.basic_input.dropdown_open = false;
                },
            ))
            .entry(dg::MenuFlyoutEntry::item(
                "ns-drop-menu-second",
                "Second command",
                |s: &mut State| {
                    s.northstar_state.basic_input.dropdown_open = false;
                },
            ))
            .on_dismiss(|s: &mut State| {
                s.northstar_state.basic_input.dropdown_open = false;
            })
            .mount("ns-drop", &mut combo_overlays);
    }
    if ns.split_dropdown_open {
        dg::MenuFlyout::<State>::new(theme)
            .key("ns-split-menu")
            .placement(Side::Bottom, Align::End)
            .entry(dg::MenuFlyoutEntry::item(
                "ns-split-menu-first",
                "First command",
                |s: &mut State| {
                    s.northstar_state.basic_input.split_dropdown_open = false;
                },
            ))
            .entry(dg::MenuFlyoutEntry::item(
                "ns-split-menu-second",
                "Second command",
                |s: &mut State| {
                    s.northstar_state.basic_input.split_dropdown_open = false;
                },
            ))
            .on_dismiss(|s: &mut State| {
                s.northstar_state.basic_input.split_dropdown_open = false;
            })
            .mount("ns-split-dropdown", &mut combo_overlays);
    }

    let content = sheet(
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
    );
    winui_root(&theme, content, combo_overlays)
}

const CONTROL_SUGGESTIONS: &[&str] = &[
    "Button",
    "BreadcrumbBar",
    "CalendarView",
    "ToggleButton",
    "TextBox",
];

fn control_suggestions(query: &str) -> Vec<&'static str> {
    let query = query.to_ascii_lowercase();
    CONTROL_SUGGESTIONS
        .iter()
        .copied()
        .filter(|item| item.to_ascii_lowercase().contains(&query))
        .collect()
}

fn text_inputs(state: &State) -> El {
    let theme = state.theme();
    let typeface = state.typeface();
    let ns = &state.northstar_state.text_inputs;
    let mut overlays = OverlayLayer::new();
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
        .gap(14.0)
        .items_center()
        .child(section_header(state, &theme, "TextBox").w_full())
        .child(
            tx::TextBox::<State>::new("ns-tb-placeholder", &ns.placeholder)
                .fonts(state.font_preference)
                .header("Placeholder")
                .placeholder("Enter text here")
                .width(330.0)
                .on_edit(|s: &mut State| &mut s.northstar_state.text_inputs.placeholder)
                .build(&theme),
        )
        .child(
            tx::TextBox::<State>::new("ns-tb-filled", &ns.filled)
                .fonts(state.font_preference)
                .header("Filled")
                .width(330.0)
                .on_edit(|s: &mut State| &mut s.northstar_state.text_inputs.filled)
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
            tx::TextBox::<State>::new("ns-tb-multiline", &ns.multiline)
                .fonts(state.font_preference)
                .header("Multiline")
                .multiline(true)
                .width(330.0)
                .min_height(78.0)
                .on_edit(|s: &mut State| &mut s.northstar_state.text_inputs.multiline)
                .build(&theme),
        );
    let suggestions = control_suggestions(&ns.suggest.text);
    let specialized = col()
        .grow(1.0)
        .shrink()
        .min_w(0.0)
        .gap(14.0)
        .items_center()
        .child(section_header(state, &theme, "Specialized input").w_full())
        .child(
            tx::PasswordBox::<State>::new("ns-password", &ns.password)
                .fonts(state.font_preference)
                .header("PasswordBox")
                .revealed(ns.password_revealed)
                .width(330.0)
                .on_edit(|s: &mut State| &mut s.northstar_state.text_inputs.password)
                .on_reveal_change(|s: &mut State, revealed, _| {
                    s.northstar_state.text_inputs.password_revealed = revealed;
                })
                .build(&theme),
        )
        .child(
            tx::NumberBox::<State>::new("ns-number", &ns.number)
                .fonts(state.font_preference)
                .header("NumberBox with inline spin buttons")
                .width(330.0)
                .state_access(|s: &mut State| &mut s.northstar_state.text_inputs.number)
                .build(&theme),
        )
        .child(
            tx::AutoSuggestBox::<State>::new("ns-suggest", &ns.suggest)
                .fonts(state.font_preference)
                .header("AutoSuggestBox")
                .suggestions(suggestions)
                .open(ns.suggest_open)
                .highlighted_index(ns.suggest_highlight)
                .width(330.0)
                .on_edit(|s: &mut State| &mut s.northstar_state.text_inputs.suggest)
                .on_input_change(|s: &mut State, _| {
                    s.northstar_state.text_inputs.suggest_open = true;
                    s.northstar_state.text_inputs.suggest_highlight =
                        (!control_suggestions(&s.northstar_state.text_inputs.suggest.text)
                            .is_empty())
                        .then_some(0);
                })
                .on_focus_within_change(|s: &mut State, within, _| {
                    s.northstar_state.text_inputs.suggest_open = within;
                    if within {
                        if s.northstar_state.text_inputs.suggest_highlight.is_none() {
                            s.northstar_state.text_inputs.suggest_highlight =
                                (!control_suggestions(&s.northstar_state.text_inputs.suggest.text)
                                    .is_empty())
                                .then_some(0);
                        }
                    } else {
                        s.northstar_state.text_inputs.suggest_highlight = None;
                    }
                })
                .on_suggestion_chosen(|s: &mut State, _, _| {
                    s.northstar_state.text_inputs.suggest_open = false;
                    s.northstar_state.text_inputs.suggest_highlight = None;
                })
                .on_highlight_change(|s: &mut State, index, _| {
                    s.northstar_state.text_inputs.suggest_highlight = index;
                })
                .on_popup_dismiss(|s: &mut State, _| {
                    s.northstar_state.text_inputs.suggest_open = false;
                    s.northstar_state.text_inputs.suggest_highlight = None;
                })
                .build_with_overlay(&theme, &mut overlays),
        );

    let anatomy = row().w_full().children(vec![
        col()
            .grow(1.0)
            .shrink()
            .min_w(0.0)
            .gap(10.0)
            .child(section_header(state, &theme, "Input anatomy"))
            .child(body_copy(
                state,
                &theme,
                "The input surfaces use the native control fill, stroke, elevation border, corner radius, caret, selection, placeholder, header, and disabled treatments supplied by WinUI.",
            )),
        col()
            .grow(1.0)
            .shrink()
            .min_w(0.0)
            .ml(20.0)
            .gap(10.0)
            .items_center()
            .child(
                tx::TextBox::<State>::new("ns-focus-target", &ns.focus_target)
                .fonts(state.font_preference)
                    .header("Focus visual target")
                    .placeholder("Click or tab into this field")
                    .width(330.0)
                    .on_edit(|s: &mut State| {
                        &mut s.northstar_state.text_inputs.focus_target
                    })
                    .build(&theme),
            )
            .child(
                tx::TextBox::<State>::new("ns-description-input", &ns.description)
                .fonts(state.font_preference)
                    .header("With description")
                    .placeholder("Additional input")
                    .width(330.0)
                    .on_edit(|s: &mut State| {
                        &mut s.northstar_state.text_inputs.description
                    })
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

    let content = sheet(
        state,
        "Text and textual input",
        "Official WinUI type ramp and native text input controls",
        row().w_full().grow(1.0).shrink().min_h(0.0).children(vec![
            sheet_card(&theme, "ns-type-card", 0.0, ramp)
                .w(600.0)
                .h_full()
                .mr(10.0),
            col()
                .grow(1.0)
                .shrink()
                .min_w(0.0)
                .min_h(0.0)
                .ml(10.0)
                .h_full()
                .gap(16.0)
                .child(
                    sheet_card(
                        &theme,
                        "ns-inputs-card",
                        0.0,
                        row().w_full().children(vec![boxes, specialized]),
                    )
                    .grow(1.25)
                    .shrink()
                    .min_h(0.0)
                    .w_full(),
                )
                .child(
                    sheet_card(&theme, "ns-anatomy-card", 0.0, anatomy)
                        .grow(1.0)
                        .shrink()
                        .min_h(0.0)
                        .w_full(),
                ),
        ]),
    );
    winui_root(&theme, content, overlays)
}

fn navigation_status(state: &State) -> El {
    let theme = state.theme();
    let ns = &state.northstar_state.navigation_status;
    let search = tx::AutoSuggestBox::<State>::new("ns-nav-search", &ns.search_edit)
        .fonts(state.font_preference)
        .label("Search")
        .placeholder("Search")
        .on_edit(|s: &mut State| &mut s.northstar_state.navigation_status.search_edit)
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
        .on_select(|s: &mut State, id| {
            s.northstar_state.navigation_status.embedded_selected = id;
        })
        .on_toggle_pane(|s: &mut State| {
            let ns = &mut s.northstar_state.navigation_status;
            ns.embedded_pane_open = !ns.embedded_pane_open;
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
                    .font(state.typeface().caption)
                    .color(theme.colors.text_secondary),
            ),
        )
        .on_select(|s: &mut State, id| {
            s.northstar_state.navigation_status.tab_selected = id;
        })
        .on_close(|s: &mut State, id| {
            let ns = &mut s.northstar_state.navigation_status;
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
                    s.northstar_state
                        .navigation_status
                        .breadcrumb_items
                        .truncate(index + 1);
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
                    s.northstar_state.navigation_status.selector_selected = id;
                })
                .build(),
        )
        .child(
            nav::PipsPager::<State>::new(theme)
                .key("ns-pips")
                .number_of_pages(5)
                .selected_page(ns.pips_page)
                .on_page_changed(|s: &mut State, page| {
                    s.northstar_state.navigation_status.pips_page = page;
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
                .font(state.typeface().body_strong)
                .color(theme.colors.text_primary),
        )
        .child(
            row()
                .center_y()
                .pt(9.0)
                .child(caption(state, &theme, "Determinate").w(100.0))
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
                .child(caption(state, &theme, "Indeterminate").w(100.0))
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
                .child(caption(state, &theme, "ProgressRing")),
            col()
                .gap(8.0)
                .items_center()
                .child(
                    st::ProgressRing::indeterminate("ns-ring64")
                        .size(56.0)
                        .animated(false)
                        .phase(0.333)
                        .label("64 percent")
                        .build(&theme),
                )
                .child(caption(state, &theme, "64 percent")),
        ]));

    let identity = col()
        .gap(16.0)
        .child(
            text("Badges and identity")
                .font(state.typeface().body_strong)
                .color(theme.colors.text_primary),
        )
        .child(row().gap(28.0).pt(9.0).children(vec![
            col()
                .gap(8.0)
                .items_center()
                .child(st::InfoBadge::new("ns-badge-dot").build(&theme))
                .child(caption(state, &theme, "Dot")),
            col()
                .gap(8.0)
                .items_center()
                .child(st::InfoBadge::value("ns-badge-value", 10).build(&theme))
                .child(caption(state, &theme, "Value")),
            col()
                .gap(8.0)
                .items_center()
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
        state,
        "Navigation and status",
        "Expanded navigation, tabs, breadcrumbs, selectors, status, progress, and identity",
        row().w_full().h(732.0).gap(20.0).mt(-4.0).children(vec![
            fixed_card("ns-nav-card", 490.0, 732.0, 1.0, nav_content),
            col().w(1035.0).h_full().gap(16.0).children(vec![
                row().w_full().gap(16.0).children(vec![
                    fixed_card("ns-tabs-card", 567.0, 142.0, 11.0, tabs),
                    fixed_card(
                        "ns-wayfinding-card",
                        452.0,
                        142.0,
                        11.0,
                        wayfinding_centered,
                    ),
                ]),
                fixed_card("ns-infobars-card", 1035.0, 222.0, 13.0, info_columns),
                row().w_full().gap(16.0).children(vec![
                    fixed_card("ns-progress-card", 567.0, 336.0, 17.0, progress),
                    fixed_card("ns-identity-card", 452.0, 336.0, 17.0, identity),
                ]),
            ]),
        ]),
    )
}

fn collections_layout(state: &State) -> El {
    let theme = state.theme();
    let ns = &state.northstar_state.collections_layout;
    let mut overlays = OverlayLayer::new();

    let mut list = co::ListView::<State>::new("ns-list")
        .selection_mode(co::SelectionMode::Single)
        .selected(ns.list_selected.clone())
        .on_select(|s: &mut State, id| {
            s.northstar_state.collections_layout.list_selected = id;
        });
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
        .nodes(ns.tree_nodes.clone())
        .on_select(|s: &mut State, id| {
            s.northstar_state.collections_layout.select_tree_node(&id);
        })
        .on_toggle_expand(|s: &mut State, id| {
            s.northstar_state.collections_layout.toggle_tree_node(&id);
        })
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
            |s: &mut State| {
                s.northstar_state.collections_layout.command_overflow_open = false;
            },
        )])
        .overflow_open(ns.command_overflow_open)
        .on_overflow_toggle(|s: &mut State| {
            let ns = &mut s.northstar_state.collections_layout;
            ns.command_overflow_open = !ns.command_overflow_open;
        })
        .on_overflow_dismiss(|s: &mut State| {
            s.northstar_state.collections_layout.command_overflow_open = false;
        })
        .build(&mut overlays);

    let list_heading = text("ListView")
        .font(state.typeface().body_strong)
        .color(theme.colors.text_primary);
    let tree_heading = text("TreeView")
        .font(state.typeface().body_strong)
        .color(theme.colors.text_primary);
    let collections =
        col()
            .child(command_strip)
            .child(el().h(16.0))
            .child(row().w_full().children(vec![
                col()
                    .w(258.0)
                    .gap(8.0)
                    .child(list_heading)
                    .child(list.build(&theme)),
                el().w(24.0),
                flex(
                    col().gap(8.0).child(tree_heading).child(tree),
                    1.0,
                ),
            ]));

    let calendar =
        dt::CalendarView::<State>::new("ns-calendar", ns.calendar_year, ns.calendar_month)
            .selected_date(ns.calendar_selected)
            .on_select_date(|s: &mut State, date| {
                s.northstar_state.collections_layout.calendar_selected = Some(date);
            })
            .on_navigate_month(|s: &mut State, year, month| {
                s.northstar_state.collections_layout.calendar_year = year;
                s.northstar_state.collections_layout.calendar_month = month;
            })
            .build(&theme);
    // Native ColorPicker spectra clamp to 256..=336 px; the default 256 px is what the
    // North Star sheet recreates (250 px is impossible and clamps up to the same value).
    let color = bi::ColorPicker::<State>::new("ns-color", ns.color)
        .alpha_slider(false)
        .on_change(|s: &mut State, color| {
            s.northstar_state.collections_layout.color = color;
        })
        .build(&theme);

    let expander = col()
        .gap(12.0)
        .child(section_header(state, &theme, "Expander"))
        .child(row().w_full().gap(16.0).center_y().mt(-1.0).children(vec![
            flex(
                ly::Expander::<State>::new("ns-exp-collapsed", "Collapsed expander")
                    .expanded(ns.collapsed_expander_open)
                    .content(caption(state, &theme, "Collapsed content"))
                    .on_toggle(|s: &mut State, expanded| {
                        s.northstar_state
                            .collections_layout
                            .collapsed_expander_open = expanded;
                    })
                    .build(&theme),
                1.0,
            ),
            flex(
                ly::Expander::<State>::new("ns-exp-expanded", "Expanded expander")
                    .expanded(ns.expanded_expander_open)
                    .on_toggle(|s: &mut State, expanded| {
                        s.northstar_state
                            .collections_layout
                            .expanded_expander_open = expanded;
                    })
                    .content(
                        text(
                            "Expanded content uses the native header chevron, spacing, card fill, and disclosure motion.",
                        )
                        .font(state.typeface().body.lh(19.0))
                        .color(theme.colors.text_secondary)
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
                    .date(ns.date)
                    .pending_date(ns.pending_date)
                    .open(ns.date_open)
                    .width(280.0)
                    .on_toggle(|s: &mut State| {
                        let ns = &mut s.northstar_state.collections_layout;
                        ns.date_open = !ns.date_open;
                        if ns.date_open {
                            ns.pending_date = ns.date;
                            ns.time_open = false;
                        } else {
                            ns.pending_date = None;
                        }
                    })
                    .on_close(|s: &mut State| {
                        let ns = &mut s.northstar_state.collections_layout;
                        ns.date_open = false;
                        ns.pending_date = None;
                    })
                    .on_pending_change(|s: &mut State, date| {
                        s.northstar_state.collections_layout.pending_date = Some(date);
                    })
                    .on_accept(|s: &mut State, date| {
                        s.northstar_state.collections_layout.date = Some(date);
                    })
                    .build(&theme, &mut overlays),
            ),
        col()
            .gap(6.0)
            .child(caption(state, &theme, "TimePicker"))
            .child(
                dt::TimePicker::<State>::new("ns-time-picker")
                    .time(ns.time)
                    .pending_time(ns.pending_time)
                    .open(ns.time_open)
                    .width(210.0)
                    .on_toggle(|s: &mut State| {
                        let ns = &mut s.northstar_state.collections_layout;
                        ns.time_open = !ns.time_open;
                        if ns.time_open {
                            ns.pending_time = ns.time;
                            ns.date_open = false;
                        } else {
                            ns.pending_time = None;
                        }
                    })
                    .on_close(|s: &mut State| {
                        let ns = &mut s.northstar_state.collections_layout;
                        ns.time_open = false;
                        ns.pending_time = None;
                    })
                    .on_pending_change(|s: &mut State, time| {
                        s.northstar_state.collections_layout.pending_time = Some(time);
                    })
                    .on_accept(|s: &mut State, time| {
                        s.northstar_state.collections_layout.time = Some(time);
                    })
                    .build(&theme, &mut overlays),
            ),
        // North Star sheet: caption beside the pickers in CaptionTextBlockStyle with
        // the secondary text brush at the native 10,26,0,0 margin.
        caption(state, &theme, "Native date and time field geometry")
            .ml(10.0)
            .mt(26.0),
    ]);

    // Native ContentDialog simple-string bodies correctly render in the primary text brush,
    // but the North Star preview composition styles its body copy with the secondary brush —
    // so the recreation passes custom secondary-styled content instead of `.body(...)`.
    let dialog_preview = if ns.dialog_visible {
        dg::ContentDialog::<State>::new(theme)
            .key("ns-dialog")
            .title("Save your work?")
            .content(
                text("ContentDialog preview with native surface, text, and button composition.")
                    .font(state.typeface().body)
                    .color(theme.colors.text_secondary)
                    .wrap(),
            )
            .secondary_button("Cancel", |s: &mut State| {
                s.northstar_state.collections_layout.dialog_visible = false;
            })
            .close_button("Save", |s: &mut State| {
                s.northstar_state.collections_layout.dialog_visible = false;
            })
            .default_button(dg::DefaultButton::Close)
            .button_layout(dg::DialogButtonLayout::End)
            .build_card()
            .w_full()
    } else {
        el().key("ns-dialog-dismissed").w_full()
    };
    let menu_preview = col()
        .gap(6.0)
        .child(caption(state, &theme, "MenuFlyout preview"))
        .child(
            dg::MenuFlyout::<State>::new(theme)
                .key("ns-menu")
                .entry(dg::MenuFlyoutEntry::<State>::toggle(
                    "rating",
                    "By rating",
                    ns.menu_rating_checked,
                    |s: &mut State| {
                        let ns = &mut s.northstar_state.collections_layout;
                        ns.menu_rating_checked = !ns.menu_rating_checked;
                    },
                ))
                .entry(dg::MenuFlyoutEntry::<State>::toggle(
                    "match",
                    "By match",
                    ns.menu_match_checked,
                    |s: &mut State| {
                        let ns = &mut s.northstar_state.collections_layout;
                        ns.menu_match_checked = !ns.menu_match_checked;
                    },
                ))
                .entry(dg::MenuFlyoutEntry::<State>::toggle(
                    "distance",
                    "By distance",
                    ns.menu_distance_checked,
                    |s: &mut State| {
                        let ns = &mut s.northstar_state.collections_layout;
                        ns.menu_distance_checked = !ns.menu_distance_checked;
                    },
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
    let tip_preview = if ns.tip_visible {
        dg::TeachingTip::<State>::new(theme)
            .key("ns-tip")
            .title("TeachingTip preview")
            .subtitle("Non-blocking targeted guidance with hero spacing, close affordance, and action buttons.")
            .action_button("Got it", |s: &mut State| {
                s.northstar_state.collections_layout.tip_visible = false;
            })
            .close_button("Not now", |s: &mut State| {
                s.northstar_state.collections_layout.tip_visible = false;
            })
            .build_card()
            .w_full()
    } else {
        el().key("ns-tip-dismissed").w_full()
    };
    let popup_previews = row().w_full().gap(15.0).children(vec![
        flex(dialog_preview, 1.2),
        flex(menu_preview, 1.0),
        flex(tip_preview, 1.1),
    ]);

    let card_stroke = if theme.mode == ThemeMode::Dark {
        winui_rune::rune::color::hex("#1D1D1D").unwrap_or(theme.colors.card_stroke_solid)
    } else {
        theme.colors.card_stroke_solid
    };
    let card = |key: &'static str, height: f32, padding: f32, content: El| {
        col()
            .key(key)
            .h(height)
            .padding(padding)
            .radius(8.0)
            .fill(theme.colors.card_bg_default)
            .border(1.0, card_stroke)
            .child(content.w_full().min_w(0.0))
    };
    let calendar_heading = text("CalendarView")
        .font(state.typeface().body_strong)
        .color(theme.colors.text_primary);
    let color_heading = text("ColorPicker")
        .font(state.typeface().body_strong)
        .color(theme.colors.text_primary);
    let calendar_color = row().w_full().children(vec![
        col()
            .w(316.0)
            .gap(6.0)
            .child(calendar_heading)
            .child(calendar),
        el().w(28.0),
        flex(col().gap(6.0).child(color_heading).child(color), 1.0),
    ]);
    let top_row = row().w_full().gap(16.0).children(vec![
        card("ns-collections-card", 428.0, 13.0, collections).w(732.0),
        flex(
            card("ns-calendar-color-card", 428.0, 13.0, calendar_color),
            1.0,
        ),
    ]);
    let bottom_row = row().w_full().gap(16.0).children(vec![
        card("ns-expander-card", 288.0, 17.0, expander).w(732.0),
        flex(
            card(
                "ns-pickers-popups-card",
                288.0,
                13.0,
                col().gap(12.0).child(pickers).child(popup_previews),
            ),
            1.0,
        ),
    ]);
    let page_heading = col()
        .child(
            text("Collections, layout, pickers, and dialogs")
                .font(state.typeface().title_large)
                .color(theme.colors.text_primary),
        )
        .child(
            text("Native collection controls, calendar and color surfaces, command layout, and popup anatomy")
                .font(state.typeface().body)
                .color(theme.colors.text_secondary)
                .mt(2.0),
        );
    let content = col()
        .key("northstar-sheet")
        .w_full()
        .h_full()
        .padding(20.0)
        .fill(theme.colors.solid_bg_base)
        .child(page_heading)
        .child(el().h(14.0))
        .child(top_row)
        .child(el().h(16.0))
        .child(bottom_row);
    winui_root(&theme, content, overlays)
}
