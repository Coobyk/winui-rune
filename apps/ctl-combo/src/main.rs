#![forbid(unsafe_code)]

use rune::{AppSpec, Cx, El, col, el, text};
use winui_controls_combo::{ComboBox, ComboBoxItem};
use winui_controls_core::{OverlayLayer, winui_root};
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
    combo_open: bool,
    combo_selected: Option<usize>,
}

fn initial_state() -> State {
    let args: Vec<String> = std::env::args().collect();
    let light = args
        .windows(2)
        .any(|pair| pair[0] == "--theme" && pair[1] == "light");
    State {
        dark: !light,
        combo_open: false,
        combo_selected: Some(1),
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
    let mut overlays = OverlayLayer::new();
    let combo_column = col()
        .grow(1.0)
        .shrink()
        .min_w(0.0)
        .gap(8.0)
        .child(section_header(&theme, typeface, "ComboBox"))
        .child(
            ComboBox::<State>::new("ns-combo-selected")
                .header("Choose an item")
                .items([
                    ComboBoxItem::new("First item"),
                    ComboBoxItem::new("Selected item"),
                    ComboBoxItem::new("Third item"),
                    ComboBoxItem::new("Disabled item").disabled(true),
                ])
                .selected(state.combo_selected)
                .open(state.combo_open)
                .width(250.0)
                .on_toggle(|s: &mut State| {
                    s.combo_open = !s.combo_open;
                })
                .on_close(|s: &mut State| {
                    s.combo_open = false;
                })
                .on_select(|s: &mut State, index| {
                    s.combo_selected = Some(index);
                })
                .build(&theme, &mut overlays),
        )
        .child(
            ComboBox::<State>::new("ns-combo-disabled")
                .placeholder("Disabled ComboBox")
                .items([ComboBoxItem::new("Disabled ComboBox")])
                .disabled(true)
                .width(250.0)
                .build(&theme, &mut overlays),
        );

    let card = sheet_card(&theme, "ns-combo-card", 300.0, 170.0, combo_column);
    winui_root(
        &theme,
        el().w_full().h_full().padding(20.0).child(card),
        overlays,
    )
}

fn main() {
    let spec = AppSpec::<State> {
        min_size: Some((340.0, 210.0)),
        fonts: fonts::MEDEO_FONTS,
        families: (fonts::MEDEO_SANS_FAMILY, fonts::MEDEO_MONO_FAMILY),
        ..AppSpec::new("ctl-combo", (340.0, 210.0), initial_state, view)
    };
    rune::run(spec);
}
