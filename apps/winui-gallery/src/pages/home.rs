use winui_rune::prelude::*;
use winui_rune::rune::{El, col, el, row, text};

use crate::state::{Page, State, accent_name, backdrop_name, font_name, theme_name};

use super::{pill, section_card, strong};

fn category_card(theme: &WinUiTheme, page: Page) -> El {
    let accent = theme.colors.accent_fill_default;
    col()
        .key(format!("home-card-{}", page.id()))
        .role("button")
        .label(page.title())
        .focusable(true)
        .hit()
        .w_full()
        .h(112.0)
        .padding(14.0)
        .gap(8.0)
        .radius(8.0)
        .fill(theme.colors.card_bg_secondary)
        .border(1.0, theme.colors.card_stroke_default)
        .hover_fill(theme.colors.subtle_fill_secondary)
        .press_fill(theme.colors.subtle_fill_tertiary)
        .cursor(winui_rune::rune::Cursor::Pointer)
        .on_press(move |s: &mut State| {
            s.page = page;
            s.shell.search_edit.clear();
        })
        .child(
            row()
                .gap(10.0)
                .center_y()
                .child(page.icon().el(20.0, accent))
                .child(strong(theme, page.title())),
        )
        .child(
            text(page.subtitle())
                .font(theme.typeface().caption)
                .color(theme.colors.text_secondary)
                .wrap(),
        )
}

pub fn page(state: &State, theme: &WinUiTheme) -> El {
    let typeface = state.typeface();
    let accent = theme.colors.accent_fill_default;
    let hero = col()
        .key("home-hero")
        .w_full()
        .h(220.0)
        .padding(28.0)
        .gap(14.0)
        .radius(12.0)
        .fill(theme.colors.card_bg_default)
        .border(1.0, theme.colors.card_stroke_default)
        .linear_gradient(
            0.35,
            [
                (0.0, accent.alpha(0.22)),
                (0.55, theme.colors.card_bg_default),
                (1.0, theme.colors.card_bg_default),
            ],
        )
        .child(
            row()
                .center_y()
                .gap(12.0)
                .child(FluentIcon::Sparkle.el(28.0, accent))
                .child(
                    text("WinUI 3 Gallery")
                        .font(typeface.title_large)
                        .color(theme.colors.text_primary),
                ),
        )
        .child(
            text("Every control is a live Rune element: vector icons, Fluent motion, dynamic accent colors, high-contrast themes, Mica-inspired materials, and selectable Medeo or Segoe UI variable typography.")
                .font(typeface.body_large)
                .color(theme.colors.text_secondary)
                .max_w(760.0)
                .wrap(),
        )
        .child(
            row()
                .gap(8.0)
                .center_y()
                .child(pill(theme, theme_name(state.effective_theme_mode()), theme.colors.subtle_fill_secondary))
                .child(pill(theme, accent_name(state.accent), accent.alpha(0.22)))
                .child(pill(theme, backdrop_name(state.backdrop), theme.colors.subtle_fill_secondary))
                .child(pill(theme, font_name(state.font_preference), theme.colors.subtle_fill_secondary)),
        );

    let mut grid = layout::UniformGrid::new(3)
        .key("home-category-grid")
        .gap(12.0);
    for page in Page::NAVIGATION.iter().copied().skip(1) {
        grid = grid.child(category_card(theme, page));
    }

    let design = section_card(
        theme,
        "home-design-card",
        "Design language",
        row()
            .gap(12.0)
            .center_y()
            .child(FluentIcon::Design.el(24.0, accent))
            .child(
                text("Inspect every vector icon, semantic color token, elevation level, and type ramp in the Design & Fluent icons page.")
                    .font(typeface.body)
                    .color(theme.colors.text_secondary)
                    .wrap(),
            )
            .child(el().grow(1.0))
            .child(
                basic_input::Button::<State>::new("home-open-design", "Open design tokens")
                    .variant(basic_input::ButtonVariant::Accent)
                    .on_press(|s: &mut State| s.page = Page::DesignIcons)
                    .build(theme),
            ),
    );

    super::page_shell(state, Page::Home, vec![hero, grid.build().w_full(), design])
}
