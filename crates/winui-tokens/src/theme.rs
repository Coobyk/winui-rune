//! WinUI theme modes, high-contrast system palettes, and the semantic color tokens.

use rune::Color;

use crate::accent::AccentPalette;
use crate::color::{argb, opacity, rgb8};

/// The visual theme mode represented by a [`WinUiTheme`].
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum ThemeMode {
    Light,
    Dark,
    HighContrast(HighContrastScheme),
}

impl ThemeMode {
    pub const fn is_dark(self) -> bool {
        match self {
            ThemeMode::Dark => true,
            ThemeMode::Light => false,
            ThemeMode::HighContrast(scheme) => scheme.is_dark(),
        }
    }

    pub const fn is_high_contrast(self) -> bool {
        matches!(self, ThemeMode::HighContrast(_))
    }
}

/// Windows 11's four built-in high-contrast themes.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum HighContrastScheme {
    Aquatic,
    Desert,
    Dusk,
    NightSky,
}

impl HighContrastScheme {
    pub const fn is_dark(self) -> bool {
        match self {
            HighContrastScheme::Desert => false,
            HighContrastScheme::Aquatic
            | HighContrastScheme::Dusk
            | HighContrastScheme::NightSky => true,
        }
    }

    pub const fn colors(self) -> HighContrastColors {
        match self {
            HighContrastScheme::Aquatic => HighContrastColors {
                window: rgb8(0x20, 0x20, 0x20),
                window_text: rgb8(0xFF, 0xFF, 0xFF),
                highlight: rgb8(0x8E, 0xE3, 0xF0),
                highlight_text: rgb8(0x26, 0x3B, 0x50),
                hotlight: rgb8(0x75, 0xE9, 0xFC),
                gray_text: rgb8(0xA6, 0xA6, 0xA6),
                button_face: rgb8(0x20, 0x20, 0x20),
                button_text: rgb8(0xFF, 0xFF, 0xFF),
            },
            HighContrastScheme::Desert => HighContrastColors {
                window: rgb8(0xFF, 0xFA, 0xEF),
                window_text: rgb8(0x3D, 0x3D, 0x3D),
                highlight: rgb8(0x90, 0x39, 0x09),
                highlight_text: rgb8(0xFF, 0xF5, 0xE3),
                hotlight: rgb8(0x1C, 0x5E, 0x75),
                gray_text: rgb8(0x67, 0x67, 0x67),
                button_face: rgb8(0xFF, 0xFA, 0xEF),
                button_text: rgb8(0x20, 0x20, 0x20),
            },
            HighContrastScheme::Dusk => HighContrastColors {
                window: rgb8(0x2D, 0x32, 0x36),
                window_text: rgb8(0xFF, 0xFF, 0xFF),
                highlight: rgb8(0xA1, 0xBF, 0xDE),
                highlight_text: rgb8(0x21, 0x2D, 0x3B),
                hotlight: rgb8(0x70, 0xEB, 0xDE),
                gray_text: rgb8(0xA6, 0xA6, 0xA6),
                button_face: rgb8(0x2D, 0x32, 0x36),
                button_text: rgb8(0xB6, 0xF6, 0xF0),
            },
            HighContrastScheme::NightSky => HighContrastColors {
                window: rgb8(0x00, 0x00, 0x00),
                window_text: rgb8(0xFF, 0xFF, 0xFF),
                highlight: rgb8(0xD6, 0xB4, 0xFD),
                highlight_text: rgb8(0x2B, 0x2B, 0x2B),
                hotlight: rgb8(0x80, 0x80, 0xFF),
                gray_text: rgb8(0xA6, 0xA6, 0xA6),
                button_face: rgb8(0x00, 0x00, 0x00),
                button_text: rgb8(0xFF, 0xEE, 0x32),
            },
        }
    }
}

/// Effective Windows system colors for one high-contrast scheme.
///
/// These map respectively to `SystemColorWindowColor`,
/// `SystemColorWindowTextColor`, `SystemColorHighlightColor`,
/// `SystemColorHighlightTextColor`, `SystemColorHotlightColor`,
/// `SystemColorGrayTextColor`, `SystemColorButtonFaceColor`, and
/// `SystemColorButtonTextColor`.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct HighContrastColors {
    pub window: Color,
    pub window_text: Color,
    pub highlight: Color,
    pub highlight_text: Color,
    pub hotlight: Color,
    pub gray_text: Color,
    pub button_face: Color,
    pub button_text: Color,
}

