use rune::{Color, Cx, El, Env, Runtime, col};
use winui_tokens::{AccentPalette, HighContrastScheme, WinUiTheme};

use winui_controls_core::ControlState;

use crate::selection::unchecked_box_colors;
use crate::toggle_switch::toggle_knob_geometry;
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

fn assert_rect(actual: [f32; 4], expected: [f32; 4]) {
    assert!(
        actual
            .iter()
            .zip(expected)
            .all(|(a, e)| (a - e).abs() < 0.02),
        "rect {actual:?} != {expected:?}"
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
        assert_size(rect(&rt, "radio-dot"), 12.0, 12.0);
        assert_size(rect(&rt, "switch-track"), 40.0, 20.0);
        assert_size(rect(&rt, "switch-knob"), 12.0, 12.0);

        // CheckBox FocusVisualMargin=-7,-3,-7,-3: the outer edge of the 2 px
        // primary stroke is 7 dip out horizontally and 3 dip out vertically; the
        // 1 px secondary band begins one primary-stroke thickness inside it.
        let root = rect(&rt, "check");
        let primary = rect(&rt, "check-focus-primary");
        let secondary = rect(&rt, "check-focus-secondary");
        assert_rect(
            primary,
            [root[0] - 7.0, root[1] - 3.0, root[2] + 14.0, root[3] + 6.0],
        );
        assert_rect(
            secondary,
            [root[0] - 5.0, root[1] - 1.0, root[2] + 10.0, root[3] + 2.0],
        );

        // The checked radio dot is centered in its 20 dip ring, and the on-state
        // switch knob sits in the translated native 20 dip knob grid at x=23.5.
        let circle = rect(&rt, "radio-circle");
        let dot = rect(&rt, "radio-dot");
        assert!((dot[0] - circle[0] - 4.0).abs() < 0.02);
        assert!((dot[1] - circle[1] - 4.0).abs() < 0.02);
        let track = rect(&rt, "switch-track");
        let knob = rect(&rt, "switch-knob");
        assert!((knob[0] - track[0] - 23.5).abs() < 0.03);
        assert!((knob[1] - track[1] - 4.0).abs() < 0.03);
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
fn native_knob_geometry_and_pressed_stroke_tokens_are_exact() {
    assert_eq!(
        toggle_knob_geometry(false, ControlState::Rest),
        [3.5, 4.0, 12.0, 12.0]
    );
    assert_eq!(
        toggle_knob_geometry(true, ControlState::Rest),
        [3.5, 4.0, 12.0, 12.0]
    );
    assert_eq!(
        toggle_knob_geometry(false, ControlState::Hover),
        [2.5, 3.0, 14.0, 14.0]
    );
    assert_eq!(
        toggle_knob_geometry(true, ControlState::Hover),
        [2.5, 3.0, 14.0, 14.0]
    );
    assert_eq!(
        toggle_knob_geometry(false, ControlState::Pressed),
        [3.0, 3.0, 17.0, 14.0]
    );
    assert_eq!(
        toggle_knob_geometry(true, ControlState::Pressed),
        [0.0, 3.0, 17.0, 14.0]
    );

    let theme = WinUiTheme::dark();
    assert_eq!(
        unchecked_box_colors(&theme, ControlState::Pressed).1,
        theme.colors.control_strong_stroke_disabled
    );
    assert_eq!(
        unchecked_box_colors(&theme, ControlState::Rest).1,
        theme.colors.control_strong_stroke_default
    );
}

#[test]
fn forced_switch_states_share_native_capsule_geometry_at_fractional_scale() {
    fn view(_: &(), _: &mut Cx<()>) -> El {
        let theme = WinUiTheme::dark();
        col()
            .padding(10.0)
            .gap(8.0)
            .child(
                ToggleSwitch::<()>::new("sw-off-press")
                    .state(ControlState::Pressed)
                    .build(&theme),
            )
            .child(
                ToggleSwitch::<()>::new("sw-on-press")
                    .on(true)
                    .state(ControlState::Pressed)
                    .build(&theme),
            )
            .child(
                ToggleSwitch::<()>::new("sw-on-hover")
                    .on(true)
                    .state(ControlState::Hover)
                    .build(&theme),
            )
    }
    let mut rt = Runtime::new((), view, (260.0, 180.0), Env::new(true, 1.5));
    rt.frame(0.0);
    for (key, x, w, h) in [
        ("sw-off-press", 3.0, 17.0, 14.0),
        ("sw-on-press", 20.0, 17.0, 14.0),
        ("sw-on-hover", 22.5, 14.0, 14.0),
    ] {
        let track = rect(&rt, &format!("{key}-track"));
        let knob = rect(&rt, &format!("{key}-knob"));
        assert!((knob[0] - track[0] - x).abs() < 0.03, "{key} x");
        assert!((knob[1] - track[1] - 3.0).abs() < 0.03, "{key} y");
        assert_size(knob, w, h);
    }
}

#[test]
fn live_switch_press_grows_to_native_capsule_and_releases_to_hover_circle() {
    fn view(_: &(), _: &mut Cx<()>) -> El {
        ToggleSwitch::<()>::new("live-switch").build(&WinUiTheme::dark())
    }
    let mut rt = Runtime::new((), view, (180.0, 80.0), Env::new(true, 1.5));
    rt.frame(0.0);
    let root = rect(&rt, "live-switch");
    let (x, y) = (root[0] + 10.0, root[1] + root[3] * 0.5);
    rt.pointer_down(x, y);
    for _ in 0..8 {
        rt.frame(1.0 / 60.0);
    }
    rt.settle_all();
    let track = rect(&rt, "live-switch-track");
    let knob = rect(&rt, "live-switch-knob");
    assert!(
        (knob[0] - track[0] - 3.0).abs() < 0.08,
        "pressed x: {knob:?}"
    );
    assert_size(knob, 17.0, 14.0);
    rt.pointer_up(x, y);
    for _ in 0..8 {
        rt.frame(1.0 / 60.0);
    }
    rt.settle_all();
    assert_size(rect(&rt, "live-switch-knob"), 14.0, 14.0);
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
