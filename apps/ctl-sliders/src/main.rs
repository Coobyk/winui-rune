#![forbid(unsafe_code)]

use rune::{AppSpec, Cx, El, col, el, text};
use winui_controls_core::winui_root;
use winui_controls_sliders::{RatingControl, Slider, TickPlacement};
use winui_tokens::{AccentPalette, FontPreference, ThemeMode, WinUiTheme, WinUiType};

mod fonts {
    pub const MEDEO_SANS: &[u8] = include_bytes!("../../../assets/fonts/MedeoSans[opsz,wght].ttf");
    pub const MEDEO_MONO: &[u8] = include_bytes!("../../../assets/fonts/MedeoMono[wght].ttf");
    pub const MEDEO_FONTS: &[&[u8]] = &[MEDEO_SANS, MEDEO_MONO];
    pub const MEDEO_SANS_FAMILY: &str = "Medeo Sans";
    pub const MEDEO_MONO_FAMILY: &str = "Medeo Mono";
}

struct State {
    dark: bool,
    slider_value: f32,
    rating: Option<f32>,
}

fn initial_state() -> State {
    let args: Vec<String> = std::env::args().collect();
    let light = args
        .windows(2)
        .any(|pair| pair[0] == "--theme" && pair[1] == "light");
    State {
        dark: !light,
        slider_value: 60.0,
        rating: Some(3.0),
    }
}

fn theme(state: &State) -> WinUiTheme {
    WinUiTheme::new(
        if state.dark {
            ThemeMode::Dark
        } else {
            ThemeMode::Light
        },
        AccentPalette::WINDOWS_BLUE,
    )
    .with_fonts(FontPreference::Medeo)
}

fn caption(theme: &WinUiTheme, typeface: WinUiType, value: impl Into<String>) -> El {
    text(value)
        .font(typeface.caption)
        .color(theme.colors.text_secondary)
}

fn section_header(theme: &WinUiTheme, typeface: WinUiType, value: &'static str) -> El {
    text(value)
        .font(typeface.body_strong)
        .color(theme.colors.text_primary)
        .mb(10.0)
}

fn sheet_card(theme: &WinUiTheme, key: &'static str, width: f32, height: f32, content: El) -> El {
    col()
        .key(key)
        .w(width)
        .h(height)
        .padding(16.0)
        .radius(8.0)
        .fill(theme.colors.card_bg_default)
        .border(1.0, theme.colors.card_stroke_default)
        .child(content.w_full().min_w(0.0))
}

fn view(state: &State, _: &mut Cx<State>) -> El {
    let theme = theme(state);
    let typeface = theme.typeface();
    let rating = col()
        .gap(8.0)
        .child(section_header(&theme, typeface, "RatingControl"))
        .child(
            RatingControl::<State>::new("ns-rating")
                .value(state.rating)
                .caption("312 ratings")
                .on_change(|s: &mut State, rating| {
                    s.rating = rating;
                })
                .build(&theme),
        )
        .child(
            RatingControl::<State>::new("ns-rating-disabled")
                .value(Some(4.0))
                .disabled(true)
                .build(&theme),
        )
        .child(caption(
            &theme,
            typeface,
            "Interactive and disabled rating states",
        ));

    let content = col()
        .gap(12.0)
        .child(section_header(&theme, typeface, "Sliders"))
        .child(caption(&theme, typeface, "Horizontal slider with ticks"))
        .child(
            Slider::<State>::new("ns-slider", state.slider_value)
                .width(330.0)
                .range(0.0, 100.0)
                .tick_placement(TickPlacement::Outside)
                .tick_frequency(20.0)
                .on_change(|s: &mut State, value| {
                    s.slider_value = value;
                })
                .build(&theme),
        )
        .child(el().h(1.0).w_full().fill(theme.colors.card_stroke_default))
        .child(rating);

    let card = sheet_card(&theme, "ns-sliders-card", 362.0, 269.0, content);
    winui_root(
        &theme,
        el().w_full().h_full().padding(20.0).child(card),
        Default::default(),
    )
}

fn main() {
    let spec = AppSpec::<State> {
        min_size: Some((402.0, 309.0)),
        fonts: fonts::MEDEO_FONTS,
        families: (fonts::MEDEO_SANS_FAMILY, fonts::MEDEO_MONO_FAMILY),
        ..AppSpec::new("ctl-sliders", (402.0, 309.0), initial_state, view)
    };
    rune::run(spec);
}
