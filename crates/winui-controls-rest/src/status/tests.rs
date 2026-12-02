use rune::{Color, Cx, El, ElementInfo, Env, Runtime, col, el, text};
use winui_icons::FluentIcon;
use winui_tokens::{AccentPalette, HighContrastScheme, ThemeMode, WinUiTheme};

use super::info_bar::severity_badge_colors;
use super::person_picture::{PERSON_PICTURE_BADGE_BORDER_WIDTH, PERSON_PICTURE_BADGE_OUTSET};
use super::progress::{
    INDETERMINATE_CYCLE_SECONDS, INDETERMINATE_FIRST_PULSE_SECONDS,
    INDETERMINATE_SECOND_PULSE_DELAY_SECONDS, progress_track_color, progressbar_track_opacity,
    pulse_positions, state_color,
};
use super::*;
use winui_controls_core::Severity;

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

fn assert_near(actual: f32, expected: f32, label: &str) {
    assert!(
        (actual - expected).abs() < 0.02,
        "{label}: {actual} != {expected}"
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
                .child(
                    InfoBadge::new("badge-dot-medium")
                        .compact(false)
                        .build(&theme),
                )
                .child(InfoBadge::value("badge-value", 10).build(&theme))
                .child(
                    InfoBadge::value("badge-value-informational", 4)
                        .style(InfoBadgeStyle::Informational)
                        .build(&theme),
                )
                .child(
                    InfoBadge::value("badge-value-caution", 5)
                        .style(InfoBadgeStyle::Caution)
                        .build(&theme),
                )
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
        assert_size(rect(&rt, "info-informational-close"), 38.0, 38.0);
        assert_size(rect(&rt, "info-informational-close-icon"), 16.0, 16.0);
        assert_size(rect(&rt, "badge-dot"), 4.0, 4.0);
        assert_size(rect(&rt, "badge-dot-compact"), 4.0, 4.0);
        assert_size(rect(&rt, "badge-dot-medium"), 6.0, 6.0);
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
        assert_size(rect(&rt, "progress-indeterminate-pulse-a"), 80.0, 3.0);
        assert_size(rect(&rt, "progress-indeterminate-pulse-b"), 120.0, 3.0);
        assert_size(rect(&rt, "ring-determinate"), 32.0, 32.0);
        assert_size(rect(&rt, "ring-indeterminate"), 32.0, 32.0);
        assert_size(rect(&rt, "person-initials"), 72.0, 72.0);
        assert_size(rect(&rt, "person-initials-circle"), 72.0, 72.0);
        assert_size(rect(&rt, "person-explicit-badge"), 24.0, 24.0);
        assert_size(rect(&rt, "person-fallback"), 48.0, 48.0);
        assert_size(rect(&rt, "person-fallback-badge"), 16.0, 16.0);

        let informational = element(&rt, "info-informational");
        assert_eq!(informational.role, "status");
        assert_color_close(
            element(&rt, "info-informational-surface").fill,
            theme.colors.system_attention_bg,
        );
        assert_color_close(
            informational.border_color.unwrap_or(Color::TRANSPARENT),
            theme.colors.card_stroke_default,
        );
        assert_eq!(element(&rt, "info-error").role, "alert");
        assert_color_close(
            element(&rt, "info-success-surface").fill,
            theme.colors.system_success_bg,
        );
        assert_color_close(
            element(&rt, "info-warning-surface").fill,
            theme.colors.system_caution_bg,
        );
        assert_color_close(
            element(&rt, "info-error-surface").fill,
            theme.colors.system_critical_bg,
        );
        let close = element(&rt, "info-informational-close");
        assert_eq!(close.role, "button");
        assert!(close.focusable);

        let bar_rect = rect(&rt, "info-informational");
        let content_rect = rect(&rt, "info-informational-content");
        let severity_icon_rect = rect(&rt, "info-informational-severity-icon");
        let text_panel_rect = rect(&rt, "info-informational-text-panel");
        let close_rect = rect(&rt, "info-informational-close");
        assert_near(
            severity_icon_rect[0],
            bar_rect[0] + 17.0,
            "InfoBar left padding",
        );
        assert_near(
            text_panel_rect[0],
            severity_icon_rect[0] + severity_icon_rect[2] + 14.0,
            "InfoBar icon right margin",
        );
        assert_near(
            close_rect[0] - (content_rect[0] + content_rect[2]),
            16.0,
            "InfoBar panel right margin",
        );
        assert_near(
            close_rect[0] + close_rect[2],
            bar_rect[0] + bar_rect[2] - 1.0,
            "InfoBar close trailing edge",
        );
        let title_rect = rect(&rt, "info-informational-title");
        let message_rect = rect(&rt, "info-informational-message");
        assert_near(
            message_rect[0] - (title_rect[0] + title_rect[2]),
            12.0,
            "InfoBar horizontal title-to-message spacing",
        );

        let (_, expected_badge_inner) = severity_badge_colors(&theme, Severity::Informational);
        if let ThemeMode::HighContrast(scheme) = theme.mode {
            let hc = scheme.colors();
            assert_color_close(expected_badge_inner, hc.highlight_text);
            assert_color_close(
                severity_badge_colors(&theme, Severity::Error).0,
                hc.highlight,
            );
        } else {
            assert_color_close(expected_badge_inner, theme.colors.text_inverse);
        }

        let (expected_attention_fill, expected_neutral_fill, expected_badge_foreground) =
            if let ThemeMode::HighContrast(scheme) = theme.mode {
                let hc = scheme.colors();
                (hc.highlight, hc.highlight, hc.highlight_text)
            } else {
                (
                    theme.colors.accent_fill_default,
                    theme.colors.system_solid_neutral,
                    theme.colors.text_on_accent_primary,
                )
            };
        assert_color_close(element(&rt, "badge-dot").fill, expected_attention_fill);
        assert_color_close(
            element(&rt, "badge-value-informational").fill,
            expected_neutral_fill,
        );
        assert_color_close(
            element(&rt, "badge-value-value-text")
                .text_color
                .unwrap_or(Color::TRANSPARENT),
            expected_badge_foreground,
        );
        let caution_text = element(&rt, "badge-value-caution-value-text")
            .text_color
            .unwrap_or(Color::TRANSPARENT);
        if theme.mode.is_high_contrast() {
            assert_color_close(caution_text, expected_badge_foreground);
        } else if theme.mode.is_dark() {
            assert_color_close(caution_text, Color::BLACK);
        } else {
            assert_color_close(caution_text, Color::WHITE);
        }
        assert_eq!(
            element(&rt, "badge-value").label.as_deref(),
            Some("10 notifications")
        );
        assert_eq!(
            element(&rt, "badge-value-cap").label.as_deref(),
            Some("99+ notifications")
        );
        let value_style = element(&rt, "badge-value-value-text")
            .text_style
            .expect("badge value typography");
        assert_eq!(value_style.size, 11.0);
        assert_eq!(value_style.weight, 400.0);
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
        let person_rect = rect(&rt, "person-explicit");
        let person_badge_rect = rect(&rt, "person-explicit-badge");
        assert_near(
            person_badge_rect[1],
            person_rect[1] - PERSON_PICTURE_BADGE_OUTSET,
            "PersonPicture badge top offset",
        );
        assert_near(
            (person_badge_rect[0] + person_badge_rect[2]) - (person_rect[0] + person_rect[2]),
            PERSON_PICTURE_BADGE_OUTSET,
            "PersonPicture badge right offset",
        );
        assert_eq!(PERSON_PICTURE_BADGE_OUTSET, 4.0);
        assert_eq!(PERSON_PICTURE_BADGE_BORDER_WIDTH, 2.0);
        assert_color_close(
            element(&rt, "person-explicit-badge")
                .border_color
                .unwrap_or(Color::TRANSPARENT),
            theme.colors.surface_stroke_default,
        );
    }
}

