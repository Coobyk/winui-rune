pub mod basic_input;
pub mod collections;
pub mod datetime;
pub mod design_icons;
pub mod dialogs;
pub mod home;
pub mod layout;
pub mod media;
pub mod menus;
pub mod navigation;
pub mod settings;
pub mod status;
pub mod text;

use winui_rune::prelude::*;
use winui_rune::rune::{Align, Color, El, col, el, row, text as rune_text};

use crate::state::{Page, State};

pub fn render_page(
    page: Page,
    state: &State,
    theme: &WinUiTheme,
    overlays: &mut OverlayLayer,
) -> El {
    match page {
        Page::Home => home::page(state, theme),
        Page::BasicInput => basic_input::page(state, theme, overlays),
        Page::Text => text::page(state, theme, overlays),
        Page::Navigation => navigation::page(state, theme),
        Page::Dialogs => dialogs::page(state, theme, overlays),
        Page::Status => status::page(state, theme),
        Page::Collections => collections::page(state, theme),
        Page::DateTime => datetime::page(state, theme, overlays),
        Page::Menus => menus::page(state, theme, overlays),
        Page::Layout => layout::page(state, theme),
        Page::Media => media::page(state, theme),
        Page::DesignIcons => design_icons::page(state, theme),
        Page::Settings => settings::page(state, theme),
    }
}

pub fn caption(theme: &WinUiTheme, content: impl Into<String>) -> El {
    rune_text(content)
        .font(theme.typeface().caption)
        .color(theme.colors.text_secondary)
}

pub fn strong(theme: &WinUiTheme, content: impl Into<String>) -> El {
    rune_text(content)
        .font(theme.typeface().body_strong)
        .color(theme.colors.text_primary)
}

pub fn section_card(
    theme: &WinUiTheme,
    key: impl Into<String>,
    title: impl Into<String>,
    content: El,
) -> El {
    col()
        .key(key)
        .w_full()
        .padding(16.0)
        .gap(14.0)
        .radius(8.0)
        .fill(theme.colors.card_bg_default)
        .border(1.0, theme.colors.card_stroke_default)
        .child(strong(theme, title))
        .child(content)
}

pub fn wrap_row(children: Vec<El>) -> El {
    row().gap(12.0).center_y().children(children)
}

pub fn pill(theme: &WinUiTheme, label: impl Into<String>, color: Color) -> El {
    el().h(24.0)
        .px(10.0)
        .center()
        .radius(12.0)
        .fill(color)
        .child(
            rune_text(label)
                .font(theme.typeface().caption)
                .color(theme.colors.text_primary),
        )
}

pub fn page_shell(state: &State, page: Page, sections: Vec<El>) -> El {
    let theme = state.theme();
    let typeface = state.typeface();
    let mut content = col()
        .key(format!("{}-scroll-content", page.id()))
        .w_full()
        .padding(32.0)
        .gap(20.0)
        .child(
            col()
                .gap(4.0)
                .child(
                    rune_text(page.title())
                        .key(format!("{}-title", page.id()))
                        .font(typeface.title_large)
                        .color(theme.colors.text_primary),
                )
                .child(
                    rune_text(page.subtitle())
                        .font(typeface.body)
                        .color(theme.colors.text_secondary)
                        .wrap(),
                ),
        );
    content.extend_children(sections);
    winui_rune::controls::layout::ScrollViewer::vertical()
        .key(format!("{}-scroll", page.id()))
        .styled_scrollbars(true)
        .content(content)
        .build(&theme)
}

pub fn centered_square(
    theme: &WinUiTheme,
    color: Color,
    width: f32,
    height: f32,
    label: &'static str,
) -> El {
    el().w(width)
        .h(height)
        .center()
        .radius(6.0)
        .fill(color)
        .child(
            rune_text(label)
                .font(theme.typeface().caption)
                .color(Color::WHITE)
                .align(Align::Center),
        )
}
