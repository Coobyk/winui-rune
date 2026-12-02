use rune::{El, TextStyle, el, text};
use winui_icons::FluentIcon;
use winui_tokens::WinUiTheme;

fn key_suffix(key: &str, suffix: &str) -> String {
    format!("{key}-{suffix}")
}

pub(crate) const PERSON_PICTURE_BADGE_OUTSET: f32 = 4.0;
pub(crate) const PERSON_PICTURE_BADGE_BORDER_WIDTH: f32 = 2.0;

/// Derives WinUI-style initials from a display name: the first letter of the first
/// whitespace-separated word plus the first letter of the last word.
pub fn initials_from_display_name(display_name: &str) -> String {
    let mut words = display_name
        .split_whitespace()
        .filter_map(|word| word.chars().find(|c| c.is_alphanumeric()))
        .map(|c| c.to_uppercase().next().unwrap_or(c));
    let Some(first) = words.next() else {
        return String::new();
    };
    let last = words.last();
    match last {
        Some(last) if last != first || display_name.split_whitespace().count() > 1 => {
            format!("{first}{last}")
        }
        _ => first.to_string(),
    }
}

enum PersonBadge {
    Number(u32),
    Glyph(FluentIcon),
    Text(String),
    Content(El),
}

/// Circular WinUI 3 `PersonPicture` identity control.
///
/// It renders a clipped custom picture when provided, then initials, and finally the Fluent
/// person silhouette. An optional small circular badge is anchored at the top-right.
pub struct PersonPicture {
    key: String,
    size: f32,
    display_name: Option<String>,
    initials: Option<String>,
    profile_picture: Option<El>,
    badge: Option<PersonBadge>,
    is_group: bool,
}

impl PersonPicture {
    pub fn new(key: impl Into<String>) -> Self {
        Self {
            key: key.into(),
            size: 96.0,
            display_name: None,
            initials: None,
            profile_picture: None,
            badge: None,
            is_group: false,
        }
    }

    pub fn size(mut self, size: f32) -> Self {
        self.size = if size.is_finite() {
            size.max(16.0)
        } else {
            96.0
        };
        self
    }

    pub fn display_name(mut self, display_name: impl Into<String>) -> Self {
        self.display_name = Some(display_name.into());
        self
    }

    pub fn initials(mut self, initials: impl Into<String>) -> Self {
        self.initials = Some(initials.into());
        self
    }

    /// Custom picture content. It is forced into the circular avatar bounds and clipped.
    pub fn profile_picture(mut self, picture: El) -> Self {
        self.profile_picture = Some(picture);
        self
    }

    pub fn badge_number(mut self, number: u32) -> Self {
        self.badge = Some(PersonBadge::Number(number));
        self
    }

    pub fn badge_glyph(mut self, glyph: FluentIcon) -> Self {
        self.badge = Some(PersonBadge::Glyph(glyph));
        self
    }

    pub fn badge_text(mut self, text: impl Into<String>) -> Self {
        self.badge = Some(PersonBadge::Text(text.into()));
        self
    }

    /// Fully custom content inside the small circular badge.
    pub fn badge_content(mut self, content: El) -> Self {
        self.badge = Some(PersonBadge::Content(content));
        self
    }

    /// Uses the group/people silhouette when there is no picture or initials.
    pub fn is_group(mut self, group: bool) -> Self {
        self.is_group = group;
        self
    }

    fn resolved_initials(&self) -> String {
        if let Some(initials) = &self.initials {
            return initials.trim().to_uppercase();
        }
        self.display_name
            .as_deref()
            .map(initials_from_display_name)
            .unwrap_or_default()
    }

    pub fn build(self, theme: &WinUiTheme) -> El {
        let size = self.size;
        let initials = self.resolved_initials();
        let accessible_name = self
            .display_name
            .clone()
            .filter(|name| !name.trim().is_empty())
            .unwrap_or_else(|| {
                if initials.is_empty() {
                    "Person".into()
                } else {
                    initials.clone()
                }
            });

        let circle = el()
            .key(key_suffix(&self.key, "circle"))
            .size(size, size)
            .center()
            .radius(size * 0.5)
            .fill(theme.colors.control_alt_fill_quarternary)
            .border(1.0, theme.colors.card_stroke_default)
            .clip_rounded(size * 0.5)
            .a11y_hidden();

        let circle = if let Some(picture) = self.profile_picture {
            circle.child(picture.w_full().h_full().center())
        } else if !initials.is_empty() {
            let glyph_size = 40.0_f32.min(size * 0.75).max(8.0);
            let initials_font = TextStyle::new(glyph_size, 600.0)
                .family(theme.fonts.sans_family())
                .lh(glyph_size * 1.2);
            circle.child(
                text(initials)
                    .font(initials_font)
                    .color(theme.colors.text_primary)
                    .truncate(),
            )
        } else {
            let icon = if self.is_group {
                FluentIcon::People
            } else {
                FluentIcon::Person
            };
            let glyph_size = 40.0_f32.min(size * 0.75).max(8.0);
            circle.child(icon.el(glyph_size, theme.colors.text_secondary))
        };

        let mut root = el()
            .key(self.key.clone())
            .role("image")
            .label(accessible_name)
            .size(size, size)
            .child(circle);

        if let Some(badge) = self.badge {
            let badge_size = (size / 3.0).clamp(12.0, 24.0);
            let mut badge_el = el()
                .key(key_suffix(&self.key, "badge"))
                .absolute(
                    size - badge_size + PERSON_PICTURE_BADGE_OUTSET,
                    -PERSON_PICTURE_BADGE_OUTSET,
                )
                .size(badge_size, badge_size)
                .center()
                .radius(badge_size * 0.5)
                .fill(theme.colors.accent_fill_default)
                .border(
                    PERSON_PICTURE_BADGE_BORDER_WIDTH,
                    theme.colors.surface_stroke_default,
                )
                .clip_rounded(badge_size * 0.5)
                .a11y_hidden();
            let fg = theme.colors.text_on_accent_primary;
            badge_el = match badge {
                PersonBadge::Number(number) => {
                    let label = if number > 99 {
                        "99+".into()
                    } else {
                        number.to_string()
                    };
                    let font = TextStyle::new((badge_size * 0.48).max(8.0), 600.0)
                        .family(theme.fonts.sans_family())
                        .lh(badge_size * 0.72);
                    badge_el.child(text(label).font(font).color(fg).truncate())
                }
                PersonBadge::Glyph(glyph) => badge_el.child(glyph.el(badge_size * 0.58, fg)),
                PersonBadge::Text(label) => {
                    let font = TextStyle::new((badge_size * 0.46).max(8.0), 600.0)
                        .family(theme.fonts.sans_family())
                        .lh(badge_size * 0.72);
                    badge_el.child(text(label).font(font).color(fg).truncate())
                }
                PersonBadge::Content(content) => badge_el.child(content),
            };
            root = root.child(badge_el);
        }
        root
    }
}
