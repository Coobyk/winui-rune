use winui_rune::controls::{layout as ly, text as tx};
use winui_rune::prelude::*;
use winui_rune::rune::{Color, El, col, el, row, text};

use crate::state::{Page, State};

use super::{caption, section_card, strong};

fn swatch(theme: &WinUiTheme, name: &'static str, color: Color) -> El {
    col()
        .key(format!("swatch-{name}"))
        .w(190.0)
        .gap(5.0)
        .child(
            el().h(46.0)
                .w_full()
                .radius(6.0)
                .fill(color)
                .border(1.0, theme.colors.card_stroke_default),
        )
        .child(caption(theme, name))
        .child(
            text(color.hex())
                .font(theme.typeface().mono_caption)
                .color(theme.colors.text_secondary),
        )
}

pub fn page(state: &State, theme: &WinUiTheme) -> El {
    let filter = state.design_icons.search.text.to_ascii_lowercase();
    let selected = state.design_icons.selected_icon;
    let icons = FluentIcon::ALL
        .iter()
        .copied()
        .filter(|icon| filter.is_empty() || icon.name().to_ascii_lowercase().contains(&filter))
        .collect::<Vec<_>>();
    let mut grid = ly::UniformGrid::new(6).key("fluent-icons-grid").gap(8.0);
    for icon in icons.iter().copied() {
        let active = selected == Some(icon);
        grid = grid.child(
            col()
                .key(format!("icon-{}", icon.name()))
                .role("button")
                .label(icon.name())
                .focusable(true)
                .hit()
                .h(78.0)
                .center()
                .gap(5.0)
                .padding(6.0)
                .radius(7.0)
                .fill(if active {
                    theme.colors.accent_fill_default.alpha(0.20)
                } else {
                    theme.colors.subtle_fill_transparent
                })
                .border(
                    1.0,
                    if active {
                        theme.colors.accent_fill_default
                    } else {
                        theme.colors.card_stroke_default
                    },
                )
                .hover_fill(theme.colors.subtle_fill_secondary)
                .cursor(winui_rune::rune::Cursor::Pointer)
                .on_press(move |s: &mut State| s.design_icons.selected_icon = Some(icon))
                .child(icon.el(
                    22.0,
                    if active {
                        theme.colors.accent_fill_default
                    } else {
                        theme.colors.text_primary
                    },
                ))
                .child(
                    text(icon.name())
                        .font(theme.typeface().mono_caption)
                        .color(theme.colors.text_secondary)
                        .wrap(),
                ),
        );
    }

    let catalog = col()
        .gap(12.0)
        .child(
            tx::TextBox::<State>::new("icons-filter", &state.design_icons.search)
                .fonts(state.font_preference)
                .label("Search Fluent icons")
                .placeholder("Search all Fluent icons")
                .clear_button(true)
                .width(360.0)
                .on_edit(|s: &mut State| &mut s.design_icons.search)
                .build(theme),
        )
        .child(caption(
            theme,
            format!(
                "{} icons shown • {}",
                icons.len(),
                selected
                    .map(|icon| format!("{} selected", icon.name()))
                    .unwrap_or_else(|| "click an icon to inspect it".into())
            ),
        ))
        .child(grid.build());

    let c = &theme.colors;
    let colors = col()
        .gap(14.0)
        .child(strong(theme, "Accent fills"))
        .child(row().gap(10.0).children(vec![
            swatch(theme, "AccentFillDefault", c.accent_fill_default),
            swatch(theme, "AccentFillSecondary", c.accent_fill_secondary),
            swatch(theme, "AccentFillTertiary", c.accent_fill_tertiary),
            swatch(theme, "AccentAAFillDefault", c.accent_aa_fill_default),
        ]))
        .child(strong(theme, "System colors"))
        .child(row().gap(10.0).children(vec![
            swatch(theme, "SystemSuccess", c.system_success),
            swatch(theme, "SystemCaution", c.system_caution),
            swatch(theme, "SystemCritical", c.system_critical),
            swatch(theme, "SystemAttention", c.system_attention),
        ]))
        .child(strong(theme, "Text colors"))
        .child(row().gap(10.0).children(vec![
            swatch(theme, "TextPrimary", c.text_primary),
            swatch(theme, "TextSecondary", c.text_secondary),
            swatch(theme, "TextTertiary", c.text_tertiary),
            swatch(theme, "TextOnAccent", c.text_on_accent_primary),
        ]));

    let elevations = [
        ElevationLevel::Layer,
        ElevationLevel::Control,
        ElevationLevel::Card,
        ElevationLevel::Tooltip,
        ElevationLevel::Flyout,
        ElevationLevel::Dialog,
    ];
    let mut ladder = row().gap(18.0);
    for level in elevations {
        ladder.push_child(
            col().gap(8.0).child(
                ly::Card::new()
                    .key(format!("elevation-{level:?}"))
                    .padding(18.0)
                    .corner_radius(8.0)
                    .elevation(Some(level))
                    .child(caption(theme, format!("{level:?}").as_str()))
                    .build(theme),
            ),
        );
    }

    super::page_shell(
        state,
        Page::DesignIcons,
        vec![
            section_card(
                theme,
                "design-icons-catalog-card",
                "Fluent icons catalog",
                catalog,
            ),
            section_card(theme, "design-colors-card", "WinUI 3 color tokens", colors),
            section_card(theme, "design-elevation-card", "Elevation ladder", ladder),
        ],
    )
}
