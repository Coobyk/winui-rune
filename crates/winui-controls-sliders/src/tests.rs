use rune::{Color, Cx, El, Env, Key, KeyEvent, Mods, Runtime, col};
use winui_controls_core::ControlState;
use winui_tokens::{AccentPalette, HighContrastScheme, WinUiTheme};

use crate::{RatingControl, Slider, TickPlacement};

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

fn keypress<S>(rt: &mut Runtime<S>, key: Key) {
    rt.key(KeyEvent {
        key,
        mods: Mods::default(),
    });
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
            Slider::<ThemeCase>::new("slider", 50.0)
                .header("Slider")
                .width(200.0)
                .tick_placement(TickPlacement::BottomRight)
                .tick_frequency(25.0)
                .build(&theme),
        )
        .child(
            RatingControl::<ThemeCase>::new("rating")
                .value(Some(3.5))
                .caption("312 ratings")
                .build(&theme),
        )
}

#[test]
fn slider_and_rating_controls_have_winui_geometry_across_light_dark_custom_accent_and_high_contrast()
 {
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
            (300.0, 180.0),
            Env::new(theme.mode.is_dark(), 1.0),
        );
        rt.frame(0.0);
        assert_size(rect(&rt, "slider-visual"), 200.0, 32.0);
        assert_size(rect(&rt, "rating-star-0"), 20.0, 20.0);
    }
}

#[test]
fn slider_high_contrast_uses_system_highlight_button_text_and_gray_text() {
    for scheme in [
        HighContrastScheme::Aquatic,
        HighContrastScheme::Desert,
        HighContrastScheme::Dusk,
        HighContrastScheme::NightSky,
    ] {
        let theme = WinUiTheme::high_contrast(scheme);
        let colors = scheme.colors();
        assert_eq!(
            crate::slider::slider_track_active_colors(&theme, ControlState::Rest),
            (colors.button_text, colors.highlight),
            "{scheme:?} rest"
        );
        assert_eq!(
            crate::slider::slider_track_active_colors(&theme, ControlState::Hover),
            (colors.button_text, colors.highlight),
            "{scheme:?} hover"
        );
        assert_eq!(
            crate::slider::slider_track_active_colors(&theme, ControlState::Disabled),
            (colors.gray_text, colors.gray_text),
            "{scheme:?} disabled"
        );
    }
}

#[derive(Default)]
struct InteractionState {
    slider: Vec<f32>,
    rating: Vec<Option<f32>>,
}

fn interaction_view(_: &InteractionState, _: &mut Cx<InteractionState>) -> El {
    let theme = WinUiTheme::dark();
    col()
        .padding(10.0)
        .gap(10.0)
        .child(
            Slider::<InteractionState>::new("slider", 50.0)
                .width(200.0)
                .step(1.0)
                .on_change(|s: &mut InteractionState, v| s.slider.push(v))
                .build(&theme),
        )
        .child(
            RatingControl::<InteractionState>::new("rating")
                .on_change(|s: &mut InteractionState, v| s.rating.push(v))
                .build(&theme),
        )
}

#[test]
fn slider_and_rating_callbacks_fire() {
    let mut rt = Runtime::new(
        InteractionState::default(),
        interaction_view,
        (260.0, 180.0),
        Env::new(true, 1.0),
    );
    rt.frame(0.0);

    click(&mut rt, "slider-visual");
    click(&mut rt, "rating-star-2");

    assert_eq!(rt.state.slider.len(), 1);
    assert_eq!(rt.state.rating, [Some(3.0)]);
}

#[test]
fn slider_drag_snaps_and_keyboard_steps_home_end() {
    #[derive(Default)]
    struct S {
        value: f32,
    }
    fn view(s: &S, _: &mut Cx<S>) -> El {
        let theme = WinUiTheme::dark();
        col().padding(10.0).child(
            Slider::<S>::new("slider", s.value)
                .width(200.0)
                .step(5.0)
                .on_change(|s: &mut S, v| s.value = v)
                .build(&theme),
        )
    }
    let mut rt = Runtime::new(S { value: 50.0 }, view, (240.0, 100.0), Env::new(true, 1.0));
    rt.frame(0.0);
    let track = rect(&rt, "slider-visual");
    rt.pointer_down(track[0] + 20.0, track[1] + 16.0);
    rt.pointer_move(track[0] + 128.0, track[1] + 16.0);
    rt.frame(1.0 / 60.0);
    rt.pointer_up(track[0] + 128.0, track[1] + 16.0);
    rt.frame(1.0 / 60.0);
    assert!(
        (rt.state.value - 65.0).abs() < 0.51,
        "value={}",
        rt.state.value
    );

    let before = rt.state.value;
    keypress(&mut rt, Key::Right);
    assert!((rt.state.value - (before + 5.0)).abs() < 0.01);
    keypress(&mut rt, Key::Home);
    assert_eq!(rt.state.value, 0.0);
    keypress(&mut rt, Key::End);
    assert_eq!(rt.state.value, 100.0);
}

#[test]
fn rating_readonly_clear_and_half_value_behave() {
    #[derive(Default)]
    struct S {
        events: Vec<Option<f32>>,
    }
    fn view(_s: &S, _: &mut Cx<S>) -> El {
        let theme = WinUiTheme::dark();
        col()
            .padding(10.0)
            .gap(8.0)
            .child(
                RatingControl::<S>::new("ro")
                    .value(Some(2.5))
                    .read_only(true)
                    .on_change(|s: &mut S, v| s.events.push(v))
                    .build(&theme),
            )
            .child(
                RatingControl::<S>::new("clear")
                    .value(Some(3.0))
                    .clear_enabled(true)
                    .on_change(|s: &mut S, v| s.events.push(v))
                    .build(&theme),
            )
    }
    let mut rt = Runtime::new(S::default(), view, (260.0, 130.0), Env::new(true, 1.0));
    rt.frame(0.0);
    click(&mut rt, "ro-star-3");
    assert!(rt.state.events.is_empty());
    click(&mut rt, "clear-star-2");
    assert_eq!(rt.state.events, [None]);
}

