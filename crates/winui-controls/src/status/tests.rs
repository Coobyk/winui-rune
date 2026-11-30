use rune::{Color, Cx, El, ElementInfo, Env, Runtime, col, el, text};
use winui_icons::FluentIcon;
use winui_tokens::{AccentPalette, HighContrastScheme, WinUiTheme};

use super::*;
use crate::Severity;

fn rect<S>(rt: &Runtime<S>, key: &str) -> [f32; 4] {
    rt.presented(key)
        .unwrap_or_else(|| panic!("missing {key}"))
        .0
}

fn assert_size(actual: [f32; 4], w: f32, h: f32) {
    assert!(
        (actual[2] - w).abs() < 0.02 && (actual[3] - h).abs() < 0.02,
        "size {actual:?} != {w}x{h}"
    );
}

fn assert_min_size(actual: [f32; 4], w: f32, h: f32) {
    assert!(
        actual[2] + 0.02 >= w && actual[3] + 0.02 >= h,
        "size {actual:?} smaller than {w}x{h}"
    );
}

fn element<S>(rt: &Runtime<S>, key: &str) -> ElementInfo {
    rt.elements()
        .into_iter()
        .find(|element| element.key.as_deref() == Some(key))
        .unwrap_or_else(|| panic!("missing element {key}"))
}

fn assert_color_close(actual: Color, expected: Color) {
    for (actual, expected, channel) in [
        (actual.r, expected.r, "r"),
        (actual.g, expected.g, "g"),
        (actual.b, expected.b, "b"),
        (actual.a, expected.a, "a"),
    ] {
        assert!(
            (actual - expected).abs() < 0.015,
            "channel {channel}: {actual:?} != {expected:?}"
        );
    }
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
            InfoBar::<ThemeCase>::new("info-informational", Severity::Informational)
                .title("Informational")
                .message("A status message")
                .closable(true)
                .build(&theme),
        )
        .child(
            InfoBar::<ThemeCase>::new("info-success", Severity::Success)
                .title("Success")
                .message("Saved successfully")
                .closable(false)
                .build(&theme),
        )
        .child(
            InfoBar::<ThemeCase>::new("info-warning", Severity::Warning)
                .title("Warning")
                .message("Check this setting")
                .action(
                    el().key("warning-action")
                        .size(96.0, 24.0)
                        .center()
                        .radius(2.0)
                        .fill(theme.colors.control_fill_default)
                        .child(text("Action").color(theme.colors.text_primary)),
                )
                .build(&theme),
        )
        .child(
            InfoBar::<ThemeCase>::new("info-error", Severity::Error)
                .title("Error")
                .message("Something failed")
                .build(&theme),
        )
        .child(
            col()
                .key("badges")
                .size(160.0, 80.0)
                .child(InfoBadge::new("badge-dot").build(&theme))
                .child(
                    InfoBadge::new("badge-dot-compact")
                        .compact(true)
                        .build(&theme),
                )
                .child(InfoBadge::value("badge-value", 10).build(&theme))
                .child(InfoBadge::value("badge-value-cap", 128).build(&theme))
                .child(
                    InfoBadge::icon("badge-icon", FluentIcon::Info)
                        .style(InfoBadgeStyle::Critical)
                        .build(&theme),
                ),
        )
        .child(
            ProgressBar::determinate("progress-determinate", 0.64)
                .width(200.0)
                .build(&theme),
        )
        .child(
            ProgressBar::indeterminate("progress-indeterminate")
                .width(200.0)
                .build(&theme),
        )
        .child(
            ProgressBar::indeterminate("progress-indeterminate-static")
                .width(200.0)
                .phase(0.25)
                .build(&theme),
        )
        .child(
            ProgressBar::paused("progress-paused", 0.5)
                .width(200.0)
                .build(&theme),
        )
        .child(
            ProgressBar::error("progress-error", 0.5)
                .width(200.0)
                .build(&theme),
        )
        .child(ProgressRing::determinate("ring-determinate", 0.64).build(&theme))
        .child(
            ProgressRing::indeterminate("ring-indeterminate")
                .phase(0.3)
                .build(&theme),
        )
        .child(
            PersonPicture::new("person-initials")
                .display_name("Ada King")
                .size(72.0)
                .build(&theme),
        )
        .child(
            PersonPicture::new("person-explicit")
                .initials("AK")
                .size(72.0)
                .badge_number(3)
                .build(&theme),
        )
        .child(
            PersonPicture::new("person-fallback")
                .size(48.0)
                .badge_glyph(FluentIcon::Completed)
                .build(&theme),
        )
}