fn wrapped_info_bar_view(_: &(), _: &mut Cx<()>) -> El {
    let theme = WinUiTheme::light();
    col().child(
        InfoBar::<()>::new("wrapped-info", Severity::Informational)
            .title("Informational")
            .message("A status message")
            .width(240.0)
            .build(&theme),
    )
}

#[test]
fn infobar_wrapped_title_and_message_use_four_point_vertical_spacing() {
    let mut rt = Runtime::new(
        (),
        wrapped_info_bar_view,
        (260.0, 120.0),
        Env::new(false, 1.0),
    );
    rt.frame(0.0);

    let title_rect = rect(&rt, "wrapped-info-title");
    let message_rect = rect(&rt, "wrapped-info-message");
    assert_near(
        message_rect[1] - (title_rect[1] + title_rect[3]),
        4.0,
        "InfoBar wrapped vertical spacing",
    );
    assert_near(
        message_rect[0],
        title_rect[0],
        "InfoBar wrapped text alignment",
    );
}

#[test]
fn progressbar_indeterminate_hides_track_and_uses_winui_cycle_timing() {
    assert_eq!(INDETERMINATE_CYCLE_SECONDS, 2.0);
    assert_eq!(INDETERMINATE_FIRST_PULSE_SECONDS, 1.5);
    assert_eq!(INDETERMINATE_SECOND_PULSE_DELAY_SECONDS, 0.75);
    assert_eq!(progressbar_track_opacity(ProgressState::Indeterminate), 0.0);
    assert_eq!(
        progressbar_track_opacity(ProgressState::Determinate(0.5)),
        1.0
    );
    assert_eq!(progressbar_track_opacity(ProgressState::Paused(0.5)), 1.0);
    assert_eq!(progressbar_track_opacity(ProgressState::Error(0.5)), 1.0);

    // WinUI's template settings: pulse A is 40% of the track translating
    // -100%..+300% of its own width (-0.4..+1.2 track fractions); pulse B is
    // 60% translating -150%..+166% (-0.9..+0.996 track fractions).
    let (first_start, second_start) = pulse_positions(0.0);
    assert_eq!(first_start, -0.4);
    assert_near(second_start, -0.9, "second pulse start");

    // At 0.75 s the first pulse is halfway through its eased 1.5 s travel,
    // while the second pulse is still waiting at its offscreen start.
    let (first_mid, second_waiting) = pulse_positions(0.375);
    assert_near(first_mid, 0.4, "first pulse midpoint");
    assert_near(second_waiting, -0.9, "second pulse waiting");

    // At 1.5 s the first pulse has reached the end and holds there; the second
    // is partway through its own eased sweep. Both finish together at 2.0 s.
    let (first_end, second_moving) = pulse_positions(0.75);
    assert_near(first_end, 1.2, "first pulse end");
    assert!(second_moving > -0.9 && second_moving < 1.0);
    let (first_done, second_done) = pulse_positions(1.0);
    assert_near(first_done, 1.2, "first pulse cycle end");
    assert_near(second_done, 0.996, "second pulse cycle end");
}