/// The semantic WinUI color palette.
///
/// The first 89 color roles mirror the color resources extracted byte-for-byte
/// from Windows App SDK 1.8's `generic.xaml`; additional fields expose dynamic
/// accent fills, material simulations, and newer Fluent background roles that
/// are used by WinUI design guidance. All normal-theme extraction values are
/// authoritative `#AARRGGBB` values.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct WinUiColors {
    // Text and accent text.
    pub text_primary: Color,
    pub text_secondary: Color,
    pub text_tertiary: Color,
    pub text_disabled: Color,
    pub text_inverse: Color,
    pub text_on_accent_primary: Color,
    pub text_on_accent_secondary: Color,
    pub text_on_accent_disabled: Color,
    pub text_on_accent_selected: Color,
    pub text_on_accent_selected_text: Color,
    pub text_on_accent_default: Color,
    pub text_on_accent_aa_primary: Color,
    pub text_on_accent_aa_secondary: Color,
    pub text_on_accent_aa_disabled: Color,
    pub accent_text_primary: Color,
    pub accent_text_secondary: Color,
    pub accent_text_tertiary: Color,
    pub accent_text_disabled: Color,

    // Control, subtle, alternative, on-image, and accent fills.
    pub control_fill_default: Color,
    pub control_fill_secondary: Color,
    pub control_fill_tertiary: Color,
    pub control_fill_disabled: Color,
    pub control_fill_transparent: Color,
    pub control_fill_input_active: Color,
    pub control_strong_fill_default: Color,
    pub control_strong_fill_disabled: Color,
    pub control_solid_fill_default: Color,
    pub subtle_fill_transparent: Color,
    pub subtle_fill_secondary: Color,
    pub subtle_fill_tertiary: Color,
    pub subtle_fill_disabled: Color,
    pub control_alt_fill_transparent: Color,
    pub control_alt_fill_secondary: Color,
    pub control_alt_fill_tertiary: Color,
    pub control_alt_fill_quarternary: Color,
    pub control_alt_fill_disabled: Color,
    pub control_on_image_fill_default: Color,
    pub control_on_image_fill_secondary: Color,
    pub control_on_image_fill_tertiary: Color,
    pub control_on_image_fill_disabled: Color,
    pub accent_fill_default: Color,
    pub accent_fill_secondary: Color,
    pub accent_fill_tertiary: Color,
    pub accent_fill_disabled: Color,
    pub accent_fill_selected_text_background: Color,
    pub accent_aa_fill_default: Color,
    pub accent_aa_fill_secondary: Color,
    pub accent_aa_fill_tertiary: Color,
    pub accent_aa_fill_disabled: Color,
    pub control_aa_fill_default: Color,
    pub control_aa_fill_disabled: Color,

    // Strokes.
    pub control_stroke_default: Color,
    pub control_stroke_secondary: Color,
    pub control_stroke_on_accent_default: Color,
    pub control_stroke_on_accent_secondary: Color,
    pub control_stroke_on_accent_tertiary: Color,
    pub control_stroke_on_accent_disabled: Color,
    pub control_stroke_for_strong_fill_when_on_image: Color,
    pub control_strong_stroke_default: Color,
    pub control_strong_stroke_disabled: Color,
    pub card_stroke_default: Color,
    pub card_stroke_solid: Color,
    pub surface_stroke_default: Color,
    pub surface_stroke_flyout: Color,
    pub surface_stroke_inverse: Color,
    pub divider_stroke_default: Color,
    pub focus_stroke_outer: Color,
    pub focus_stroke_inner: Color,
    pub control_stroke_for_aa_fill_on_image: Color,
    pub control_aa_stroke_default: Color,
    pub control_aa_stroke_disabled: Color,

    // Backgrounds, materials, layers, and cards.
    pub solid_bg_base: Color,
    pub solid_bg_base_alt: Color,
    pub solid_bg_secondary: Color,
    pub solid_bg_tertiary: Color,
    pub solid_bg_quarternary: Color,
    pub solid_bg_quinary: Color,
    pub solid_bg_senary: Color,
    pub solid_bg_transparent: Color,
    pub mica_bg_base: Color,
    pub mica_bg_base_alt: Color,
    pub acrylic_bg_base: Color,
    pub acrylic_bg_default: Color,
    pub acrylic_in_app_base: Color,
    pub acrylic_in_app_default: Color,
    pub acrylic_bg_fallback: Color,
    pub acrylic_default_fallback: Color,
    pub layer_fill_default: Color,
    pub layer_fill_alt: Color,
    pub layer_on_acrylic_default: Color,
    pub layer_on_accent_acrylic_default: Color,
    pub layer_on_mica_base_alt_default: Color,
    pub layer_on_mica_base_alt_secondary: Color,
    pub layer_on_mica_base_alt_tertiary: Color,

    pub layer_on_mica_base_alt_transparent: Color,
    pub card_bg_default: Color,
    pub card_bg_secondary: Color,
    pub card_bg_solid: Color,
    pub smoke_fill_default: Color,

    // System status colors.
    pub system_attention: Color,
    pub system_attention_bg: Color,
    pub system_solid_attention_bg: Color,
    pub system_success: Color,
    pub system_success_bg: Color,
    pub system_solid_success_bg: Color,
    pub system_caution: Color,
    pub system_caution_bg: Color,
    pub system_solid_caution_bg: Color,
    pub system_critical: Color,
    pub system_critical_bg: Color,
    pub system_solid_critical_bg: Color,
    pub system_neutral: Color,
    pub system_neutral_bg: Color,
    pub system_solid_neutral: Color,
    pub system_solid_neutral_bg: Color,

    /// `SystemColorHotlightColor` in high contrast; the accent color otherwise.
    pub system_hotlight: Color,
}