#[test]
fn status_controls_have_winui_geometry_across_light_dark_custom_accent_and_high_contrast() {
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
            (420.0, 1050.0),
            Env::new(theme.mode.is_dark(), 1.0),
        );
        rt.frame(0.0);

        for key in [
            "info-informational",
            "info-success",
            "info-warning",
            "info-error",
        ] {
            assert_min_size(rect(&rt, key), 400.0, 48.0);
        }
        assert_size(rect(&rt, "info-informational-close"), 32.0, 32.0);
        assert_size(rect(&rt, "badge-dot"), 10.0, 10.0);
        assert_size(rect(&rt, "badge-dot-compact"), 6.0, 6.0);
        assert_min_size(rect(&rt, "badge-value"), 16.0, 16.0);
        assert_min_size(rect(&rt, "badge-value-cap"), 16.0, 16.0);
        assert_size(rect(&rt, "badge-icon"), 16.0, 16.0);
        assert_size(rect(&rt, "badge-icon-icon"), 10.0, 10.0);

        for key in [
            "progress-determinate",
            "progress-indeterminate",
            "progress-indeterminate-static",
            "progress-paused",
            "progress-error",
        ] {
            assert_size(rect(&rt, key), 200.0, 3.0);
        }
        assert_size(rect(&rt, "progress-indeterminate-pulse-a"), 70.0, 3.0);
        assert_size(rect(&rt, "progress-indeterminate-pulse-b"), 70.0, 3.0);
        assert_size(rect(&rt, "ring-determinate"), 32.0, 32.0);
        assert_size(rect(&rt, "ring-indeterminate"), 32.0, 32.0);
        assert_size(rect(&rt, "person-initials"), 72.0, 72.0);
        assert_size(rect(&rt, "person-initials-circle"), 72.0, 72.0);
        assert_size(rect(&rt, "person-explicit-badge"), 24.0, 24.0);
        assert_size(rect(&rt, "person-fallback"), 48.0, 48.0);
        assert_size(rect(&rt, "person-fallback-badge"), 16.0, 16.0);

        let informational = element(&rt, "info-informational");
        assert_eq!(informational.role, "status");
        assert_color_close(informational.fill, theme.colors.system_attention_bg);
        assert_color_close(
            informational.border_color.unwrap_or(Color::TRANSPARENT),
            theme.colors.card_stroke_default,
        );
        assert_eq!(element(&rt, "info-error").role, "alert");
        assert_color_close(
            element(&rt, "info-success").fill,
            theme.colors.system_success_bg,
        );
        assert_color_close(
            element(&rt, "info-warning").fill,
            theme.colors.system_caution_bg,
        );
        assert_color_close(
            element(&rt, "info-error").fill,
            theme.colors.system_critical_bg,
        );
        let close = element(&rt, "info-informational-close");
        assert_eq!(close.role, "button");
        assert!(close.focusable);

        assert_color_close(
            element(&rt, "badge-dot").fill,
            theme.colors.accent_fill_default,
        );
        assert_eq!(
            element(&rt, "badge-value").label.as_deref(),
            Some("10 notifications")
        );
        assert_eq!(
            element(&rt, "badge-value-cap").label.as_deref(),
            Some("99+ notifications")
        );
        assert_eq!(element(&rt, "progress-determinate").role, "progressbar");
        assert_eq!(element(&rt, "ring-determinate").role, "progressbar");
        assert_eq!(element(&rt, "person-initials").role, "image");
        assert_eq!(
            element(&rt, "person-initials").label.as_deref(),
            Some("Ada King")
        );
        assert_color_close(
            element(&rt, "person-initials-circle").fill,
            theme.colors.control_alt_fill_quarternary,
        );
    }
}

#[test]
fn initials_are_explicit_or_derived_from_display_names() {
    assert_eq!(initials_from_display_name("Ada King"), "AK");
    assert_eq!(initials_from_display_name("alex kim"), "AK");
    assert_eq!(initials_from_display_name("Cher"), "C");
    assert_eq!(initials_from_display_name("  "), "");
}

#[derive(Default)]
struct CloseState {
    closed: bool,
    open: bool,
}

fn close_view(s: &CloseState, _: &mut Cx<CloseState>) -> El {
    let theme = WinUiTheme::dark();
    col().child(
        InfoBar::<CloseState>::new("closable-info", Severity::Success)
            .title("Closable")
            .message("Close me")
            .is_open(s.open)
            .on_close(|s: &mut CloseState| {
                s.closed = true;
                s.open = false;
            })
            .build(&theme),
    )
}

#[test]
fn infobar_close_button_invokes_controlled_close_callback() {
    let mut rt = Runtime::new(
        CloseState {
            closed: false,
            open: true,
        },
        close_view,
        (320.0, 90.0),
        Env::new(true, 1.0),
    );
    rt.frame(0.0);
    click(&mut rt, "closable-info-close");
    assert!(rt.state.closed);
    assert!(!rt.state.open);
}

#[test]
fn closed_infobar_collapses_to_zero_height() {
    let mut rt = Runtime::new(
        CloseState {
            closed: false,
            open: false,
        },
        close_view,
        (320.0, 90.0),
        Env::new(true, 1.0),
    );
    rt.frame(0.0);
    assert_size(rect(&rt, "closable-info"), 320.0, 0.0);
}

#[test]
fn badge_number_caps_at_99_plus() {
    assert_eq!(InfoBadge::value("cap", 120).value_text(), "99+");
    assert_eq!(InfoBadge::value("ten", 10).value_text(), "10");
    assert_eq!(
        InfoBadge::value("custom", 8).max_value(5).value_text(),
        "5+"
    );
}

#[test]
fn person_picture_accepts_custom_picture_content() {
    fn view(_: &(), _: &mut Cx<()>) -> El {
        let theme = WinUiTheme::light();
        col().child(
            PersonPicture::new("picture")
                .size(64.0)
                .profile_picture(
                    el().key("picture-content")
                        .size(64.0, 64.0)
                        .fill(Color::WHITE),
                )
                .badge_text("!")
                .build(&theme),
        )
    }
    let mut rt = Runtime::new((), view, (100.0, 100.0), Env::new(false, 1.0));
    rt.frame(0.0);
    assert_size(rect(&rt, "picture"), 64.0, 64.0);
    assert_size(rect(&rt, "picture-badge"), 21.333332, 21.333332);
}
