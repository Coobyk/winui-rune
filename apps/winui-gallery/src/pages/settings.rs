use winui_rune::controls::{basic_input as bi, layout as ly};
use winui_rune::prelude::*;
use winui_rune::rune::{El, col, el, row, text};

use crate::state::{Page, State, accent_name, backdrop_name, chrome_name, font_name, theme_name};

use super::{caption, section_card, strong};

fn icon(i: FluentIcon) -> IconSource {
    IconSource::Fluent(i)
}
fn option_button(
    key: &'static str,
    label: &'static str,
    active: bool,
    _theme: &WinUiTheme,
) -> bi::Button<State> {
    let mut b = bi::Button::<State>::new(key, label).width(128.0);
    if active {
        b = b.variant(bi::ButtonVariant::Accent);
    }
    b
}
fn swatch(theme: &WinUiTheme, accent: AccentPalette, active: bool) -> El {
    el().key(format!("accent-{}", accent_name(accent)))
        .role("button")
        .label(accent_name(accent))
        .focusable(true)
        .hit()
        .size(34.0, 34.0)
        .radius(17.0)
        .fill(accent.base)
        .border(
            if active { 3.0 } else { 1.0 },
            if active {
                theme.colors.text_primary
            } else {
                theme.colors.control_stroke_default
            },
        )
        .cursor(winui_rune::rune::Cursor::Pointer)
        .on_press(move |s: &mut State| {
            s.accent = accent;
            s.settings.custom_accent = bi::ColorPickerState::from_color(accent.base);
        })
}
fn code(theme: &WinUiTheme, key: &'static str, content: &'static str) -> El {
    col()
        .key(key)
        .w_full()
        .padding(14.0)
        .gap(8.0)
        .radius(7.0)
        .fill(theme.colors.control_fill_default)
        .border(1.0, theme.colors.control_stroke_default)
        .child(caption(
            theme,
            match theme.fonts {
                FontPreference::Medeo => "Medeo Mono",
                FontPreference::SegoeUi => "System mono",
            },
        ))
        .child(
            text(content)
                .font(theme.typeface().mono)
                .color(theme.colors.text_primary)
                .wrap(),
        )
}

