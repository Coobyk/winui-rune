use rune::{El, TextStyle, el, text};
use winui_icons::FluentIcon;
use winui_tokens::{FontPreference, ThemeMode, WinUiTheme};

fn key_suffix(key: &str, suffix: &str) -> String {
    format!("{key}-{suffix}")
}

/// Semantic color treatment for an [`InfoBadge`].
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum InfoBadgeStyle {
    /// Accent-colored attention badge.
    #[default]
    Attention,
    /// Neutral informational badge.
    Informational,
    /// Green success badge.
    Success,
    /// Yellow caution badge.
    Caution,
    /// Red critical badge.
    Critical,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum InfoBadgeKind {
    Dot,
    Value,
    Icon,
}

/// Small WinUI 3 `InfoBadge` in dot, numeric, or icon form.
pub struct InfoBadge {
    key: String,
    style: InfoBadgeStyle,
    kind: InfoBadgeKind,
    value: i32,
    icon: FluentIcon,
    compact: bool,
    max_value: i32,
}

impl InfoBadge {
    /// Accent attention dot.
    pub fn new(key: impl Into<String>) -> Self {
        Self {
            key: key.into(),
            style: InfoBadgeStyle::Attention,
            kind: InfoBadgeKind::Dot,
            value: 0,
            icon: FluentIcon::Info,
            compact: true,
            max_value: 99,
        }
    }

    /// Numeric badge; values above 99 render as `99+` by default.
    pub fn value(key: impl Into<String>, value: i32) -> Self {
        Self::new(key).value_inner(value)
    }

    /// Icon badge with a 10 px Fluent icon inside a 16 px circular badge.
    pub fn icon(key: impl Into<String>, icon: FluentIcon) -> Self {
        Self::new(key).icon_inner(icon)
    }

    fn value_inner(mut self, value: i32) -> Self {
        self.kind = InfoBadgeKind::Value;
        self.value = value;
        self
    }

    fn icon_inner(mut self, icon: FluentIcon) -> Self {
        self.kind = InfoBadgeKind::Icon;
        self.icon = icon;
        self
    }

    pub fn style(mut self, style: InfoBadgeStyle) -> Self {
        self.style = style;
        self
    }

    /// Numeric value setter. Values above `max_value` render with a plus sign.
    pub fn number(self, value: i32) -> Self {
        self.value_inner(value)
    }

    /// Numeric cap used before the badge renders `99+` (or another custom `n+`).
    pub fn max_value(mut self, max_value: i32) -> Self {
        self.max_value = max_value.max(1);
        self
    }

    /// Fluent icon setter for icon badges.
    pub fn fluent_icon(self, icon: FluentIcon) -> Self {
        self.icon_inner(icon)
    }

    /// Selects the compact native 4 px dot when `true`; `false` opts into a slightly
    /// larger 6 px medium compatibility dot. New badges default to the native compact size.
    pub fn compact(mut self, compact: bool) -> Self {
        self.compact = compact;
        self
    }

    pub(crate) fn fill(&self, theme: &WinUiTheme) -> rune::Color {
        if let ThemeMode::HighContrast(scheme) = theme.mode {
            return scheme.colors().highlight;
        }
        match self.style {
            InfoBadgeStyle::Attention => theme.colors.system_attention,
            InfoBadgeStyle::Informational => theme.colors.system_solid_neutral,
            InfoBadgeStyle::Success => theme.colors.system_success,
            InfoBadgeStyle::Caution => theme.colors.system_caution,
            InfoBadgeStyle::Critical => theme.colors.system_critical,
        }
    }

    pub(crate) fn foreground(&self, theme: &WinUiTheme) -> rune::Color {
        if let ThemeMode::HighContrast(scheme) = theme.mode {
            return scheme.colors().highlight_text;
        }
        if matches!(self.style, InfoBadgeStyle::Caution) {
            if theme.mode.is_dark() {
                rune::Color::BLACK
            } else {
                rune::Color::WHITE
            }
        } else {
            theme.colors.text_on_accent_primary
        }
    }

    pub(crate) fn value_text(&self) -> String {
        if self.value > self.max_value {
            format!("{}+", self.max_value)
        } else {
            self.value.max(0).to_string()
        }
    }

    pub fn build(self, theme: &WinUiTheme) -> El {
        let fill = self.fill(theme);
        let foreground = self.foreground(theme);
        match self.kind {
            InfoBadgeKind::Dot => {
                let size = if self.compact { 4.0 } else { 6.0 };
                el().key(self.key)
                    .role("status")
                    .label("Notification")
                    .size(size, size)
                    .radius(size * 0.5)
                    .fill(fill)
            }
            InfoBadgeKind::Value => {
                let label = self.value_text();
                let value_key = key_suffix(&self.key, "value-text");
                let badge_font = TextStyle::new(11.0, 600.0)
                    .family(FontPreference::Medeo.sans_family())
                    .lh(12.0);
                el().key(self.key)
                    .role("status")
                    .label(format!("{} notifications", label))
                    .min_w(16.0)
                    .h(16.0)
                    .self_start()
                    .center()
                    .radius(8.0)
                    .px(4.0)
                    .fill(fill)
                    .child(
                        text(label)
                            .key(value_key)
                            .font(badge_font)
                            .color(foreground)
                            .truncate()
                            .mb(2.0),
                    )
            }
            InfoBadgeKind::Icon => el()
                .key(self.key.clone())
                .role("status")
                .label("Notification")
                .size(16.0, 16.0)
                .center()
                .radius(8.0)
                .fill(fill)
                .child(
                    self.icon
                        .el(10.0, foreground)
                        .key(key_suffix(&self.key, "icon")),
                ),
        }
    }
}
