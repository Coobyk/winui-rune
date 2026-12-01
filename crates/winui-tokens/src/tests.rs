use rune::Color;
use rune::tok::Family;

use crate::*;

fn hex(color: Color) -> String {
    to_argb_hex(color)
}

#[test]
fn argb_parse_and_roundtrip() {
    assert_eq!(hex(argb("#0FFFFFFF")), "#0FFFFFFF");
    assert_eq!(hex(argb("#B31E1E1E")), "#B31E1E1E");
    assert_eq!(hex(argb("#202020")), "#FF202020");
    assert_eq!(argb("not-a-color"), Color::TRANSPARENT);
}

#[test]
fn dark_tokens_match_winui_spec_exactly() {
    let c = WinUiTheme::dark().colors;
    let cases = [
        (c.solid_bg_base, "#FF202020"),
        (c.solid_bg_base_alt, "#FF0A0A0A"),
        (c.solid_bg_secondary, "#FF1C1C1C"),
        (c.text_primary, "#FFFFFFFF"),
        (c.text_secondary, "#C5FFFFFF"),
        (c.text_tertiary, "#87FFFFFF"),
        (c.text_disabled, "#5DFFFFFF"),
        (c.control_fill_default, "#0FFFFFFF"),
        (c.control_fill_secondary, "#15FFFFFF"),
        (c.control_fill_input_active, "#B31E1E1E"),
        (c.control_strong_fill_default, "#8BFFFFFF"),
        (c.control_solid_fill_default, "#FF454545"),
        (c.control_alt_fill_secondary, "#19000000"),
        (c.control_on_image_fill_default, "#B31C1C1C"),
        (c.control_stroke_default, "#12FFFFFF"),
        (c.control_stroke_secondary, "#18FFFFFF"),
        (c.card_stroke_default, "#19000000"),
        (c.focus_stroke_outer, "#FFFFFFFF"),
        (c.focus_stroke_inner, "#B3000000"),
        (c.card_bg_default, "#0DFFFFFF"),
        (c.layer_fill_default, "#4C3A3A3A"),
        (c.layer_on_mica_base_alt_default, "#733A3A3A"),
        (c.smoke_fill_default, "#4D000000"),
        (c.system_success, "#FF6CCB5F"),
        (c.system_caution, "#FFFCE100"),
        (c.system_critical, "#FFFF99A4"),
        (c.system_neutral, "#8BFFFFFF"),
    ];
    for (color, expected) in cases {
        assert_eq!(hex(color), expected);
    }
}

#[test]
fn light_tokens_match_winui_spec_exactly() {
    let c = WinUiTheme::light().colors;
    let cases = [
        (c.solid_bg_base, "#FFF3F3F3"),
        (c.solid_bg_base_alt, "#FFDADADA"),
        (c.solid_bg_secondary, "#FFEEEEEE"),
        (c.text_primary, "#E4000000"),
        (c.text_secondary, "#9E000000"),
        (c.text_tertiary, "#72000000"),
        (c.text_disabled, "#5C000000"),
        (c.control_fill_default, "#B3FFFFFF"),
        (c.control_fill_secondary, "#80F9F9F9"),
        (c.control_fill_input_active, "#FFFFFFFF"),
        (c.control_strong_fill_default, "#72000000"),
        (c.control_solid_fill_default, "#FFFFFFFF"),
        (c.control_alt_fill_secondary, "#06000000"),
        (c.control_on_image_fill_disabled, "#00FFFFFF"),
        (c.accent_fill_disabled, "#37000000"),
        (c.control_stroke_default, "#0F000000"),
        (c.control_stroke_secondary, "#29000000"),
        (c.control_strong_stroke_default, "#72000000"),
        (c.card_stroke_solid, "#FFEBEBEB"),
        (c.focus_stroke_outer, "#E4000000"),
        (c.focus_stroke_inner, "#B3FFFFFF"),
        (c.card_bg_default, "#B3FFFFFF"),
        (c.layer_fill_default, "#80FFFFFF"),
        (c.layer_on_mica_base_alt_transparent, "#00000000"),
        (c.system_success, "#FF0F7B0F"),
        (c.system_caution, "#FF9D5D00"),
        (c.system_critical, "#FFC42B1C"),
        (c.system_solid_neutral, "#FF8A8A8A"),
    ];
    for (color, expected) in cases {
        assert_eq!(hex(color), expected);
    }
}

#[test]
fn windows_blue_accent_ramp_is_exact() {
    let a = AccentPalette::WINDOWS_BLUE;
    let cases = [
        (a.base, "#FF0078D4"),
        (a.light1, "#FF0091F8"),
        (a.light2, "#FF4CC2FF"),
        (a.light3, "#FF99EBFF"),
        (a.dark1, "#FF0067C0"),
        (a.dark2, "#FF003E92"),
        (a.dark3, "#FF001A68"),
    ];
    for (color, expected) in cases {
        assert_eq!(hex(color), expected);
    }
}

