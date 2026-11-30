//! The Windows 11 / WinUI 3 typography ramp.

use rune::TextStyle;
use rune::tok::Family;

/// Preferred UI font family.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum FontPreference {
    /// Use Rune's app font slots. In this workspace those slots are populated
    /// with the bundled Medeo Sans and Medeo Mono variable fonts.
    #[default]
    Medeo,
    /// Use the Windows UI family, with a CSS-style fallback chain. Rune falls
    /// back to the app sans slot when neither family is installed.
    SegoeUi,
}

impl FontPreference {
    pub const fn sans_family(self) -> Family {
        match self {
            FontPreference::Medeo => Family::Sans,
            FontPreference::SegoeUi => Family::Named("Segoe UI Variable, Segoe UI"),
        }
    }

    pub const fn mono_family(self) -> Family {
        match self {
            FontPreference::Medeo => Family::Mono,
            FontPreference::SegoeUi => Family::SystemMono,
        }
    }
}

/// WinUI 3 type ramp using the official Fluent target line heights (12/16
/// through 68/92). Note that shipped WinUI `TextBlock` styles leave `LineHeight`
/// unset and rely on Segoe UI font metrics; explicit line heights here ensure
/// consistent vertical rhythm across Medeo and Segoe across all platforms.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct WinUiType {
    pub caption: TextStyle,
    pub body: TextStyle,
    pub body_strong: TextStyle,
    pub body_large: TextStyle,
    pub body_large_strong: TextStyle,
    pub subtitle: TextStyle,
    pub title: TextStyle,
    pub title_large: TextStyle,
    pub display: TextStyle,
    pub mono: TextStyle,
    pub mono_caption: TextStyle,
}

impl WinUiType {
    pub fn new(fonts: FontPreference) -> Self {
        let sans = fonts.sans_family();
        let mono = fonts.mono_family();
        let style = |size: f32, weight: f32, line_height: f32| {
            TextStyle::new(size, weight).family(sans).lh(line_height)
        };
        Self {
            caption: style(12.0, 400.0, 16.0),
            body: style(14.0, 400.0, 20.0),
            body_strong: style(14.0, 600.0, 20.0),
            body_large: style(18.0, 400.0, 24.0),
            body_large_strong: style(18.0, 600.0, 24.0),
            subtitle: style(20.0, 600.0, 28.0),
            title: style(28.0, 600.0, 36.0),
            title_large: style(40.0, 600.0, 52.0),
            display: style(68.0, 600.0, 92.0),
            mono: TextStyle::new(13.0, 400.0).family(mono).lh(20.0),
            mono_caption: TextStyle::new(12.0, 400.0).family(mono).lh(16.0),
        }
    }

    pub fn medeo() -> Self {
        Self::new(FontPreference::Medeo)
    }

    pub fn segoe_ui() -> Self {
        Self::new(FontPreference::SegoeUi)
    }
}

impl Default for WinUiType {
    fn default() -> Self {
        Self::medeo()
    }
}

// Backwards-compatible Wave 1 font-size constants.
pub const CAPTION: f32 = 12.0;
pub const BODY: f32 = 14.0;
pub const SUBTITLE: f32 = 20.0;
pub const TITLE: f32 = 28.0;
