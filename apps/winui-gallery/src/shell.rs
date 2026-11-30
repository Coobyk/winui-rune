use winui_rune::controls::{basic_input, navigation as nav, text as tx};
use winui_rune::prelude::*;
use winui_rune::rune::{Cx, El, Titlebar, row};

use crate::pages;
use crate::state::{Page, State, theme_name};

fn icon(icon: FluentIcon) -> IconSource {
    IconSource::Fluent(icon)
}

fn page_suggestions(query: &str) -> Vec<String> {
    let query = query.to_ascii_lowercase();
    Page::NAVIGATION
        .iter()
        .copied()
        .chain(std::iter::once(Page::Settings))
        .filter(|page| {
            query.is_empty()
                || page.title().to_ascii_lowercase().contains(&query)
                || page.id().contains(&query)
        })
        .map(|page| page.title().to_string())
        .take(8)
        .collect()
}

fn first_suggestion_highlight(state: &State) -> Option<usize> {
    (!page_suggestions(&state.shell.search_edit.text).is_empty()).then_some(0)
}

fn close_title_search(state: &mut State) {
    state.shell.search_open = false;
    state.shell.search_highlight = None;
}

fn open_title_search_match(state: &mut State) {
    let query = state.shell.search_edit.text.clone();
    if let Some(page) = Page::from_title(&query).or_else(|| Page::from_search(&query)) {
        state.page = page;
        state.shell.search_edit.clear();
        close_title_search(state);
    } else {
        state.shell.search_open = !page_suggestions(&query).is_empty();
        state.shell.search_highlight = first_suggestion_highlight(state);
    }
}

fn title_search(theme: &WinUiTheme, state: &State, overlays: &mut OverlayLayer) -> El {
    tx::AutoSuggestBox::<State>::new("gallery-titlebar-search", &state.shell.search_edit)
        .label("Search controls")
        .placeholder("Search controls")
        .fonts(state.font_preference)
        .suggestions(page_suggestions(&state.shell.search_edit.text))
        .open(state.shell.search_open)
        .highlighted_index(state.shell.search_highlight)
        .width(360.0)
        .on_edit(|s: &mut State| &mut s.shell.search_edit)
        .on_input_change(|s: &mut State, _| {
            s.shell.search_open = true;
            s.shell.search_highlight = first_suggestion_highlight(s);
        })
        .on_focus_within_change(|s: &mut State, within, _| {
            if within {
                s.shell.search_open = true;
                if s.shell.search_highlight.is_none() {
                    s.shell.search_highlight = first_suggestion_highlight(s);
                }
            } else {
                close_title_search(s);
            }
        })
        .on_query_submitted(|s: &mut State, _| open_title_search_match(s))
        .on_suggestion_chosen(|s: &mut State, _index, _| open_title_search_match(s))
        .on_highlight_change(|s: &mut State, index, _| s.shell.search_highlight = index)
        .on_popup_dismiss(|s: &mut State, _| close_title_search(s))
        .build_with_overlay(theme, overlays)
}

pub fn gallery_view(state: &State, cx: &mut Cx<State>) -> El {
    let theme = state.theme();
    let host_native_chrome = state.chrome_style == ChromeStyle::HostNative;
    cx.foreground(theme.colors.text_primary);
    cx.caption_color(theme.colors.text_primary);
    cx.set_titlebar(Titlebar::new(48.0).controls(host_native_chrome));
    let mut overlays = OverlayLayer::new();
    let content = pages::render_page(state.page, state, &theme, &mut overlays);
    let items = Page::NAVIGATION
        .iter()
        .map(|page| nav::NavItem::item(page.id(), page.title(), Some(icon(page.icon()))))
        .collect::<Vec<_>>();
    let footer = vec![nav::NavItem::item(
        Page::Settings.id(),
        Page::Settings.title(),
        Some(icon(FluentIcon::Settings)),
    )];
    let navigation = nav::NavigationView::<State>::new(theme)
        .key("gallery-navigation")
        .pane_display_mode(nav::PaneDisplayMode::Left)
        .pane_open(state.shell.nav_pane_open)
        .pane_title("WinUI 3 Gallery")
        .items(items)
        .footer_items(footer)
        .selected(state.page.id())
        .content(content)
        .on_select(|s: &mut State, id| {
            if let Some(page) = Page::from_id(&id) {
                s.page = page;
            }
        })
        .on_toggle_pane(|s: &mut State| s.shell.nav_pane_open = !s.shell.nav_pane_open)
        .build();

    let quick_theme = basic_input::Button::<State>::new(
        "titlebar-theme-cycle",
        theme_name(state.effective_theme_mode()),
    )
    .variant(basic_input::ButtonVariant::Subtle)
    .leading_icon(icon(if state.theme_mode.is_dark() {
        FluentIcon::Brightness
    } else {
        FluentIcon::QuietHours
    }))
    .on_press(|s: &mut State| s.cycle_theme())
    .build(&theme);

    let trailing_content = row().center_y().gap(6.0).child(quick_theme);
    let trailing_content = if host_native_chrome {
        trailing_content.pr(cx.chrome_insets().trailing)
    } else {
        trailing_content
    };

    let titlebar = TitleBar::<State>::new(theme)
        .key("gallery-titlebar")
        .chrome_style(state.chrome_style)
        .tall(true)
        .maximized(state.shell.maximized)
        .icon(icon(FluentIcon::AllApps))
        .title("WinUI 3 Gallery (Rune)")
        .center_content(title_search(&theme, state, &mut overlays))
        .trailing_content(trailing_content)
        .on_minimize(|s: &mut State| s.shell.minimize_requested = true)
        .on_maximize(|s: &mut State| s.shell.maximize_requested = true)
        .on_close(|s: &mut State| s.shell.close_requested = true);

    WindowShell::<State>::new(theme, titlebar)
        .material(state.backdrop)
        .body(navigation)
        .overlays(overlays)
        .build()
}

pub fn poll(state: &mut State, _time: f64, tx: &mut winui_rune::rune::Tx) -> bool {
    let mut changed = false;
    let confirmed_maximized = tx.window_maximized();
    if state.shell.maximized != confirmed_maximized {
        state.shell.maximized = confirmed_maximized;
        changed = true;
    }
    if state.shell.minimize_requested {
        state.shell.minimize_requested = false;
        tx.minimize();
        changed = true;
    }
    if state.shell.maximize_requested {
        state.shell.maximize_requested = false;
        tx.toggle_maximized();
        changed = true;
    }
    if state.shell.close_requested {
        state.shell.close_requested = false;
        tx.close_window();
        changed = true;
    }
    changed
}