#[test]
fn theme_uses_correct_accent_ramp_shade_per_mode() {
    let dark = WinUiTheme::dark().colors;
    let light = WinUiTheme::light().colors;
    assert_eq!(hex(dark.accent_fill_default), "#FF4CC2FF");
    assert_eq!(hex(light.accent_fill_default), "#FF0067C0");
    assert_eq!(hex(dark.accent_fill_selected_text_background), "#FF0078D4");
    assert_eq!(hex(dark.system_attention), "#FF4CC2FF");
    assert_eq!(hex(light.system_attention), "#FF0078D4");
    assert_eq!(hex(dark.text_on_accent_primary), "#FF000000");
    assert_eq!(hex(dark.text_on_accent_secondary), "#80000000");
    assert_eq!(hex(dark.text_on_accent_disabled), "#87FFFFFF");
    assert_eq!(hex(dark.text_on_accent_selected_text), "#FFFFFFFF");
    assert_eq!(hex(light.text_on_accent_primary), "#FFFFFFFF");
    assert_eq!(hex(light.text_on_accent_secondary), "#B3FFFFFF");
    assert_eq!(hex(light.text_on_accent_disabled), "#FFFFFFFF");
    assert_eq!(dark.accent_fill_secondary.a, 0.9);
    assert_eq!(dark.accent_fill_tertiary.a, 0.8);
    assert_eq!(light.accent_fill_secondary.a, 0.9);
    assert_eq!(light.accent_fill_tertiary.a, 0.8);
}

#[test]
fn custom_accent_generation_is_monotonic_and_blue_is_exact() {
    let generated = AccentPalette::from_base(argb("#FF0078D4"));
    assert_eq!(generated, AccentPalette::WINDOWS_BLUE);

    for base_hex in ["#FF0078D4", "#FF008272", "#FFE3008C", "#FFCA5010"] {
        let ramp = AccentPalette::from_base(argb(base_hex));
        let l = |c: Color| c.to_oklab()[0];
        assert!(l(ramp.dark3) < l(ramp.dark2), "{base_hex}");
        assert!(l(ramp.dark2) < l(ramp.dark1), "{base_hex}");
        assert!(l(ramp.dark1) < l(ramp.base), "{base_hex}");
        assert!(l(ramp.base) < l(ramp.light1), "{base_hex}");
        assert!(l(ramp.light1) < l(ramp.light2), "{base_hex}");
        assert!(l(ramp.light2) < l(ramp.light3), "{base_hex}");
    }
}

#[test]
fn text_on_accent_primary_is_wcag_accessible_for_custom_accents() {
    for base_hex in [
        "#FF0078D4",
        "#FFFFFF00",
        "#FFFF00FF",
        "#FF00FF00",
        "#FFFFFFFF",
        "#FF000000",
        "#FF777777",
        "#FF0063B1",
        "#FFDE682A",
    ] {
        let accent = AccentPalette::from_base(argb(base_hex));
        for mode in [ThemeMode::Light, ThemeMode::Dark] {
            let theme = WinUiTheme::new(mode, accent);
            let ratio = contrast_ratio(
                theme.colors.text_on_accent_primary.alpha(1.0),
                theme.colors.accent_fill_default.alpha(1.0),
            );
            assert!(ratio >= 4.5, "{base_hex} {mode:?} contrast {ratio}");
        }
    }
}

#[test]
fn high_contrast_schemes_have_exact_system_colors() {
    let aquatic = HighContrastScheme::Aquatic.colors();
    assert_eq!(hex(aquatic.window), "#FF202020");
    assert_eq!(hex(aquatic.window_text), "#FFFFFFFF");
    assert_eq!(hex(aquatic.highlight), "#FF8EE3F0");
    assert_eq!(hex(aquatic.highlight_text), "#FF263B50");
    assert_eq!(hex(aquatic.hotlight), "#FF75E9FC");
    assert_eq!(hex(aquatic.gray_text), "#FFA6A6A6");
    assert_eq!(hex(aquatic.button_face), "#FF202020");
    assert_eq!(hex(aquatic.button_text), "#FFFFFFFF");

    let desert = HighContrastScheme::Desert.colors();
    assert_eq!(hex(desert.window), "#FFFFFAEF");
    assert_eq!(hex(desert.button_text), "#FF202020");
    let dusk = HighContrastScheme::Dusk.colors();
    assert_eq!(hex(dusk.hotlight), "#FF70EBDE");
    let night = HighContrastScheme::NightSky.colors();
    assert_eq!(hex(night.button_text), "#FFFFEE32");
    assert_eq!(hex(night.gray_text), "#FFA6A6A6");
}

