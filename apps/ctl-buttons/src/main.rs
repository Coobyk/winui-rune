#![forbid(unsafe_code)]

use rune::{AppSpec, Cx, El, col, el, row, text};
use winui_controls_buttons::{
    Button, ButtonVariant, DropDownButton, HyperlinkButton, SplitButton, ToggleButton,
};
use winui_controls_core::winui_root;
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
    toggle_checked: bool,
    dropdown_open: bool,
    split_dropdown_open: bool,
}

fn initial_state() -> State {
    let args: Vec<String> = std::env::args().collect();
    let light = args
        .windows(2)
        .any(|pair| pair[0] == "--theme" && pair[1] == "light");
    State {
        dark: !light,
        toggle_checked: true,
        dropdown_open: false,
        split_dropdown_open: false,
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
    let buttons = col()
        .gap(12.0)
        .child(section_header(&theme, typeface, "Buttons"))
        .child(row().gap(10.0).children(vec![
            Button::<State>::new("ns-standard", "Standard")
                .width(112.0)
                .build(&theme),
            Button::<State>::new("ns-accent", "Accent")
                .variant(ButtonVariant::Accent)
                .width(112.0)
                .build(&theme),
            Button::<State>::new("ns-disabled", "Disabled")
                .disabled(true)
                .width(112.0)
                .build(&theme),
        ]))
        .child(HyperlinkButton::<State>::new("ns-link", "HyperlinkButton").build(&theme))
        .child(
            ToggleButton::<State>::new("ns-toggle", "ToggleButton")
                .checked(state.toggle_checked)
                .width(170.0)
                .on_toggle(|s: &mut State, checked| {
                    s.toggle_checked = checked;
                })
                .build(&theme),
        )
        .child(
            DropDownButton::<State>::new("ns-drop", "DropDownButton")
                .width(190.0)
                .expanded(state.dropdown_open)
                .on_press(|s: &mut State| {
                    s.dropdown_open = !s.dropdown_open;
                    if s.dropdown_open {
                        s.split_dropdown_open = false;
                    }
                })
                .build(&theme),
        )
        .child(
            SplitButton::<State>::new("ns-split", "SplitButton")
                .width(190.0)
                .expanded(state.split_dropdown_open)
                .on_primary_press(|_: &mut State| {})
                .on_dropdown_press(|s: &mut State| {
                    s.split_dropdown_open = !s.split_dropdown_open;
                    if s.split_dropdown_open {
                        s.dropdown_open = false;
                    }
                })
                .build(&theme),
        )
        .child(
            caption(
                &theme,
                typeface,
                "Standard, accent, disabled, hyperlink, toggle, dropdown, and split variants.",
            )
            .wrap(),
        );

    let card = sheet_card(&theme, "ns-buttons-card", 560.0, 311.0, buttons);
    winui_root(
        &theme,
        el().w_full().h_full().padding(20.0).child(card),
        Default::default(),
    )
}

fn main() {
    let spec = AppSpec::<State> {
        min_size: Some((600.0, 351.0)),
        fonts: fonts::MEDEO_FONTS,
        families: (fonts::MEDEO_SANS_FAMILY, fonts::MEDEO_MONO_FAMILY),
        ..AppSpec::new("ctl-buttons", (600.0, 351.0), initial_state, view)
    };
    rune::run(spec);
}
