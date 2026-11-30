use winui_rune::controls::{basic_input, layout as ly};
use winui_rune::prelude::*;
use winui_rune::rune::{El, col, el, row};

use crate::state::{Page, State};

use super::{caption, centered_square, section_card, strong, wrap_row};

fn icon(i: FluentIcon) -> IconSource {
    IconSource::Fluent(i)
}

pub fn page(state: &State, theme: &WinUiTheme) -> El {
    let l = &state.layout;
    let expanders = col()
        .gap(12.0)
        .child(
            ly::Expander::<State>::new("expander-down", "Expander expanding down")
                .content(caption(
                    theme,
                    "This content expands below the header with smooth Fluent motion.",
                ))
                .expanded(l.expander_open)
                .direction(ly::ExpandDirection::Down)
                .on_toggle(|s: &mut State, expanded| s.layout.expander_open = expanded)
                .build(theme),
        )
        .child(
            ly::Expander::<State>::new("expander-up", "Expander expanding up")
                .content(caption(theme, "This content expands above the header."))
                .expanded(l.up_expander_open)
                .direction(ly::ExpandDirection::Up)
                .on_toggle(|s: &mut State, expanded| s.layout.up_expander_open = expanded)
                .build(theme),
        );

    let settings = col()
        .gap(12.0)
        .child(
            ly::SettingsCard::<State>::new("layout-settings-card", "SettingsCard")
                .description(
                    "A clickable settings row with icon, description, and action affordance.",
                )
                .leading_icon(icon(FluentIcon::Settings))
                .clickable(true)
                .action_icon(ly::SettingsCardActionIcon::ChevronRight)
                .on_press(|_| {})
                .build(theme),
        )
        .child(
            ly::SettingsExpander::<State>::new("layout-settings-expander", "SettingsExpander")
                .description("Expandable settings group with nested cards.")
                .leading_icon(icon(FluentIcon::Design))
                .expanded(l.settings_expander_open)
                .item(
                    ly::SettingsCard::<State>::new("nested-card", "Nested setting")
                        .description("Nested SettingsCard content")
                        .compact()
                        .build(theme),
                )
                .on_toggle(|s: &mut State, expanded| s.layout.settings_expander_open = expanded)
                .build(theme),
        );

    let mode_row = wrap_row(vec![
        basic_input::Button::<State>::new("split-inline", "Inline")
            .variant(if l.split_mode == ly::SplitViewDisplayMode::Inline {
                basic_input::ButtonVariant::Accent
            } else {
                basic_input::ButtonVariant::Standard
            })
            .on_press(|s: &mut State| s.layout.split_mode = ly::SplitViewDisplayMode::Inline)
            .build(theme),
        basic_input::Button::<State>::new("split-compact", "CompactOverlay")
            .variant(
                if l.split_mode == ly::SplitViewDisplayMode::CompactOverlay {
                    basic_input::ButtonVariant::Accent
                } else {
                    basic_input::ButtonVariant::Standard
                },
            )
            .on_press(|s: &mut State| {
                s.layout.split_mode = ly::SplitViewDisplayMode::CompactOverlay
            })
            .build(theme),
        basic_input::Button::<State>::new("split-overlay", "Overlay")
            .variant(if l.split_mode == ly::SplitViewDisplayMode::Overlay {
                basic_input::ButtonVariant::Accent
            } else {
                basic_input::ButtonVariant::Standard
            })
            .on_press(|s: &mut State| s.layout.split_mode = ly::SplitViewDisplayMode::Overlay)
            .build(theme),
        basic_input::Button::<State>::new("split-toggle", "Toggle pane")
            .on_press(|s: &mut State| s.layout.split_open = !s.layout.split_open)
            .build(theme),
    ]);
    let split = ly::SplitView::<State>::new("layout-split")
        .display_mode(l.split_mode)
        .is_pane_open(l.split_open)
        .open_pane_length(190.0)
        .compact_pane_length(48.0)
        .pane(
            col()
                .padding(12.0)
                .gap(8.0)
                .fill(theme.colors.layer_fill_default)
                .child(strong(theme, "Pane"))
                .child(caption(theme, "Navigation")),
        )
        .content(
            col()
                .padding(16.0)
                .fill(theme.colors.card_bg_secondary)
                .child(caption(theme, "SplitView content area")),
        )
        .light_dismiss(true)
        .on_light_dismiss(|s: &mut State| s.layout.split_open = false)
        .build(theme)
        .h(180.0);

    let mut long = col().gap(8.0);
    for i in 0..24 {
        long.push_child(
            caption(theme, format!("Scrollable row {i}").as_str())
                .w_full()
                .padding(8.0)
                .fill(theme.colors.subtle_fill_secondary)
                .radius(4.0),
        );
    }
    let scrolling = row().gap(18.0).children(vec![
        el().grow(1.0).h(160.0).child(
            ly::ScrollViewer::vertical()
                .key("layout-scrollviewer")
                .styled_scrollbars(true)
                .content(long)
                .build(theme),
        ),
        ly::ScrollBar::<State>::new(Orientation::Vertical)
            .key("layout-scrollbar")
            .value(l.scroll_value)
            .viewport_ratio(0.32)
            .length(160.0)
            .expanded(true)
            .on_change(|s: &mut State, value| s.layout.scroll_value = value)
            .build(theme),
    ]);

    let primitives = col()
        .gap(14.0)
        .child(row().gap(12.0).children(vec![
                ly::Card::new()
                    .key("layout-card")
                    .padding(12.0)
                    .corner_radius(8.0)
                    .elevation(Some(ElevationLevel::Card))
                    .child(caption(theme, "Card"))
                    .build(theme),
                ly::Border::new()
                    .key("layout-border")
                    .padding(12.0)
                    .corner_radius(8.0)
                    .background(theme.colors.subtle_fill_secondary)
                    .border_brush(theme.colors.control_stroke_default)
                    .border_thickness(1.0)
                    .child(caption(theme, "Border"))
                    .build(theme),
            ]))
        .child(
            ly::UniformGrid::new(3)
                .key("layout-uniform")
                .gap(8.0)
                .child(centered_square(
                    theme,
                    theme.colors.accent_fill_default,
                    90.0,
                    50.0,
                    "1",
                ))
                .child(centered_square(
                    theme,
                    theme.colors.accent_fill_secondary,
                    90.0,
                    50.0,
                    "2",
                ))
                .child(centered_square(
                    theme,
                    theme.colors.accent_fill_tertiary,
                    90.0,
                    50.0,
                    "3",
                ))
                .build(),
        )
        .child(
            ly::RelativePanel::new()
                .key("layout-relative")
                .child(
                    ly::RelativePanelSlot::TopLeft,
                    centered_square(theme, theme.colors.accent_fill_default, 80.0, 40.0, "A"),
                )
                .child(
                    ly::RelativePanelSlot::BottomRight,
                    centered_square(theme, theme.colors.accent_fill_secondary, 80.0, 40.0, "B"),
                )
                .build(),
        )
        .child(
            ly::Viewbox::new(1.5)
                .key("layout-viewbox")
                .width(180.0)
                .height(90.0)
                .child(centered_square(
                    theme,
                    theme.colors.accent_fill_default,
                    180.0,
                    90.0,
                    "Viewbox",
                ))
                .build(),
        );

    super::page_shell(
        state,
        Page::Layout,
        vec![
            section_card(theme, "layout-expanders-card", "Expander", expanders),
            section_card(
                theme,
                "layout-settings-card",
                "SettingsCard and SettingsExpander",
                settings,
            ),
            section_card(
                theme,
                "layout-split-card",
                "SplitView",
                col().gap(12.0).child(mode_row).child(split),
            ),
            section_card(
                theme,
                "layout-scroll-card",
                "ScrollViewer and ScrollBar",
                scrolling,
            ),
            section_card(
                theme,
                "layout-primitives-card",
                "Card, Border, UniformGrid, RelativePanel, and Viewbox",
                primitives,
            ),
        ],
    )
}