#[test]
fn high_contrast_never_leaks_xaml_red_placeholders() {
    for scheme in [
        HighContrastScheme::Aquatic,
        HighContrastScheme::Desert,
        HighContrastScheme::Dusk,
        HighContrastScheme::NightSky,
    ] {
        let colors = WinUiColors::high_contrast(scheme);
        assert_eq!(colors.all_colors().len(), WinUiColors::TOKEN_COUNT);
        for (name, color) in colors.all_colors() {
            let value = hex(color);
            assert_ne!(value, "#FFFF0000", "{scheme:?} {name}");
            assert_ne!(value, "#FFFF00FF", "{scheme:?} {name}");
        }
        assert_eq!(colors.text_primary, scheme.colors().window_text);
        assert_eq!(colors.control_fill_default, scheme.colors().button_face);
        assert_eq!(colors.focus_stroke_inner, scheme.colors().window);
        assert_eq!(colors.system_hotlight, scheme.colors().hotlight);
    }
}

#[test]
fn elevation_borders_match_generic_xaml_orientation() {
    let dark = WinUiTheme::dark();
    let light = WinUiTheme::light();

    let dark_control = control_elevation_border(dark.mode, &dark.colors);
    assert_eq!(dark_control.top, dark.colors.control_stroke_secondary);
    assert_eq!(dark_control.bottom, dark.colors.control_stroke_default);

    let light_control = control_elevation_border(light.mode, &light.colors);
    assert_eq!(light_control.top, light.colors.control_stroke_default);
    assert_eq!(light_control.bottom, light.colors.control_stroke_secondary);

    for theme in [dark, light] {
        let accent = accent_control_elevation_border(theme.mode, &theme.colors);
        assert_eq!(accent.top, theme.colors.control_stroke_on_accent_default);
        assert_eq!(
            accent.bottom,
            theme.colors.control_stroke_on_accent_secondary
        );

        let text = text_control_elevation_border(theme.mode, &theme.colors);
        assert_eq!(text.top, theme.colors.control_stroke_default);
        assert_eq!(text.bottom, theme.colors.control_strong_stroke_default);

        let focused = text_control_elevation_border_focused(theme.mode, &theme.colors);
        assert_eq!(focused.bottom, theme.colors.accent_fill_default);
    }
}

#[test]
fn elevation_depths_and_high_contrast_shadow_suppression() {
    assert_eq!(ElevationLevel::Layer.depth(), 1.0);
    assert_eq!(ElevationLevel::Control.depth(), 2.0);
    assert_eq!(ElevationLevel::ControlPressed.depth(), 1.0);
    assert_eq!(ElevationLevel::Card.depth(), 8.0);
    assert_eq!(ElevationLevel::Tooltip.depth(), 16.0);
    assert_eq!(ElevationLevel::Flyout.depth(), 32.0);
    assert_eq!(ElevationLevel::Dialog.depth(), 128.0);

    let normal = WinUiElevation::new(ThemeMode::Dark).shadow(ElevationLevel::Flyout);
    assert!(normal.directional.color.a > 0.0);
    assert_eq!(normal.directional.y, 16.0);
    assert_eq!(normal.directional.blur, 32.0);
    assert_eq!(normal.ambient.blur, 2.0);

    let light_flyout = WinUiElevation::new(ThemeMode::Light).shadow(ElevationLevel::Flyout);
    assert_eq!(light_flyout.ambient.blur, 8.0);

    let hc_dusk = WinUiTheme::high_contrast(HighContrastScheme::Dusk);
    let hc_text = text_control_elevation_border(hc_dusk.mode, &hc_dusk.colors);
    assert_eq!(hc_text.top, hc_dusk.colors.control_aa_stroke_default);
    let hc_focused = text_control_elevation_border_focused(hc_dusk.mode, &hc_dusk.colors);
    assert_eq!(
        hc_focused.bottom,
        HighContrastScheme::Dusk.colors().highlight
    );
    assert_eq!(
        WinUiMetrics::for_mode(hc_dusk.mode).text_control_focused_border_sides,
        EdgeInsets::uniform(2.0)
    );
    assert_eq!(
        WinUiMetrics::for_mode(ThemeMode::Dark).text_control_focused_border_sides,
        EdgeInsets::new(1.0, 1.0, 1.0, 2.0)
    );

    let hc = WinUiElevation::new(ThemeMode::HighContrast(HighContrastScheme::Aquatic))
        .shadow(ElevationLevel::Dialog);
    assert_eq!(hc.directional.color.a, 0.0);
    assert_eq!(hc.ambient.color.a, 0.0);
    assert_eq!(hc.directional.blur, 0.0);
}

