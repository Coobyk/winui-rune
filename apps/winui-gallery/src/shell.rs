use winui_rune::controls::{basic_input, navigation as nav, text as tx};
use winui_rune::prelude::*;
use winui_rune::rune::{Cx, El, row};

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

fn title_search(theme: &WinUiTheme, state: &State, overlays: &mut OverlayLayer) -> El {
    tx::AutoSuggestBox::<State>::new("gallery-titlebar-search", &state.shell.search_edit)
        .label("Search controls")
        .placeholder("Search controls")
        .suggestions(page_suggestions(&state.shell.search_edit.text))
        .open(state.shell.search_open)
        .highlighted_index(state.shell.search_highlight)
        .width(360.0)
        .on_edit(|s: &mut State| &mut s.shell.search_edit)
        .on_input_change(|s: &mut State, _| s.shell.search_open = true)
        .on_focus_within_change(|s: &mut State, within, _| s.shell.search_open = within)
        .on_suggestion_chosen(|s: &mut State, _value, _| {
            let query = s.shell.search_edit.text.clone();
            if let Some(page) = Page::from_search(&query) {
                s.page = page;
                s.shell.search_edit.clear();
            }
            s.shell.search_open = false;
        })
        .on_popup_dismiss(|s: &mut State, _| s.shell.search_open = false)
        .build_with_overlay(theme, overlays)
}

fn nav_search(theme: &WinUiTheme, state: &State, overlays: &mut OverlayLayer) -> El {
    tx::AutoSuggestBox::<State>::new("gallery-nav-search", &state.shell.search_edit)
        .label("Search gallery pages")
        .placeholder("Search")
        .suggestions(page_suggestions(&state.shell.search_edit.text))
        .open(state.shell.search_open)
        .highlighted_index(state.shell.search_highlight)
        .width(264.0)
        .on_edit(|s: &mut State| &mut s.shell.search_edit)
        .on_input_change(|s: &mut State, _| s.shell.search_open = true)
        .on_focus_within_change(|s: &mut State, within, _| s.shell.search_open = within)
        .on_suggestion_chosen(|s: &mut State, _value, _| {
            let query = s.shell.search_edit.text.clone();
            if let Some(page) = Page::from_search(&query) {
                s.page = page;
                s.shell.search_edit.clear();
            }
            s.shell.search_open = false;
        })
        .on_popup_dismiss(|s: &mut State, _| s.shell.search_open = false)
        .build_with_overlay(theme, overlays)
}

pub fn gallery_view(state: &State, _cx: &mut Cx<State>) -> El {
    let theme = state.theme();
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
        .search_box(nav_search(&theme, state, &mut overlays))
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
    .width(136.0)
    .on_press(|s: &mut State| s.cycle_theme())
    .build(&theme);

    let titlebar = TitleBar::<State>::new(theme)
        .key("gallery-titlebar")
        .chrome_style(state.chrome_style)
        .tall(true)
        .maximized(state.shell.maximized)
        .pane_toggle(|s: &mut State| s.shell.nav_pane_open = !s.shell.nav_pane_open)
        .icon(icon(FluentIcon::AllApps))
        .title("WinUI 3 Gallery (Rune)")
        .center_content(title_search(&theme, state, &mut overlays))
        .trailing_content(row().center_y().gap(6.0).child(quick_theme))
        .on_minimize(|s: &mut State| s.shell.minimize_requested = true)
        .on_maximize(|s: &mut State| {
            s.shell.maximize_requested = true;
            s.shell.maximized = !s.shell.maximized;
        })
        .on_close(|s: &mut State| s.shell.close_requested = true);

    WindowShell::<State>::new(theme, titlebar)
        .material(state.backdrop)
        .body(navigation)
        .overlays(overlays)
        .build()
}

pub fn poll(state: &mut State, _time: f64, tx: &mut winui_rune::rune::Tx) -> bool {
    let mut changed = false;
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
