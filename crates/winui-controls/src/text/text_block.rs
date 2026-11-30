//! WinUI 3 TextBlock display text.

use rune::{Align, Color, El, TextStyle, text};
use winui_tokens::{FontPreference, WinUiTheme, WinUiType};

use super::resolve_fonts;

/// The current Windows 11 / WinUI 3 type-ramp variants.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum TextStyleVariant {
    Caption,
    #[default]
    Body,
    BodyStrong,
    BodyLarge,
    BodyLargeStrong,
    Subtitle,
    Title,
    TitleLarge,
    Display,
    Mono,
    MonoCaption,
}

impl TextStyleVariant {
    /// Resolves the variant through the workspace [`WinUiType`] ramp.
    pub fn style(self, fonts: FontPreference) -> TextStyle {
        let ramp = WinUiType::new(fonts);
        match self {
            Self::Caption => ramp.caption,
            Self::Body => ramp.body,
            Self::BodyStrong => ramp.body_strong,
            Self::BodyLarge => ramp.body_large,
            Self::BodyLargeStrong => ramp.body_large_strong,
            Self::Subtitle => ramp.subtitle,
            Self::Title => ramp.title,
            Self::TitleLarge => ramp.title_large,
            Self::Display => ramp.display,
            Self::Mono => ramp.mono,
            Self::MonoCaption => ramp.mono_caption,
        }
    }
}

/// Semantic text ink used by WinUI text display controls.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub enum TextTone {
    #[default]
    Primary,
    Secondary,
    Tertiary,
    Disabled,
    Accent,
    OnAccent,
    Custom(Color),
}

impl TextTone {
    pub fn color(self, theme: &WinUiTheme) -> Color {
        match self {
            Self::Primary => theme.colors.text_primary,
            Self::Secondary => theme.colors.text_secondary,
            Self::Tertiary => theme.colors.text_tertiary,
            Self::Disabled => theme.colors.text_disabled,
            Self::Accent => theme.colors.accent_text_primary,
            Self::OnAccent => theme.colors.text_on_accent_primary,
            Self::Custom(color) => color,
        }
    }
}

/// Ergonomic WinUI `TextBlock` builder.
///
/// The builder is theme-independent until [`build`](Self::build), so the same
/// configuration can be re-evaluated each frame against light, dark, dynamic
/// accent, or high-contrast tokens.
#[derive(Clone, Debug)]
pub struct TextBlock {
    content: String,
    variant: TextStyleVariant,
    tone: TextTone,
    fonts: Option<FontPreference>,
    wrap: bool,
    truncate: bool,
    align: Option<Align>,
    max_lines: Option<usize>,
    key: Option<String>,
    label: Option<String>,
    description: Option<String>,
}

impl TextBlock {
    pub fn new(content: impl Into<String>) -> Self {
        Self {
            content: content.into(),
            variant: TextStyleVariant::default(),
            tone: TextTone::default(),
            fonts: None,
            wrap: false,
            truncate: false,
            align: None,
            max_lines: None,
            key: None,
            label: None,
            description: None,
        }
    }

    pub fn variant(mut self, variant: TextStyleVariant) -> Self {
        self.variant = variant;
        self
    }

    pub fn tone(mut self, tone: TextTone) -> Self {
        self.tone = tone;
        self
    }

    pub fn fonts(mut self, fonts: FontPreference) -> Self {
        self.fonts = Some(fonts);
        self
    }

    pub fn wrap(mut self) -> Self {
        self.wrap = true;
        self
    }

    pub fn truncate(mut self) -> Self {
        self.truncate = true;
        self
    }

    pub fn align(mut self, align: Align) -> Self {
        self.align = Some(align);
        self
    }

    pub fn max_lines(mut self, lines: usize) -> Self {
        self.max_lines = Some(lines);
        self
    }

    pub fn key(mut self, key: impl Into<String>) -> Self {
        self.key = Some(key.into());
        self
    }

    pub fn label(mut self, label: impl Into<String>) -> Self {
        self.label = Some(label.into());
        self
    }

    pub fn description(mut self, description: impl Into<String>) -> Self {
        self.description = Some(description.into());
        self
    }

    pub fn style(&self) -> TextStyle {
        self.variant.style(self.fonts.unwrap_or_default())
    }

    pub fn color(&self, theme: &WinUiTheme) -> Color {
        self.tone.color(theme)
    }

    pub fn build(self, theme: &WinUiTheme) -> El {
        let fonts = resolve_fonts(self.fonts, theme);
        let mut element = text(self.content)
            .font(self.variant.style(fonts))
            .color(self.tone.color(theme));
        if let Some(key) = self.key {
            element = element.key(key);
        }
        if let Some(label) = self.label {
            element = element.label(label);
        }
        if let Some(description) = self.description {
            element = element.description(description);
        }
        if self.wrap {
            element = element.wrap();
        }
        if self.truncate {
            element = element.truncate();
        }
        if let Some(align) = self.align {
            element = element.align(align);
        }
        if let Some(lines) = self.max_lines {
            element = element.max_lines(lines);
        }
        element
    }

    /// Alias for [`build`](Self::build), matching Rune's element terminology.
    pub fn el(self, theme: &WinUiTheme) -> El {
        self.build(theme)
    }
}

/// Convenience constructor for a [`TextBlock`].
pub fn text_block(content: impl Into<String>) -> TextBlock {
    TextBlock::new(content)
}