#[test]
fn typography_ramp_is_exact() {
    let t = WinUiType::medeo();
    let cases = [
        (t.caption, 12.0, 400.0, 16.0),
        (t.body, 14.0, 400.0, 20.0),
        (t.body_strong, 14.0, 600.0, 20.0),
        (t.body_large, 18.0, 400.0, 24.0),
        (t.subtitle, 20.0, 600.0, 28.0),
        (t.title, 28.0, 600.0, 36.0),
        (t.title_large, 40.0, 600.0, 52.0),
        (t.display, 68.0, 600.0, 92.0),
        (t.mono, 13.0, 400.0, 20.0),
        (t.mono_caption, 12.0, 400.0, 16.0),
    ];
    for (style, size, weight, line_height) in cases {
        assert_eq!(style.size, size);
        assert_eq!(style.weight, weight);
        assert_eq!(style.line_height, line_height);
    }
    assert_eq!(t.body.family, Family::Sans);
    assert_eq!(t.mono.family, Family::Mono);
    assert_eq!(
        WinUiType::segoe_ui().body.family,
        Family::Named("Segoe UI Variable, Segoe UI")
    );
}

#[test]
fn radii_metrics_motion_and_materials_are_authoritative() {
    let radii = WinUiRadii::default();
    assert_eq!(radii.control, 4.0);
    assert_eq!(radii.overlay, 8.0);
    assert_eq!(radii.combo_item, 3.0);
    assert_eq!(radii.pill, 999.0);

    let metrics = WinUiMetrics::default();
    assert_eq!(metrics.button_min_height, 32.0);
    assert_eq!(
        metrics.button_padding,
        EdgeInsets::new(11.0, 5.0, 11.0, 6.0)
    );
    assert_eq!(metrics.checkbox_size, 20.0);
    assert_eq!(metrics.radio_size, 20.0);
    assert_eq!(metrics.toggle_track_width, 40.0);
    assert_eq!(metrics.toggle_track_height, 20.0);
    assert_eq!(metrics.slider_track_height, 4.0);
    assert_eq!(metrics.slider_thumb_width, 18.0);
    assert_eq!(metrics.nav_pane_open_width, 320.0);
    assert_eq!(metrics.nav_pane_compact_width, 48.0);
    assert_eq!(metrics.nav_item_min_height, 36.0);
    assert_eq!(metrics.nav_selection_pill_width, 3.0);
    assert_eq!(metrics.nav_selection_pill_height, 16.0);
    assert_eq!(metrics.titlebar_compact_height, 32.0);
    assert_eq!(metrics.titlebar_expanded_height, 48.0);
    assert_eq!(metrics.caption_button_width, 46.0);
    assert_eq!(metrics.caption_button_height, 32.0);

    assert_eq!(WinUiMotion::ULTRA_FAST_SECS, 0.083);
    assert_eq!(WinUiMotion::FAST_INVOKE_SECS, 0.167);
    assert_eq!(WinUiMotion::FAST_DISMISS_SECS, 0.167);
    assert_eq!(WinUiMotion::POINT_TO_POINT_SECS, 0.167);
    assert_eq!(WinUiMotion::CONTROL_NORMAL_SECS, 0.250);
    assert_eq!(WinUiMotion::toggle_switch().duration, 0.083);
    assert_eq!(WinUiMotion::flyout_enter().bounce, 0.0);

    let theme = WinUiTheme::dark();
    let acrylic = BackdropMaterial::Acrylic.spec(theme.mode, &theme.colors);
    assert_eq!(hex(acrylic.tint_color), "#FF202020");
    assert_eq!(acrylic.tint_opacity, 0.5);
    assert_eq!(hex(acrylic.fallback_color), "#FF1C1C1C");
    let thin = BackdropMaterial::AcrylicThin.spec(theme.mode, &theme.colors);
    assert_eq!(thin.tint_opacity, 0.15);
    let mica = BackdropMaterial::Mica.spec(theme.mode, &theme.colors);
    assert_eq!(mica.tint_opacity, 0.8);
}

#[test]
fn compatibility_api_remains_available() {
    assert_eq!(spacing::SM, 8.0);
    assert_eq!(radii::CONTROL, 4.0);
    assert_eq!(typography::TITLE, 28.0);
    assert_eq!(type_sizes::BODY, 14.0);
    assert_eq!(accent(), color(hex::ACCENT));
    let dark = ThemeTokens::dark();
    let light = ThemeTokens::light();
    assert_eq!(hex(dark.accent), "#FF4CC2FF");
    assert_eq!(hex(light.accent), "#FF0067C0");

    assert_eq!(hex(color(hex::CARD_STROKE)), hex(dark.card_stroke));
    assert_eq!(hex(color(hex::CONTROL_STROKE)), hex(dark.control_stroke));
    assert_eq!(hex(color(hex::SUBTLE_FILL)), hex(dark.subtle_fill));
}