impl WinUiColors {
    /// Number of color roles carried by this struct.
    pub const TOKEN_COUNT: usize = 116;

    /// All color roles as `(token_name, color)` pairs, in struct declaration order.
    /// Useful for validation, diagnostics, and exhaustive placeholder-leak tests.
    pub fn all_colors(&self) -> [(&'static str, Color); Self::TOKEN_COUNT] {
        [
            ("text_primary", self.text_primary),
            ("text_secondary", self.text_secondary),
            ("text_tertiary", self.text_tertiary),
            ("text_disabled", self.text_disabled),
            ("text_inverse", self.text_inverse),
            ("text_on_accent_primary", self.text_on_accent_primary),
            ("text_on_accent_secondary", self.text_on_accent_secondary),
            ("text_on_accent_disabled", self.text_on_accent_disabled),
            ("text_on_accent_selected", self.text_on_accent_selected),
            (
                "text_on_accent_selected_text",
                self.text_on_accent_selected_text,
            ),
            ("text_on_accent_default", self.text_on_accent_default),
            ("text_on_accent_aa_primary", self.text_on_accent_aa_primary),
            (
                "text_on_accent_aa_secondary",
                self.text_on_accent_aa_secondary,
            ),
            (
                "text_on_accent_aa_disabled",
                self.text_on_accent_aa_disabled,
            ),
            ("accent_text_primary", self.accent_text_primary),
            ("accent_text_secondary", self.accent_text_secondary),
            ("accent_text_tertiary", self.accent_text_tertiary),
            ("accent_text_disabled", self.accent_text_disabled),
            ("control_fill_default", self.control_fill_default),
            ("control_fill_secondary", self.control_fill_secondary),
            ("control_fill_tertiary", self.control_fill_tertiary),
            ("control_fill_disabled", self.control_fill_disabled),
            ("control_fill_transparent", self.control_fill_transparent),
            ("control_fill_input_active", self.control_fill_input_active),
            (
                "control_strong_fill_default",
                self.control_strong_fill_default,
            ),
            (
                "control_strong_fill_disabled",
                self.control_strong_fill_disabled,
            ),
            (
                "control_solid_fill_default",
                self.control_solid_fill_default,
            ),
            ("subtle_fill_transparent", self.subtle_fill_transparent),
            ("subtle_fill_secondary", self.subtle_fill_secondary),
            ("subtle_fill_tertiary", self.subtle_fill_tertiary),
            ("subtle_fill_disabled", self.subtle_fill_disabled),
            (
                "control_alt_fill_transparent",
                self.control_alt_fill_transparent,
            ),
            (
                "control_alt_fill_secondary",
                self.control_alt_fill_secondary,
            ),
            ("control_alt_fill_tertiary", self.control_alt_fill_tertiary),
            (
                "control_alt_fill_quarternary",
                self.control_alt_fill_quarternary,
            ),
            ("control_alt_fill_disabled", self.control_alt_fill_disabled),
            (
                "control_on_image_fill_default",
                self.control_on_image_fill_default,
            ),
            (
                "control_on_image_fill_secondary",
                self.control_on_image_fill_secondary,
            ),
            (
                "control_on_image_fill_tertiary",
                self.control_on_image_fill_tertiary,
            ),
            (
                "control_on_image_fill_disabled",
                self.control_on_image_fill_disabled,
            ),
            ("accent_fill_default", self.accent_fill_default),
            ("accent_fill_secondary", self.accent_fill_secondary),
            ("accent_fill_tertiary", self.accent_fill_tertiary),
            ("accent_fill_disabled", self.accent_fill_disabled),
            (
                "accent_fill_selected_text_background",
                self.accent_fill_selected_text_background,
            ),
            ("accent_aa_fill_default", self.accent_aa_fill_default),
            ("accent_aa_fill_secondary", self.accent_aa_fill_secondary),
            ("accent_aa_fill_tertiary", self.accent_aa_fill_tertiary),
            ("accent_aa_fill_disabled", self.accent_aa_fill_disabled),
            ("control_aa_fill_default", self.control_aa_fill_default),
            ("control_aa_fill_disabled", self.control_aa_fill_disabled),
            ("control_stroke_default", self.control_stroke_default),
            ("control_stroke_secondary", self.control_stroke_secondary),
            (
                "control_stroke_on_accent_default",
                self.control_stroke_on_accent_default,
            ),
            (
                "control_stroke_on_accent_secondary",
                self.control_stroke_on_accent_secondary,
            ),
            (
                "control_stroke_on_accent_tertiary",
                self.control_stroke_on_accent_tertiary,
            ),
            (
                "control_stroke_on_accent_disabled",
                self.control_stroke_on_accent_disabled,
            ),
            (
                "control_stroke_for_strong_fill_when_on_image",
                self.control_stroke_for_strong_fill_when_on_image,
            ),
            (
                "control_strong_stroke_default",
                self.control_strong_stroke_default,
            ),
            (
                "control_strong_stroke_disabled",
                self.control_strong_stroke_disabled,
            ),
            ("card_stroke_default", self.card_stroke_default),
            ("card_stroke_solid", self.card_stroke_solid),
            ("surface_stroke_default", self.surface_stroke_default),
            ("surface_stroke_flyout", self.surface_stroke_flyout),
            ("surface_stroke_inverse", self.surface_stroke_inverse),
            ("divider_stroke_default", self.divider_stroke_default),
            ("focus_stroke_outer", self.focus_stroke_outer),
            ("focus_stroke_inner", self.focus_stroke_inner),
            (
                "control_stroke_for_aa_fill_on_image",
                self.control_stroke_for_aa_fill_on_image,
            ),
            ("control_aa_stroke_default", self.control_aa_stroke_default),
            (
                "control_aa_stroke_disabled",
                self.control_aa_stroke_disabled,
            ),
            ("solid_bg_base", self.solid_bg_base),
            ("solid_bg_base_alt", self.solid_bg_base_alt),
            ("solid_bg_secondary", self.solid_bg_secondary),
            ("solid_bg_tertiary", self.solid_bg_tertiary),
            ("solid_bg_quarternary", self.solid_bg_quarternary),
            ("solid_bg_quinary", self.solid_bg_quinary),
            ("solid_bg_senary", self.solid_bg_senary),
            ("solid_bg_transparent", self.solid_bg_transparent),
            ("mica_bg_base", self.mica_bg_base),
            ("mica_bg_base_alt", self.mica_bg_base_alt),
            ("acrylic_bg_base", self.acrylic_bg_base),
            ("acrylic_bg_default", self.acrylic_bg_default),
            ("acrylic_in_app_base", self.acrylic_in_app_base),
            ("acrylic_in_app_default", self.acrylic_in_app_default),
            ("acrylic_bg_fallback", self.acrylic_bg_fallback),
            ("acrylic_default_fallback", self.acrylic_default_fallback),
            ("layer_fill_default", self.layer_fill_default),
            ("layer_fill_alt", self.layer_fill_alt),
            ("layer_on_acrylic_default", self.layer_on_acrylic_default),
            (
                "layer_on_accent_acrylic_default",
                self.layer_on_accent_acrylic_default,
            ),
            (
                "layer_on_mica_base_alt_default",
                self.layer_on_mica_base_alt_default,
            ),
            (
                "layer_on_mica_base_alt_secondary",
                self.layer_on_mica_base_alt_secondary,
            ),
            (
                "layer_on_mica_base_alt_tertiary",
                self.layer_on_mica_base_alt_tertiary,
            ),
            (
                "layer_on_mica_base_alt_transparent",
                self.layer_on_mica_base_alt_transparent,
            ),
            ("card_bg_default", self.card_bg_default),
            ("card_bg_secondary", self.card_bg_secondary),
            ("card_bg_solid", self.card_bg_solid),
            ("smoke_fill_default", self.smoke_fill_default),
            ("system_attention", self.system_attention),
            ("system_attention_bg", self.system_attention_bg),
            ("system_solid_attention_bg", self.system_solid_attention_bg),
            ("system_success", self.system_success),
            ("system_success_bg", self.system_success_bg),
            ("system_solid_success_bg", self.system_solid_success_bg),
            ("system_caution", self.system_caution),
            ("system_caution_bg", self.system_caution_bg),
            ("system_solid_caution_bg", self.system_solid_caution_bg),
            ("system_critical", self.system_critical),
            ("system_critical_bg", self.system_critical_bg),
            ("system_solid_critical_bg", self.system_solid_critical_bg),
            ("system_neutral", self.system_neutral),
            ("system_neutral_bg", self.system_neutral_bg),
            ("system_solid_neutral", self.system_solid_neutral),
            ("system_solid_neutral_bg", self.system_solid_neutral_bg),
            ("system_hotlight", self.system_hotlight),
        ]
    }

    pub fn light(accent: AccentPalette) -> Self {
        Self::fluent(false, accent)
    }

    pub fn dark(accent: AccentPalette) -> Self {
        Self::fluent(true, accent)
    }

    fn fluent(dark: bool, accent: AccentPalette) -> Self {
        let c = |dark_hex: &str, light_hex: &str| argb(if dark { dark_hex } else { light_hex });
        let mut colors = Self {
            text_primary: c("#FFFFFFFF", "#E4000000"),
            text_secondary: c("#C5FFFFFF", "#9E000000"),
            text_tertiary: c("#87FFFFFF", "#72000000"),
            text_disabled: c("#5DFFFFFF", "#5C000000"),
            text_inverse: c("#E4000000", "#FFFFFFFF"),
            text_on_accent_primary: c("#FF000000", "#FFFFFFFF"),
            text_on_accent_secondary: c("#80000000", "#B3FFFFFF"),
            text_on_accent_disabled: c("#87FFFFFF", "#FFFFFFFF"),
            text_on_accent_selected: argb("#FFFFFFFF"),
            text_on_accent_selected_text: argb("#FFFFFFFF"),
            text_on_accent_default: argb("#FFFFFFFF"),
            text_on_accent_aa_primary: c("#FF000000", "#FFFFFFFF"),
            text_on_accent_aa_secondary: c("#80000000", "#B3FFFFFF"),
            text_on_accent_aa_disabled: c("#87FFFFFF", "#FFFFFFFF"),
            accent_text_primary: Color::TRANSPARENT,
            accent_text_secondary: Color::TRANSPARENT,
            accent_text_tertiary: Color::TRANSPARENT,
            accent_text_disabled: c("#5DFFFFFF", "#5C000000"),

            control_fill_default: c("#0FFFFFFF", "#B3FFFFFF"),
            control_fill_secondary: c("#15FFFFFF", "#80F9F9F9"),
            control_fill_tertiary: c("#08FFFFFF", "#4DF9F9F9"),
            control_fill_disabled: c("#0BFFFFFF", "#4DF9F9F9"),
            control_fill_transparent: argb("#00FFFFFF"),
            control_fill_input_active: c("#B31E1E1E", "#FFFFFFFF"),
            control_strong_fill_default: c("#8BFFFFFF", "#72000000"),
            control_strong_fill_disabled: c("#3FFFFFFF", "#51000000"),
            control_solid_fill_default: c("#FF454545", "#FFFFFFFF"),
            subtle_fill_transparent: argb("#00FFFFFF"),
            subtle_fill_secondary: c("#0FFFFFFF", "#09000000"),
            subtle_fill_tertiary: c("#0AFFFFFF", "#06000000"),
            subtle_fill_disabled: argb("#00FFFFFF"),
            control_alt_fill_transparent: argb("#00FFFFFF"),
            control_alt_fill_secondary: c("#19000000", "#06000000"),
            control_alt_fill_tertiary: c("#0BFFFFFF", "#0F000000"),
            control_alt_fill_quarternary: c("#12FFFFFF", "#18000000"),
            control_alt_fill_disabled: argb("#00FFFFFF"),
            control_on_image_fill_default: c("#B31C1C1C", "#C9FFFFFF"),
            control_on_image_fill_secondary: c("#FF1A1A1A", "#FFF3F3F3"),
            control_on_image_fill_tertiary: c("#FF131313", "#FFEBEBEB"),
            control_on_image_fill_disabled: c("#FF1E1E1E", "#00FFFFFF"),
            accent_fill_default: Color::TRANSPARENT,
            accent_fill_secondary: Color::TRANSPARENT,
            accent_fill_tertiary: Color::TRANSPARENT,
            accent_fill_disabled: c("#28FFFFFF", "#37000000"),
            accent_fill_selected_text_background: Color::TRANSPARENT,
            accent_aa_fill_default: Color::TRANSPARENT,
            accent_aa_fill_secondary: Color::TRANSPARENT,
            accent_aa_fill_tertiary: Color::TRANSPARENT,
            accent_aa_fill_disabled: c("#28FFFFFF", "#37000000"),
            control_aa_fill_default: c("#8BFFFFFF", "#72000000"),
            control_aa_fill_disabled: c("#3FFFFFFF", "#51000000"),

            control_stroke_default: c("#12FFFFFF", "#0F000000"),
            control_stroke_secondary: c("#18FFFFFF", "#29000000"),
            control_stroke_on_accent_default: argb("#14FFFFFF"),
            control_stroke_on_accent_secondary: c("#23000000", "#66000000"),
            control_stroke_on_accent_tertiary: argb("#37000000"),
            control_stroke_on_accent_disabled: c("#33000000", "#0F000000"),
            control_stroke_for_strong_fill_when_on_image: c("#6B000000", "#59FFFFFF"),
            control_strong_stroke_default: c("#8BFFFFFF", "#72000000"),
            control_strong_stroke_disabled: c("#28FFFFFF", "#37000000"),
            card_stroke_default: c("#19000000", "#0F000000"),
            card_stroke_solid: c("#FF1C1C1C", "#FFEBEBEB"),
            surface_stroke_default: argb("#66757575"),
            surface_stroke_flyout: c("#33000000", "#0F000000"),
            surface_stroke_inverse: c("#0F000000", "#15FFFFFF"),
            divider_stroke_default: c("#15FFFFFF", "#0F000000"),
            focus_stroke_outer: c("#FFFFFFFF", "#E4000000"),
            focus_stroke_inner: c("#B3000000", "#B3FFFFFF"),
            control_stroke_for_aa_fill_on_image: c("#6B000000", "#59FFFFFF"),
            control_aa_stroke_default: c("#8BFFFFFF", "#72000000"),
            control_aa_stroke_disabled: c("#28FFFFFF", "#37000000"),

            solid_bg_base: c("#FF202020", "#FFF3F3F3"),
            solid_bg_base_alt: c("#FF0A0A0A", "#FFDADADA"),
            solid_bg_secondary: c("#FF1C1C1C", "#FFEEEEEE"),
            solid_bg_tertiary: c("#FF282828", "#FFF9F9F9"),
            solid_bg_quarternary: c("#FF2C2C2C", "#FFFFFFFF"),
            solid_bg_quinary: c("#FF333333", "#FFFDFDFD"),
            solid_bg_senary: c("#FF373737", "#FFFFFFFF"),
            solid_bg_transparent: c("#00202020", "#00F3F3F3"),
            mica_bg_base: if dark {
                rgb8(0x20, 0x20, 0x20).alpha(0.8)
            } else {
                rgb8(0xF3, 0xF3, 0xF3).alpha(0.5)
            },
            mica_bg_base_alt: if dark {
                rgb8(0x0A, 0x0A, 0x0A).alpha(0.0)
            } else {
                rgb8(0xDA, 0xDA, 0xDA).alpha(0.5)
            },
            acrylic_bg_base: if dark {
                rgb8(0x20, 0x20, 0x20).alpha(0.5)
            } else {
                rgb8(0xF3, 0xF3, 0xF3).alpha(0.0)
            },
            acrylic_bg_default: if dark {
                rgb8(0x2C, 0x2C, 0x2C).alpha(0.15)
            } else {
                rgb8(0xFC, 0xFC, 0xFC).alpha(0.0)
            },
            acrylic_in_app_base: if dark {
                rgb8(0x20, 0x20, 0x20).alpha(0.5)
            } else {
                rgb8(0xF3, 0xF3, 0xF3).alpha(0.0)
            },
            acrylic_in_app_default: if dark {
                rgb8(0x2C, 0x2C, 0x2C).alpha(0.15)
            } else {
                rgb8(0xFC, 0xFC, 0xFC).alpha(0.0)
            },
            acrylic_bg_fallback: c("#FF1C1C1C", "#FFEEEEEE"),
            acrylic_default_fallback: c("#FF2C2C2C", "#FFF9F9F9"),
            layer_fill_default: c("#4C3A3A3A", "#80FFFFFF"),
            layer_fill_alt: c("#0DFFFFFF", "#FFFFFFFF"),
            layer_on_acrylic_default: c("#09FFFFFF", "#40FFFFFF"),
            layer_on_accent_acrylic_default: c("#09FFFFFF", "#40FFFFFF"),
            layer_on_mica_base_alt_default: c("#733A3A3A", "#B3FFFFFF"),
            layer_on_mica_base_alt_secondary: c("#0FFFFFFF", "#0A000000"),
            layer_on_mica_base_alt_tertiary: c("#FF2C2C2C", "#FFF9F9F9"),
            layer_on_mica_base_alt_transparent: c("#00FFFFFF", "#00000000"),
            card_bg_default: c("#0DFFFFFF", "#B3FFFFFF"),
            card_bg_secondary: c("#08FFFFFF", "#80F6F6F6"),
            card_bg_solid: c("#FF454545", "#FFFFFFFF"),
            smoke_fill_default: argb("#4D000000"),

            system_attention: Color::TRANSPARENT,
            system_attention_bg: c("#08FFFFFF", "#80F6F6F6"),
            system_solid_attention_bg: c("#FF2E2E2E", "#FFF7F7F7"),
            system_success: c("#FF6CCB5F", "#FF0F7B0F"),
            system_success_bg: c("#FF393D1B", "#FFDFF6DD"),
            system_solid_success_bg: c("#FF393D1B", "#FFDFF6DD"),
            system_caution: c("#FFFCE100", "#FF9D5D00"),
            system_caution_bg: c("#FF433519", "#FFFFF4CE"),
            system_solid_caution_bg: c("#FF433519", "#FFFFF4CE"),
            system_critical: c("#FFFF99A4", "#FFC42B1C"),
            system_critical_bg: c("#FF442726", "#FFFDE7E9"),
            system_solid_critical_bg: c("#FF442726", "#FFFDE7E9"),
            system_neutral: c("#8BFFFFFF", "#72000000"),
            system_neutral_bg: c("#08FFFFFF", "#06000000"),
            system_solid_neutral: c("#FF9D9D9D", "#FF8A8A8A"),
            system_solid_neutral_bg: c("#FF2E2E2E", "#FFF3F3F3"),
            system_hotlight: accent.base,
        };

        colors.apply_fluent_accent(accent, dark);
        colors
    }

    fn apply_fluent_accent(&mut self, accent: AccentPalette, dark: bool) {
        let default = if dark { accent.light2 } else { accent.dark1 };
        self.accent_fill_default = default;
        self.accent_fill_secondary = opacity(default, 0.9);
        self.accent_fill_tertiary = opacity(default, 0.8);
        self.accent_fill_selected_text_background = accent.base;
        self.accent_aa_fill_default = if dark { accent.light2 } else { accent.dark1 };
        self.accent_aa_fill_secondary = if dark { accent.light3 } else { accent.dark2 };
        self.accent_aa_fill_tertiary = if dark { accent.light1 } else { accent.base };
        self.system_attention = if dark { accent.light2 } else { accent.base };
        self.system_hotlight = accent.base;

        self.accent_text_primary = if dark { accent.light3 } else { accent.dark2 };
        self.accent_text_secondary = if dark { accent.light3 } else { accent.dark3 };
        self.accent_text_tertiary = if dark { accent.light2 } else { accent.dark1 };

        // Preserve WinUI's static on-accent foreground resources whenever they
        // already satisfy WCAG AA (>= 4.5:1) against the active accent fill
        // (matching OS-calibrated ramps), falling back to contrast-derived text
        // only when an extreme custom accent would be unreadable.
        if crate::color::contrast_ratio(self.text_on_accent_primary.alpha(1.0), default.alpha(1.0))
            < 4.5
        {
            let on = AccentPalette::text_on_fill(default, self.text_on_accent_disabled);
            self.text_on_accent_primary = on.primary;
            self.text_on_accent_secondary = on.secondary;
            self.text_on_accent_disabled = on.disabled;
            self.text_on_accent_selected = on.selected_text;
            self.text_on_accent_selected_text = on.selected_text;
        }
    }

    /// Resolve the effective palette for a Windows high-contrast scheme. These
    /// mappings follow `generic.xaml`'s `SystemColor*Color` brush resolution and
    /// deliberately never use the red placeholder literals in the XAML color table.
    pub fn high_contrast(scheme: HighContrastScheme) -> Self {
        let hc = scheme.colors();
        let window = hc.window;
        let text = hc.window_text;
        let gray = hc.gray_text;
        let face = hc.button_face;
        let button_text = hc.button_text;
        let transparent = Color::TRANSPARENT;

        Self {
            text_primary: text,
            text_secondary: text,
            text_tertiary: text,
            text_disabled: gray,
            text_inverse: text,
            text_on_accent_primary: text,
            text_on_accent_secondary: text,
            text_on_accent_disabled: gray,
            text_on_accent_selected: text,
            text_on_accent_selected_text: text,
            text_on_accent_default: text,
            text_on_accent_aa_primary: text,
            text_on_accent_aa_secondary: text,
            text_on_accent_aa_disabled: gray,
            accent_text_primary: text,
            accent_text_secondary: text,
            accent_text_tertiary: text,
            accent_text_disabled: gray,

            control_fill_default: face,
            control_fill_secondary: face,
            control_fill_tertiary: face,
            control_fill_disabled: face,
            control_fill_transparent: transparent,
            control_fill_input_active: face,
            control_strong_fill_default: face,
            control_strong_fill_disabled: face,
            control_solid_fill_default: face,
            subtle_fill_transparent: transparent,
            subtle_fill_secondary: face,
            subtle_fill_tertiary: face,
            subtle_fill_disabled: face,
            control_alt_fill_transparent: transparent,
            control_alt_fill_secondary: face,
            control_alt_fill_tertiary: face,
            control_alt_fill_quarternary: face,
            control_alt_fill_disabled: face,
            control_on_image_fill_default: face,
            control_on_image_fill_secondary: face,
            control_on_image_fill_tertiary: face,
            control_on_image_fill_disabled: face,
            accent_fill_default: window,
            accent_fill_secondary: window,
            accent_fill_tertiary: window,
            accent_fill_disabled: window,
            accent_fill_selected_text_background: window,
            accent_aa_fill_default: window,
            accent_aa_fill_secondary: window,
            accent_aa_fill_tertiary: window,
            accent_aa_fill_disabled: window,
            control_aa_fill_default: face,
            control_aa_fill_disabled: face,

            control_stroke_default: button_text,
            control_stroke_secondary: button_text,
            control_stroke_on_accent_default: button_text,
            control_stroke_on_accent_secondary: button_text,
            control_stroke_on_accent_tertiary: button_text,
            control_stroke_on_accent_disabled: gray,
            control_stroke_for_strong_fill_when_on_image: button_text,
            control_strong_stroke_default: button_text,
            control_strong_stroke_disabled: gray,
            card_stroke_default: text,
            card_stroke_solid: text,
            surface_stroke_default: text,
            surface_stroke_flyout: text,
            surface_stroke_inverse: text,
            divider_stroke_default: text,
            focus_stroke_outer: text,
            focus_stroke_inner: window,
            control_stroke_for_aa_fill_on_image: button_text,
            control_aa_stroke_default: button_text,
            control_aa_stroke_disabled: gray,

            solid_bg_base: window,
            solid_bg_base_alt: window,
            solid_bg_secondary: window,
            solid_bg_tertiary: window,
            solid_bg_quarternary: window,
            solid_bg_quinary: window,
            solid_bg_senary: window,
            solid_bg_transparent: window,
            mica_bg_base: window,
            mica_bg_base_alt: window,
            acrylic_bg_base: window,
            acrylic_bg_default: window,
            acrylic_in_app_base: window,
            acrylic_in_app_default: window,
            acrylic_bg_fallback: window,
            acrylic_default_fallback: window,
            layer_fill_default: window,
            layer_fill_alt: window,
            layer_on_acrylic_default: window,
            layer_on_accent_acrylic_default: window,
            layer_on_mica_base_alt_default: window,
            layer_on_mica_base_alt_secondary: window,
            layer_on_mica_base_alt_tertiary: window,
            layer_on_mica_base_alt_transparent: window,
            card_bg_default: window,
            card_bg_secondary: window,
            card_bg_solid: window,
            smoke_fill_default: window,

            system_attention: text,
            system_attention_bg: window,
            system_solid_attention_bg: window,
            system_success: text,
            system_success_bg: window,
            system_solid_success_bg: window,
            system_caution: text,
            system_caution_bg: window,
            system_solid_caution_bg: window,
            system_critical: text,
            system_critical_bg: window,
            system_solid_critical_bg: window,
            system_neutral: text,
            system_neutral_bg: window,
            system_solid_neutral: text,
            system_solid_neutral_bg: window,
            system_hotlight: hc.hotlight,
        }
    }
}

/// Top-level WinUI design-token theme.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct WinUiTheme {
    pub mode: ThemeMode,
    pub accent: AccentPalette,
    pub colors: WinUiColors,
    pub fonts: crate::FontPreference,
}

