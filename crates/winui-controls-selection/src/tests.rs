use rune::{Color, Cx, El, Env, Runtime, col};
use winui_tokens::{AccentPalette, HighContrastScheme, WinUiTheme};

use crate::{CheckBox, CheckState, RadioButton, RadioButtons, ToggleSwitch};

fn rect<S>(rt: &Runtime<S>, key: &str) -> [f32; 4] {
    rt.presented(key)
        .unwrap_or_else(|| panic!("missing {key}"))
        .0
}

fn assert_size(actual: [f32; 4], w: f32, h: f32) {
    assert!(
        (actual[2] - w).abs() < 0.01 && (actual[3] - h).abs() < 0.01,
        "size {actual:?} != {w}x{h}"
    );
}

fn click<S>(rt: &mut Runtime<S>, key: &str) {
    let r = rect(rt, key);
    let (x, y) = (r[0] + r[2] * 0.5, r[1] + r[3] * 0.5);
    rt.pointer_down(x, y);
    rt.pointer_up(x, y);
    rt.frame(1.0 / 60.0);
    rt.frame(1.0 / 60.0);
}

#[derive(Clone, Copy)]
struct ThemeCase {
    theme: WinUiTheme,
}

fn matrix_view(s: &ThemeCase, _: &mut Cx<ThemeCase>) -> El {
    let theme = s.theme;
    col()
        .padding(10.0)
        .gap(8.0)
        .child(
            CheckBox::<ThemeCase>::new("check", "Check")
                .checked(true)
                .build(&theme),
        )
        .child(
            CheckBox::<ThemeCase>::new("mixed", "Mixed")
                .indeterminate()
                .build(&theme),
        )
        .child(
            RadioButton::<ThemeCase>::new("radio", "Radio")
                .checked(true)
                .build(&theme),
        )
        .child(
            RadioButtons::<ThemeCase>::new("radio-group")
                .header("Group")
                .max_columns(2)
                .item(RadioButton::new("radio-a", "A").checked(true))
                .item(RadioButton::new("radio-b", "B"))
                .item(RadioButton::new("radio-c", "C"))
                .build(&theme),
        )
        .child(
            ToggleSwitch::<ThemeCase>::new("switch")
                .header("Switch")
                .on(true)
                .build(&theme),
        )
}

#[test]
fn selection_controls_have_winui_geometry_across_light_dark_custom_accent_and_high_contrast() {
    let custom =
        AccentPalette::from_base(rune::color::hex("#D13438").unwrap_or(Color::TRANSPARENT));
    let themes = [
        WinUiTheme::light(),
        WinUiTheme::dark(),
        WinUiTheme::dark().with_accent(custom),
        WinUiTheme::high_contrast(HighContrastScheme::Aquatic),
        WinUiTheme::high_contrast(HighContrastScheme::Desert),
        WinUiTheme::high_contrast(HighContrastScheme::Dusk),
        WinUiTheme::high_contrast(HighContrastScheme::NightSky),
    ];

    for theme in themes {
        let mut rt = Runtime::new(
            ThemeCase { theme },
            matrix_view,
            (360.0, 360.0),
            Env::new(theme.mode.is_dark(), 1.0),
        );
        rt.frame(0.0);
        assert_size(rect(&rt, "check-box"), 20.0, 20.0);
        assert_size(rect(&rt, "mixed-box"), 20.0, 20.0);
        assert_size(rect(&rt, "radio-circle"), 20.0, 20.0);
        assert_size(rect(&rt, "radio-dot"), 10.5, 10.5);
        assert_size(rect(&rt, "switch-track"), 40.0, 20.0);
        assert_size(rect(&rt, "switch-knob"), 12.0, 12.0);
    }
}

#[derive(Default)]
struct InteractionState {
    check: Option<CheckState>,
    radio: usize,
    switch: Option<bool>,
}

fn interaction_view(_: &InteractionState, _: &mut Cx<InteractionState>) -> El {
    let theme = WinUiTheme::dark();
    col()
        .padding(10.0)
        .gap(10.0)
        .child(
            CheckBox::<InteractionState>::new("check", "Check")
                .on_change(|s: &mut InteractionState, v| s.check = Some(v))
                .build(&theme),
        )
        .child(
            RadioButton::<InteractionState>::new("radio", "Radio")
                .on_change(|s: &mut InteractionState, v| {
                    if v {
                        s.radio += 1;
                    }
                })
                .build(&theme),
        )
        .child(
            ToggleSwitch::<InteractionState>::new("switch")
                .on_change(|s: &mut InteractionState, v| s.switch = Some(v))
                .build(&theme),
        )
}

#[test]
fn selection_callbacks_fire_for_checkbox_radio_and_switch() {
    let mut rt = Runtime::new(
        InteractionState::default(),
        interaction_view,
        (240.0, 180.0),
        Env::new(true, 1.0),
    );
    rt.frame(0.0);

    click(&mut rt, "check");
    click(&mut rt, "radio");
    click(&mut rt, "switch");

    assert_eq!(rt.state.check, Some(CheckState::Checked));
    assert_eq!(rt.state.radio, 1);
    assert_eq!(rt.state.switch, Some(true));
}

#[test]
fn disabled_selection_variants_construct_without_interaction() {
    fn view(_: &(), _: &mut Cx<()>) -> El {
        let theme = WinUiTheme::high_contrast(HighContrastScheme::Dusk);
        col()
            .padding(10.0)
            .gap(8.0)
            .child(
                CheckBox::<()>::new("disabled-check", "Disabled")
                    .disabled(true)
                    .checked(true)
                    .build(&theme),
            )
            .child(
                ToggleSwitch::<()>::new("disabled-switch")
                    .disabled(true)
                    .on(true)
                    .build(&theme),
            )
    }
    let mut rt = Runtime::new((), view, (220.0, 130.0), Env::new(true, 1.0));
    rt.frame(0.0);
    assert_size(rect(&rt, "disabled-check-box"), 20.0, 20.0);
    assert_size(rect(&rt, "disabled-switch-track"), 40.0, 20.0);
}
