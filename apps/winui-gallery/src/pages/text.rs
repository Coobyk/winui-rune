use winui_rune::controls::text as tx;
use winui_rune::prelude::*;
use winui_rune::rune::{El, col, row};

use crate::state::{Page, State};

use super::{caption, section_card, strong};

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

pub fn page(state: &State, theme: &WinUiTheme, overlays: &mut OverlayLayer) -> El {
    let t = &state.text_input;
    let sample = "The quick brown fox jumps over the lazy dog";
    let variants = [
        (tx::TextStyleVariant::Caption, "Caption 12/16"),
        (tx::TextStyleVariant::Body, "Body 14/20"),
        (tx::TextStyleVariant::BodyStrong, "BodyStrong"),
        (tx::TextStyleVariant::BodyLarge, "BodyLarge"),
        (tx::TextStyleVariant::BodyLargeStrong, "BodyLargeStrong"),
        (tx::TextStyleVariant::Subtitle, "Subtitle 20/28"),
        (tx::TextStyleVariant::Title, "Title 28/36"),
        (tx::TextStyleVariant::TitleLarge, "TitleLarge"),
        (tx::TextStyleVariant::Display, "Display 68/92"),
        (tx::TextStyleVariant::Mono, "Mono"),
        (tx::TextStyleVariant::MonoCaption, "MonoCaption"),
    ];
    let mut ramp = col().gap(8.0);
    for (variant, label) in variants {
        ramp.push_child(
            row()
                .gap(18.0)
                .center_y()
                .child(caption(theme, label).w(132.0))
                .child(
                    tx::TextBlock::new(if matches!(variant, tx::TextStyleVariant::Display) {
                        "Display"
                    } else {
                        sample
                    })
                    .variant(variant)
                    .fonts(state.font_preference)
                    .build(theme),
                ),
        );
    }

    let boxes = col()
        .gap(14.0)
        .child(
            tx::TextBox::<State>::new("text-placeholder", &t.single_line)
                .fonts(state.font_preference)
                .header("Placeholder")
                .placeholder("Enter text here")
                .clear_button(true)
                .width(330.0)
                .on_edit(|s: &mut State| &mut s.text_input.single_line)
                .build(theme),
        )
        .child(
            tx::TextBox::<State>::new("text-filled", &t.filled)
                .fonts(state.font_preference)
                .header("Filled")
                .clear_button(true)
                .width(330.0)
                .on_edit(|s: &mut State| &mut s.text_input.filled)
                .build(theme),
        )
        .child(
            tx::TextBox::<State>::new("text-disabled", &t.filled)
                .fonts(state.font_preference)
                .header("Disabled")
                .disabled(true)
                .width(330.0)
                .build(theme),
        )
        .child(
            tx::TextBox::<State>::new("text-multiline", &t.multiline)
                .fonts(state.font_preference)
                .header("Multiline")
                .multiline(true)
                .width(330.0)
                .on_edit(|s: &mut State| &mut s.text_input.multiline)
                .build(theme),
        );

    let suggestions = control_suggestions(&t.suggest.text);
    let specialized = col()
        .gap(14.0)
        .child(
            tx::PasswordBox::<State>::new("text-password", &t.password)
                .fonts(state.font_preference)
                .header("PasswordBox with peek reveal")
                .revealed(t.password_revealed)
                .width(330.0)
                .on_edit(|s: &mut State| &mut s.text_input.password)
                .on_reveal_change(|s: &mut State, revealed, _| {
                    s.text_input.password_revealed = revealed
                })
                .build(theme),
        )
        .child(
            tx::NumberBox::<State>::new("text-number", &t.number)
                .fonts(state.font_preference)
                .header("NumberBox inline spinner")
                .width(330.0)
                .state_access(|s: &mut State| &mut s.text_input.number)
                .build(theme),
        )
        .child(
            tx::NumberBox::<State>::new("text-number-compact", &t.compact_number)
                .fonts(state.font_preference)
                .header("NumberBox compact spinner")
                .spin_button_placement(tx::SpinButtonPlacementMode::Compact)
                .spin_popup_open(t.compact_popup_open)
                .width(330.0)
                .state_access(|s: &mut State| &mut s.text_input.compact_number)
                .on_toggle_spin_popup(|s: &mut State, _| {
                    s.text_input.compact_popup_open = !s.text_input.compact_popup_open;
                })
                .build_with_overlay(theme, overlays),
        )
        .child(
            tx::AutoSuggestBox::<State>::new("text-autosuggest", &t.suggest)
                .fonts(state.font_preference)
                .header("AutoSuggestBox")
                .placeholder("Type a control name")
                .suggestions(suggestions)
                .open(t.suggest_open)
                .highlighted_index(t.suggest_highlight)
                .width(330.0)
                .on_edit(|s: &mut State| &mut s.text_input.suggest)
                .on_input_change(|s: &mut State, _| {
                    s.text_input.suggest_open = true;
                    s.text_input.suggest_highlight =
                        (!control_suggestions(&s.text_input.suggest.text).is_empty()).then_some(0);
                })
                .on_focus_within_change(|s: &mut State, within, _| {
                    s.text_input.suggest_open = within;
                    if within {
                        if s.text_input.suggest_highlight.is_none() {
                            s.text_input.suggest_highlight =
                                (!control_suggestions(&s.text_input.suggest.text).is_empty())
                                    .then_some(0);
                        }
                    } else {
                        s.text_input.suggest_highlight = None;
                    }
                })
                .on_suggestion_chosen(|s: &mut State, _, _| {
                    s.text_input.suggest_open = false;
                    s.text_input.suggest_highlight = None;
                })
                .on_highlight_change(|s: &mut State, index, _| {
                    s.text_input.suggest_highlight = index
                })
                .on_popup_dismiss(|s: &mut State, _| {
                    s.text_input.suggest_open = false;
                    s.text_input.suggest_highlight = None;
                })
                .build_with_overlay(theme, overlays),
        );

    let rich = col()
        .gap(14.0)
        .child(strong(theme, "RichTextBlock"))
        .child(
            tx::RichTextBlock::new()
                .fonts(state.font_preference)
                .plain("WinUI text can be ")
                .run(tx::RichRun::strong("strong"))
                .run(tx::RichRun::plain(", "))
                .run(tx::RichRun::italic("italic"))
                .run(tx::RichRun::plain(", "))
                .run(tx::RichRun::accent("accented"))
                .run(tx::RichRun::plain(", "))
                .run(tx::RichRun::code("monospaced"))
                .run(tx::RichRun::plain(", and "))
                .run(tx::RichRun::underline("underlined"))
                .wrap()
                .build(theme),
        )
        .child(
            tx::RichEditBox::<State>::new("text-rich-edit", &t.rich_edit)
                .fonts(state.font_preference)
                .header("RichEditBox")
                .formatting_bar(true)
                .width(560.0)
                .min_height(120.0)
                .on_edit(|s: &mut State| &mut s.text_input.rich_edit)
                .build(theme),
        );

    super::page_shell(
        state,
        Page::Text,
        vec![
            section_card(theme, "text-ramp-card", "Complete 11-step type ramp", ramp),
            section_card(theme, "text-boxes-card", "TextBox", boxes),
            section_card(
                theme,
                "text-specialized-card",
                "Specialized input",
                specialized,
            ),
            section_card(theme, "text-rich-card", "Rich text", rich),
        ],
    )
}
