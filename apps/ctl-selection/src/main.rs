#![forbid(unsafe_code)]

use rune::{AppSpec, Cx, El, col, el, row, text};
use winui_controls_core::shared::caption_text;
use winui_controls_core::winui_root;
use winui_controls_selection::{CheckBox, CheckState, RadioButton, ToggleSwitch};
use winui_controls_sliders::{Slider, TickPlacement};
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
    check_unchecked: CheckState,
    check_checked: CheckState,
    check_indeterminate: CheckState,
    radio_selection: String,
    slider_value: f32,
    switch_off_value: bool,
    switch_on_value: bool,
}

fn initial_state() -> State {
    let args: Vec<String> = std::env::args().collect();
    let light = args
        .windows(2)
        .any(|pair| pair[0] == "--theme" && pair[1] == "light");
    State {
        dark: !light,
        check_unchecked: CheckState::Unchecked,
        check_checked: CheckState::Checked,
        check_indeterminate: CheckState::Indeterminate,
        radio_selection: "on".into(),
        slider_value: 60.0,
        switch_off_value: false,
        switch_on_value: true,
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
    let selection = col()
        .gap(12.0)
        .child(section_header(&theme, typeface, "Selection"))
        .child(
            CheckBox::<State>::new("ns-check-off", "Unchecked")
                .check_state(state.check_unchecked)
                .on_change(|s: &mut State, value| {
                    s.check_unchecked = value;
                })
                .build(&theme),
        )
        .child(
            CheckBox::<State>::new("ns-check-on", "Checked")
                .check_state(state.check_checked)
                .on_change(|s: &mut State, value| {
                    s.check_checked = value;
                })
                .build(&theme),
        )
        .child(
            CheckBox::<State>::new("ns-check-ind", "Indeterminate")
                .check_state(state.check_indeterminate)
                .on_change(|s: &mut State, value| {
                    s.check_indeterminate = value;
                })
                .build(&theme),
        )
        .child(
            CheckBox::<State>::new("ns-check-disabled", "Disabled")
                .checked(true)
                .disabled(true)
                .build(&theme),
        )
        // XAML Rectangle Margin="0,4" inside a Spacing=12 StackPanel: the wrapper's
        // padding reproduces the 4 px air on both sides of the 1 px divider.
        .child(
            col()
                .py(4.0)
                .child(el().h(1.0).w_full().fill(theme.colors.card_stroke_default)),
        )
        .child(
            col()
                .role("radiogroup")
                .focus_group()
                .gap(12.0)
                .child(
                    RadioButton::<State>::new("ns-radio-off", "RadioButton unchecked")
                        .checked(state.radio_selection == "off")
                        .on_change(|s: &mut State, checked| {
                            if checked {
                                s.radio_selection = "off".into();
                            }
                        })
                        .build(&theme),
                )
                .child(
                    RadioButton::<State>::new("ns-radio-on", "RadioButton checked")
                        .checked(state.radio_selection == "on")
                        .on_change(|s: &mut State, checked| {
                            if checked {
                                s.radio_selection = "on".into();
                            }
                        })
                        .build(&theme),
                ),
        )
        .child(
            RadioButton::<State>::new("ns-radio-disabled", "RadioButton disabled")
                .disabled(true)
                .build(&theme),
        );

    let switches = col()
        .gap(14.0)
        .child(section_header(&theme, typeface, "Switches and sliders"))
        .child(
            ToggleSwitch::<State>::new("ns-switch-off")
                .header("ToggleSwitch off")
                .on(state.switch_off_value)
                .on_change(|s: &mut State, on| {
                    s.switch_off_value = on;
                })
                .build(&theme),
        )
        .child(
            ToggleSwitch::<State>::new("ns-switch-on")
                .header("ToggleSwitch on")
                .on(state.switch_on_value)
                .on_change(|s: &mut State, on| {
                    s.switch_on_value = on;
                })
                .build(&theme),
        )
        .child(
            ToggleSwitch::<State>::new("ns-switch-disabled")
                .header("ToggleSwitch disabled")
                .on(true)
                .disabled(true)
                .build(&theme),
        )
        .child(
            col()
                .py(4.0)
                .child(el().h(1.0).w_full().fill(theme.colors.card_stroke_default)),
        )
        .child(caption_text(
            &theme,
            "Horizontal slider with ticks",
            theme.colors.text_secondary,
        ))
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
        );

    let cards = row().gap(16.0).children(vec![
        sheet_card(&theme, "ns-selection-card", 470.0, 383.0, selection),
        sheet_card(&theme, "ns-switch-card", 477.0, 383.0, switches),
    ]);
    winui_root(
        &theme,
        el().w_full().h_full().padding(20.0).child(cards),
        Default::default(),
    )
}

fn main() {
    let spec = AppSpec::<State> {
        min_size: Some((1003.0, 423.0)),
        fonts: fonts::MEDEO_FONTS,
        families: (fonts::MEDEO_SANS_FAMILY, fonts::MEDEO_MONO_FAMILY),
        ..AppSpec::new("ctl-selection", (1003.0, 423.0), initial_state, view)
    };
    rune::run(spec);
}