#[test]
fn slider_large_change_and_off_center_thumb_drag() {
    #[derive(Default)]
    struct S {
        value: f32,
    }
    fn view(s: &S, _: &mut Cx<S>) -> El {
        let theme = WinUiTheme::dark();
        col().padding(10.0).child(
            Slider::<S>::new("slider", s.value)
                .width(200.0)
                .step(1.0)
                .large_change(25.0)
                .on_change(|s: &mut S, v| s.value = v)
                .build(&theme),
        )
    }
    let mut rt = Runtime::new(S { value: 50.0 }, view, (240.0, 100.0), Env::new(true, 1.0));
    rt.frame(0.0);
    let track0 = rect(&rt, "slider-visual");
    let initial_center = track0[0] + 9.0 + 0.5 * (200.0 - 18.0);
    rt.pointer_down(initial_center, track0[1] + 16.0);
    rt.pointer_up(initial_center, track0[1] + 16.0);
    rt.frame(1.0 / 60.0);
    keypress(&mut rt, Key::PageUp);
    assert!((rt.state.value - 75.0).abs() < 0.01, "{}", rt.state.value);
    keypress(&mut rt, Key::Right);
    assert!((rt.state.value - 76.0).abs() < 0.01, "{}", rt.state.value);

    rt.frame(0.0);
    let expected = rt.state.value;
    let track = rect(&rt, "slider-visual");
    let center = track[0] + 9.0 + expected / 100.0 * (200.0 - 18.0);
    rt.pointer_down(center + 4.0, track[1] + 16.0);
    rt.pointer_move(center + 4.0, track[1] + 16.0);
    rt.frame(1.0 / 60.0);
    rt.pointer_up(center + 4.0, track[1] + 16.0);
    rt.frame(1.0 / 60.0);
    assert!(
        (rt.state.value - expected).abs() < 0.01,
        "{}",
        rt.state.value
    );
}

#[test]
fn disabled_slider_variant_constructs_without_interaction() {
    fn view(_: &(), _: &mut Cx<()>) -> El {
        let theme = WinUiTheme::high_contrast(HighContrastScheme::Dusk);
        col().padding(10.0).child(
            Slider::<()>::new("disabled-slider", 50.0)
                .disabled(true)
                .width(160.0)
                .build(&theme),
        )
    }
    let mut rt = Runtime::new((), view, (220.0, 100.0), Env::new(true, 1.0));
    rt.frame(0.0);
    assert_size(rect(&rt, "disabled-slider-visual"), 160.0, 32.0);
}

#[test]
fn slider_value_state_colors_drive_paint_from_system_colors_in_high_contrast() {
    for scheme in [
        HighContrastScheme::Aquatic,
        HighContrastScheme::Desert,
        HighContrastScheme::Dusk,
        HighContrastScheme::NightSky,
    ] {
        let theme = WinUiTheme::high_contrast(scheme);
        let colors = scheme.colors();
        assert_eq!(
            crate::slider::slider_value_state_colors(&theme),
            (
                colors.highlight,
                colors.highlight,
                colors.highlight,
                colors.gray_text
            ),
            "{scheme:?}: value fill and thumb disc must paint in system Highlight, \
             falling back to GrayText only when disabled"
        );
    }

    for theme in [WinUiTheme::dark(), WinUiTheme::light()] {
        assert_eq!(
            crate::slider::slider_value_state_colors(&theme),
            (
                theme.colors.accent_fill_default,
                theme.colors.accent_fill_secondary,
                theme.colors.accent_fill_tertiary,
                theme.colors.accent_fill_disabled,
            ),
            "neutral themes keep the generic accent ramp"
        );
    }
}

#[test]
fn slider_value_fill_and_thumb_geometry_is_exact_at_fractional_values_and_scales() {
    fn view(_: &(), _: &mut Cx<()>) -> El {
        let theme = WinUiTheme::dark();
        col()
            .padding(10.0)
            .child(Slider::<()>::new("slider", 33.3).width(200.0).build(&theme))
    }
    // The layout is scale-independent point math: at 100% and 150% the value fill must end
    // exactly at the fractional thumb center dips from the track origin, and the 18x18 thumb
    // layout box must center there. 33.3 snaps to step 1.0, so the effective value is 33.0
    // and the fraction exactly 0.33.
    for scale in [1.0, 1.5] {
        let mut rt = Runtime::new((), view, (260.0, 100.0), Env::new(true, scale));
        rt.frame(0.0);
        let visual = rect(&rt, "slider-visual");
        let value_fill = rect(&rt, "slider-value-fill");
        let thumb = rect(&rt, "slider-thumb");
        let center = 9.0 + 0.33 * (200.0 - 18.0);
        assert!(
            (value_fill[2] - center).abs() < 0.01,
            "scale {scale}: value fill width {} != {center}",
            value_fill[2]
        );
        assert!(
            (value_fill[0] - visual[0]).abs() < 0.01,
            "scale {scale}: value fill starts at the track origin"
        );
        assert!(
            (thumb[0] + thumb[2] * 0.5 - (visual[0] + center)).abs() < 0.01,
            "scale {scale}: thumb center {} != {}",
            thumb[0] + thumb[2] * 0.5 - visual[0],
            center
        );
        assert_size(thumb, 18.0, 18.0);
    }
}