impl WinUiTheme {
    pub fn new(mode: ThemeMode, accent: AccentPalette) -> Self {
        let colors = match mode {
            ThemeMode::Light => WinUiColors::light(accent),
            ThemeMode::Dark => WinUiColors::dark(accent),
            ThemeMode::HighContrast(scheme) => WinUiColors::high_contrast(scheme),
        };
        Self {
            mode,
            accent,
            colors,
            fonts: crate::FontPreference::Medeo,
        }
    }

    pub fn light() -> Self {
        Self::new(ThemeMode::Light, AccentPalette::WINDOWS_BLUE)
    }

    pub fn dark() -> Self {
        Self::new(ThemeMode::Dark, AccentPalette::WINDOWS_BLUE)
    }

    pub fn high_contrast(scheme: HighContrastScheme) -> Self {
        Self::new(ThemeMode::HighContrast(scheme), AccentPalette::WINDOWS_BLUE)
    }

    pub fn with_accent(self, accent: AccentPalette) -> Self {
        Self {
            fonts: self.fonts,
            ..Self::new(self.mode, accent)
        }
    }

    pub fn with_fonts(mut self, fonts: crate::FontPreference) -> Self {
        self.fonts = fonts;
        self
    }

    pub fn typeface(&self) -> crate::WinUiType {
        crate::WinUiType::new(self.fonts)
    }
}

impl Default for WinUiTheme {
    fn default() -> Self {
        Self::dark()
    }
}
