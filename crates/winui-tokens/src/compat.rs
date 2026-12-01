//! Backwards-compatible Wave 1 API surface.

use rune::{Color, color};

use crate::theme::WinUiTheme;

pub mod hex {
    // These legacy strings are Rune `#RRGGBBAA`, not WinUI `#AARRGGBB`.
    pub const ACCENT: &str = "#4cc2ff";
    pub const ACCENT_TEXT: &str = "#000000";
    pub const CARD_STROKE: &str = "#00000019";
    pub const CONTROL_STROKE: &str = "#ffffff12";
    pub const SUBTLE_FILL: &str = "#ffffff0f";
}

pub mod type_sizes {
    pub const CAPTION: f32 = 12.0;
    pub const BODY: f32 = 14.0;
    pub const SUBTITLE: f32 = 20.0;
    pub const TITLE: f32 = 28.0;
}

/// Parse a legacy Rune `#RRGGBBAA` hex color.
pub fn color(hex: &str) -> Color {
    color::hex(hex).unwrap_or(Color::TRANSPARENT)
}

pub fn accent() -> Color {
    color(hex::ACCENT)
}

/// Small compatibility facade retained for early consumers. New code should use
/// [`crate::WinUiTheme`] and its complete [`crate::WinUiColors`] palette.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct ThemeTokens {
    pub accent: Color,
    pub accent_text: Color,
    pub card_stroke: Color,
    pub control_stroke: Color,
    pub subtle_fill: Color,
    pub theme: WinUiTheme,
}

impl ThemeTokens {
    pub fn dark() -> Self {
        let theme = WinUiTheme::dark();
        Self {
            accent: theme.colors.accent_fill_default,
            accent_text: theme.colors.text_on_accent_primary,
            card_stroke: theme.colors.card_stroke_default,
            control_stroke: theme.colors.control_stroke_default,
            subtle_fill: theme.colors.subtle_fill_secondary,
            theme,
        }
    }

    pub fn light() -> Self {
        let theme = WinUiTheme::light();
        Self {
            accent: theme.colors.accent_fill_default,
            accent_text: theme.colors.text_on_accent_primary,
            card_stroke: theme.colors.card_stroke_default,
            control_stroke: theme.colors.control_stroke_default,
            subtle_fill: theme.colors.subtle_fill_secondary,
            theme,
        }
    }
}

impl Default for ThemeTokens {
    fn default() -> Self {
        Self::dark()
    }
}
