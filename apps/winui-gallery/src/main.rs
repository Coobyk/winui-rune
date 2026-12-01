#![forbid(unsafe_code)]

mod northstar;
mod pages;
mod shell;
mod state;

use state::{NorthStarScene, Page, State};
use winui_rune::fonts;
use winui_rune::prelude::*;
use winui_rune::rune::{App, AppSpec, Cx, El, Key, KeyEvent, Mods, Titlebar, Tx};

fn view(state: &State, cx: &mut Cx<State>) -> El {
    state::set_system_dark(cx.system_dark());
    if state.northstar.is_some() {
        northstar::scene(state)
    } else {
        shell::gallery_view(state, cx)
    }
}

fn on_key(state: &mut State, event: &KeyEvent, _tx: &mut Tx) -> bool {
    if event.key != Key::Escape || event.mods != Mods::default() {
        return false;
    }
    if state.page == Page::Dialogs && state.dialogs.dismiss_all() {
        return true;
    }
    if state.shell.search_open {
        state.shell.search_open = false;
        state.shell.search_highlight = None;
        return true;
    }
    false
}

fn gallery_scene(state: &mut State) {
    state.northstar = None;
    state.page = Page::Home;
}

fn northstar_basic_input(state: &mut State) {
    state.reset_for_northstar(NorthStarScene::BasicInput);
}

fn northstar_text_inputs(state: &mut State) {
    state.reset_for_northstar(NorthStarScene::TextInputs);
}

fn northstar_navigation_status(state: &mut State) {
    state.reset_for_northstar(NorthStarScene::NavigationStatus);
}

fn northstar_collections_layout(state: &mut State) {
    state.reset_for_northstar(NorthStarScene::CollectionsLayout);
}

fn high_contrast_aquatic(state: &mut State) {
    state.northstar = None;
    state.page = Page::BasicInput;
    state.theme_mode = ThemeMode::HighContrast(HighContrastScheme::Aquatic);
    state.theme_user_set = true;
    state.backdrop = BackdropMaterial::Solid;
}

fn high_contrast_night_sky(state: &mut State) {
    state.northstar = None;
    state.page = Page::Status;
    state.theme_mode = ThemeMode::HighContrast(HighContrastScheme::NightSky);
    state.theme_user_set = true;
    state.backdrop = BackdropMaterial::Solid;
}

fn settings_page(state: &mut State) {
    state.northstar = None;
    state.page = Page::Settings;
    state.shell.nav_pane_open = true;
}

fn icons_catalog(state: &mut State) {
    state.northstar = None;
    state.page = Page::DesignIcons;
    state.shell.nav_pane_open = true;
}

fn initial_state() -> State {
    let mut state = State::default();
    let args: Vec<String> = std::env::args().collect();
    if let Some(pos) = args.iter().position(|a| a == "--scene") {
        if let Some(name) = args.get(pos + 1) {
            let scene = match name.as_str() {
                "northstar-basic-input" => Some(northstar_basic_input as fn(&mut State)),
                "northstar-text-inputs" => Some(northstar_text_inputs as fn(&mut State)),
                "northstar-navigation-status" => {
                    Some(northstar_navigation_status as fn(&mut State))
                }
                "northstar-collections-layout" => {
                    Some(northstar_collections_layout as fn(&mut State))
                }
                "high-contrast-aquatic" => Some(high_contrast_aquatic as fn(&mut State)),
                "high-contrast-night-sky" => Some(high_contrast_night_sky as fn(&mut State)),
                "settings-page" => Some(settings_page as fn(&mut State)),
                "icons-catalog" => Some(icons_catalog as fn(&mut State)),
                _ => None,
            };
            if let Some(scene) = scene {
                scene(&mut state);
            }
        }
    }
    state
}

fn main() {
    let spec = AppSpec::<State> {
        min_size: Some((1120.0, 720.0)),
        fonts: fonts::MEDEO_FONTS,
        families: (fonts::MEDEO_SANS_FAMILY, fonts::MEDEO_MONO_FAMILY),
        scenes: &[
            ("gallery", gallery_scene),
            ("northstar-basic-input", northstar_basic_input),
            ("northstar-text-inputs", northstar_text_inputs),
            ("northstar-navigation-status", northstar_navigation_status),
            ("northstar-collections-layout", northstar_collections_layout),
            ("high-contrast-aquatic", high_contrast_aquatic),
            ("high-contrast-night-sky", high_contrast_night_sky),
            ("settings-page", settings_page),
            ("icons-catalog", icons_catalog),
        ],
        poll: Some(shell::poll),
        on_key: Some(on_key),
        ..AppSpec::new(
            "WinUI 3 Gallery (Rune)",
            (1585.0, 860.0),
            initial_state,
            view,
        )
    };
    App::new(spec)
        .titlebar(Titlebar::new(48.0).controls(false))
        .run();
}