pub fn page(state: &State, theme: &WinUiTheme) -> El {
    let theme_buttons = row().gap(8.0).children(vec![
        option_button(
            "theme-light",
            "Light",
            state.effective_theme_mode() == ThemeMode::Light,
            theme,
        )
        .on_press(|s: &mut State| s.set_theme(ThemeMode::Light))
        .build(theme),
        option_button(
            "theme-dark",
            "Dark",
            state.effective_theme_mode() == ThemeMode::Dark,
            theme,
        )
        .on_press(|s: &mut State| s.set_theme(ThemeMode::Dark))
        .build(theme),
        option_button(
            "theme-aquatic",
            "Aquatic",
            state.effective_theme_mode() == ThemeMode::HighContrast(HighContrastScheme::Aquatic),
            theme,
        )
        .on_press(|s: &mut State| s.set_theme(ThemeMode::HighContrast(HighContrastScheme::Aquatic)))
        .build(theme),
        option_button(
            "theme-desert",
            "Desert",
            state.effective_theme_mode() == ThemeMode::HighContrast(HighContrastScheme::Desert),
            theme,
        )
        .on_press(|s: &mut State| s.set_theme(ThemeMode::HighContrast(HighContrastScheme::Desert)))
        .build(theme),
        option_button(
            "theme-dusk",
            "Dusk",
            state.effective_theme_mode() == ThemeMode::HighContrast(HighContrastScheme::Dusk),
            theme,
        )
        .on_press(|s: &mut State| s.set_theme(ThemeMode::HighContrast(HighContrastScheme::Dusk)))
        .build(theme),
        option_button(
            "theme-night",
            "Night Sky",
            state.effective_theme_mode() == ThemeMode::HighContrast(HighContrastScheme::NightSky),
            theme,
        )
        .on_press(|s: &mut State| {
            s.set_theme(ThemeMode::HighContrast(HighContrastScheme::NightSky))
        })
        .build(theme),
    ]);

    let accents = row()
        .gap(10.0)
        .center_y()
        .children(
            [
                AccentPalette::WINDOWS_BLUE,
                AccentPalette::TEAL,
                AccentPalette::PURPLE,
                AccentPalette::ROSE,
                AccentPalette::ORANGE,
                AccentPalette::GREEN,
            ]
            .into_iter()
            .map(|accent| swatch(theme, accent, state.accent == accent))
            .collect::<Vec<_>>(),
        )
        .child(
            col().gap(6.0).child(
                bi::ColorPicker::<State>::new(
                    "settings-custom-accent",
                    state.settings.custom_accent,
                )
                .spectrum_size(150.0)
                .alpha_slider(false)
                .on_change(|s: &mut State, color| {
                    if s.settings.custom_accent != color {
                        s.settings.custom_accent = color;
                        s.accent = AccentPalette::from_base(color.to_color().alpha(1.0));
                    }
                })
                .build(theme),
            ),
        );

    let materials = row().gap(8.0).children(
        [
            BackdropMaterial::Mica,
            BackdropMaterial::MicaAlt,
            BackdropMaterial::Acrylic,
            BackdropMaterial::AcrylicThin,
            BackdropMaterial::Solid,
        ]
        .into_iter()
        .map(|material| {
            let active = state.backdrop == material;
            let key = match material {
                BackdropMaterial::Mica => "backdrop-mica",
                BackdropMaterial::MicaAlt => "backdrop-mica-alt",
                BackdropMaterial::Acrylic => "backdrop-acrylic",
                BackdropMaterial::AcrylicThin => "backdrop-acrylic-thin",
                BackdropMaterial::Solid => "backdrop-solid",
            };
            option_button(key, backdrop_name(material), active, theme)
                .on_press(move |s: &mut State| s.backdrop = material)
                .build(theme)
        })
        .collect::<Vec<_>>(),
    );

    let chrome_font = row().gap(18.0).children(vec![
        col()
            .gap(8.0)
            .child(strong(theme, "Window chrome"))
            .child(row().gap(8.0).children(vec![
                option_button(
                    "chrome-win11",
                    "Windows 11",
                    state.chrome_style == ChromeStyle::Windows11,
                    theme,
                )
                .on_press(|s: &mut State| s.chrome_style = ChromeStyle::Windows11)
                .build(theme),
                option_button(
                    "chrome-native",
                    "Host Native",
                    state.chrome_style == ChromeStyle::HostNative,
                    theme,
                )
                .on_press(|s: &mut State| s.chrome_style = ChromeStyle::HostNative)
                .build(theme),
            ])),
        col()
            .gap(8.0)
            .child(strong(theme, "Font preference"))
            .child(row().gap(8.0).children(vec![
                    option_button(
                        "font-medeo",
                        "Medeo Sans/Mono",
                        state.font_preference == FontPreference::Medeo,
                        theme,
                    )
                    .on_press(|s: &mut State| s.font_preference = FontPreference::Medeo)
                    .build(theme),
                    option_button(
                        "font-segoe",
                        "Segoe UI Variable",
                        state.font_preference == FontPreference::SegoeUi,
                        theme,
                    )
                    .on_press(|s: &mut State| s.font_preference = FontPreference::SegoeUi)
                    .build(theme),
                ])),
    ]);

    let personalization = col()
        .gap(12.0)
        .child(
            ly::SettingsCard::<State>::new("settings-theme-card", "App theme")
                .description(format!(
                    "Current: {}",
                    theme_name(state.effective_theme_mode())
                ))
                .leading_icon(icon(FluentIcon::Color))
                .trailing(theme_buttons)
                .build(theme),
        )
        .child(
            ly::SettingsExpander::<State>::new("settings-accent-expander", "Accent color")
                .description(format!(
                    "Dynamic seven-color accent ramp • Current: {}",
                    accent_name(state.accent)
                ))
                .leading_icon(icon(FluentIcon::Color))
                .expanded(true)
                .item(col().padding(12.0).child(accents))
                .build(theme),
        )
        .child(
            ly::SettingsCard::<State>::new("settings-backdrop-card", "Window backdrop")
                .description(format!(
                    "Current material: {}",
                    backdrop_name(state.backdrop)
                ))
                .leading_icon(icon(FluentIcon::Contrast))
                .trailing(materials)
                .build(theme),
        )
        .child(
            ly::SettingsExpander::<State>::new(
                "settings-window-expander",
                "Window chrome and fonts",
            )
            .description(format!(
                "{} • {}",
                chrome_name(state.chrome_style),
                font_name(state.font_preference)
            ))
            .leading_icon(icon(FluentIcon::Font))
            .expanded(true)
            .item(col().padding(12.0).child(chrome_font))
            .build(theme),
        );

    let snippets = col()
        .gap(12.0)
        .child(code(theme, "settings-snippet-theme", "let theme = WinUiTheme::dark()\n    .with_accent(AccentPalette::TEAL)\n    .with_backdrop(BackdropMaterial::Mica);"))
        .child(code(theme, "settings-snippet-app", "AppSpec::new(\"WinUI 3 Gallery\")\n    .scenes(&[(\"gallery\", gallery_scene)])\n    .fonts(winui_rune::fonts::MEDEO_FONTS);"));

    super::page_shell(
        state,
        Page::Settings,
        vec![
            section_card(
                theme,
                "settings-personalization-card",
                "Personalization",
                personalization,
            ),
            section_card(theme, "settings-snippets-card", "Code snippets", snippets),
        ],
    )
}
