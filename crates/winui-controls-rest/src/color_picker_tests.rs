use rune::{Color, Cx, El, Env, Runtime, col};
use winui_tokens::{AccentPalette, HighContrastScheme, WinUiTheme};

use crate::{ColorPicker, ColorPickerState};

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

#[derive(Clone, Copy)]
struct ThemeCase {
    theme: WinUiTheme,
}

fn matrix_view(s: &ThemeCase, _: &mut Cx<ThemeCase>) -> El {
    ColorPicker::<ThemeCase>::new("color", ColorPickerState::new(210.0, 0.8, 0.9, 0.75))
        .spectrum_size(320.0)
        .alpha_slider(true)
        .build(&s.theme)
}

#[test]
fn color_picker_has_winui_geometry_across_light_dark_custom_accent_and_high_contrast() {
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
            (420.0, 560.0),
            Env::new(theme.mode.is_dark(), 1.0),
        );
        rt.frame(0.0);
        assert_size(rect(&rt, "color-spectrum"), 320.0, 320.0);
        assert_size(rect(&rt, "color-preview"), 44.0, 320.0);
        assert_size(rect(&rt, "color-value-slider"), 376.0, 32.0);
        assert_size(rect(&rt, "color-alpha-slider"), 376.0, 32.0);
        assert_size(rect(&rt, "color-hex"), 132.0, 32.0);
    }
}

#[test]
fn color_picker_state_hsv_rgb_color_and_hex_roundtrip() {
    let red = ColorPickerState::new(0.0, 1.0, 1.0, 1.0);
    assert_eq!(red.to_srgb(), [1.0, 0.0, 0.0]);
    assert_eq!(red.to_rgb8(), [255, 0, 0]);
    assert_eq!(red.hex(), "#FF0000");

    for hex in ["#0078D4", "#4CC2FF", "#D13438", "#107C10"] {
        let state = ColorPickerState::from_hex(hex).expect(hex);
        assert_eq!(state.hex(), hex);
        let rgb = state.to_srgb();
        let roundtrip = ColorPickerState::from_srgb(rgb, state.alpha);
        assert!((roundtrip.hue - state.hue).abs() < 0.02, "{hex}");
        assert!((roundtrip.sat - state.sat).abs() < 0.002, "{hex}");
        assert!((roundtrip.val - state.val).abs() < 0.002, "{hex}");
        assert_eq!(roundtrip.to_rgb8(), state.to_rgb8(), "{hex}");
    }

    let alpha = ColorPickerState::from_hex("#11223380").unwrap();
    assert_eq!(alpha.hex_alpha(), "#11223380");
    let color = alpha.to_color();
    let roundtrip = ColorPickerState::from_color(color);
    assert!((roundtrip.hue - alpha.hue).abs() < 0.1);
    assert!((roundtrip.sat - alpha.sat).abs() < 0.005);
    assert!((roundtrip.val - alpha.val).abs() < 0.005);
    assert!((roundtrip.alpha - alpha.alpha).abs() < 0.005);
    assert_eq!(
        ColorPickerState::new(-30.0, 2.0, -1.0, 2.0),
        ColorPickerState::new(330.0, 1.0, 0.0, 1.0)
    );
}

#[test]
fn color_picker_drag_updates_hue_saturation_value_and_alpha() {
    #[derive(Clone, Copy)]
    struct S {
        color: ColorPickerState,
    }
    fn view(s: &S, _: &mut Cx<S>) -> El {
        let theme = WinUiTheme::dark();
        col().padding(10.0).child(
            ColorPicker::<S>::new("color", s.color)
                .alpha_slider(true)
                .on_change(|s: &mut S, next| s.color = next)
                .build(&theme),
        )
    }
    let mut rt = Runtime::new(
        S {
            color: ColorPickerState::new(0.0, 0.0, 1.0, 1.0),
        },
        view,
        (400.0, 480.0),
        Env::new(true, 1.0),
    );
    rt.frame(0.0);
    let spectrum = rect(&rt, "color-spectrum");
    // 256 px spectrum: x ≈ 127.5 -> hue ≈ 180, y ≈ 63.5 -> saturation ≈ 0.75.
    rt.pointer_down(spectrum[0] + 127.0, spectrum[1] + 63.0);
    rt.pointer_up(spectrum[0] + 127.0, spectrum[1] + 63.0);
    rt.frame(1.0 / 60.0);
    assert!((rt.state.color.hue - 180.0).abs() < 4.0);
    assert!((rt.state.color.sat - 0.75).abs() < 0.03);

    // 312 px slider strip: thumb travel is inset by half the 18 px thumb, so the
    // 0.5 position sits at x = 9 + 0.5 * (312 - 18) = 156.
    let value = rect(&rt, "color-value-slider");
    rt.pointer_down(value[0] + 156.0, value[1] + 16.0);
    rt.pointer_up(value[0] + 156.0, value[1] + 16.0);
    rt.frame(1.0 / 60.0);
    assert!((rt.state.color.val - 0.5).abs() < 0.03);

    let alpha = rect(&rt, "color-alpha-slider");
    rt.pointer_down(alpha[0] + 82.0, alpha[1] + 16.0);
    rt.pointer_up(alpha[0] + 82.0, alpha[1] + 16.0);
    rt.frame(1.0 / 60.0);
    assert!((rt.state.color.alpha - 0.25).abs() < 0.03);
}

#[test]
fn color_picker_hex_parsing_and_default_geometry() {
    assert_eq!(
        ColorPickerState::from_hex("#F00").unwrap().to_rgb8(),
        [255, 0, 0]
    );
    {
        let c = ColorPickerState::from_hex("33669980").unwrap();
        assert_eq!(c.to_rgb8(), [51, 102, 153]);
        assert!((c.alpha - 128.0 / 255.0).abs() < 0.005);
    }
    assert!(ColorPickerState::from_hex("#GG0000").is_none());
    fn view(_: &(), _: &mut Cx<()>) -> El {
        ColorPicker::<()>::new("color", ColorPickerState::default())
            .alpha_slider(true)
            .build(&WinUiTheme::dark())
    }
    let mut rt = Runtime::new((), view, (420.0, 420.0), Env::new(true, 1.0));
    rt.frame(0.0);
    assert_size(rect(&rt, "color-spectrum"), 256.0, 256.0);
    assert_size(rect(&rt, "color-preview"), 44.0, 256.0);
    assert_size(rect(&rt, "color-value-slider"), 312.0, 32.0);
    assert_size(rect(&rt, "color-alpha-slider"), 312.0, 32.0);
    assert_size(rect(&rt, "color-hex"), 132.0, 32.0);
}