#[test]
fn progressring_defaults_to_four_point_stroke_and_allows_override() {
    assert_eq!(
        ProgressRing::determinate("ring", 0.5).resolved_stroke_width(),
        4.0
    );
    assert_eq!(
        ProgressRing::determinate("ring", 0.5)
            .stroke_width(2.5)
            .resolved_stroke_width(),
        2.5
    );
}

#[test]
fn progress_high_contrast_uses_highlight_button_text_and_gray_text() {
    for scheme in [
        HighContrastScheme::Aquatic,
        HighContrastScheme::Desert,
        HighContrastScheme::Dusk,
        HighContrastScheme::NightSky,
    ] {
        let theme = WinUiTheme::high_contrast(scheme);
        let colors = scheme.colors();
        for state in [
            ProgressState::Determinate(0.5),
            ProgressState::Indeterminate,
            ProgressState::Error(0.5),
        ] {
            assert_eq!(
                state_color(&theme, state),
                colors.highlight,
                "{scheme:?} active {state:?}"
            );
        }
        assert_eq!(
            state_color(&theme, ProgressState::Paused(0.5)),
            colors.gray_text,
            "{scheme:?} paused"
        );
        assert_eq!(
            progress_track_color(&theme),
            colors.button_text,
            "{scheme:?} track"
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
fn infobadge_high_contrast_uses_highlight_fill_and_highlight_text_foreground() {
    for scheme in [
        HighContrastScheme::Aquatic,
        HighContrastScheme::Desert,
        HighContrastScheme::Dusk,
        HighContrastScheme::NightSky,
    ] {
        let theme = WinUiTheme::high_contrast(scheme);
        let colors = scheme.colors();
        assert_eq!(InfoBadge::new("dot").fill(&theme), colors.highlight);
        assert_eq!(
            InfoBadge::icon("icon", FluentIcon::Info).foreground(&theme),
            colors.highlight_text
        );
        for style in [
            InfoBadgeStyle::Attention,
            InfoBadgeStyle::Informational,
            InfoBadgeStyle::Success,
            InfoBadgeStyle::Caution,
            InfoBadgeStyle::Critical,
        ] {
            let badge = InfoBadge::value("value", 7).style(style);
            assert_eq!(badge.fill(&theme), colors.highlight, "{scheme:?} {style:?}");
            assert_eq!(
                badge.foreground(&theme),
                colors.highlight_text,
                "{scheme:?} {style:?}"
            );
        }
    }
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
