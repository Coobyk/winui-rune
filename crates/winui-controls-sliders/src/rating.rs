use std::rc::Rc;

use rune::{Color, Cursor, El, LineCap, Shape, canvas, col, row};
use winui_icons::{FluentIcon, LucideIcon};
use winui_tokens::WinUiTheme;

use winui_controls_core::ControlState;
use winui_controls_core::primitives::apply_focus_visual;

use winui_controls_core::shared::{caption_text, effective_state, is_disabled, key_suffix};

/// WinUI `RatingControl` with full/half stars, optional placeholder value, and caption.
pub struct RatingControl<S> {
    key: String,
    max_rating: usize,
    value: Option<f32>,
    placeholder_value: Option<f32>,
    caption: Option<String>,
    read_only: bool,
    disabled: bool,
    visual_state: ControlState,
    on_change: Option<Rc<dyn Fn(&mut S, Option<f32>) + 'static>>,
    clear_enabled: bool,
}

impl<S: 'static> RatingControl<S> {
    pub fn new(key: impl Into<String>) -> Self {
        Self {
            key: key.into(),
            max_rating: 5,
            value: None,
            placeholder_value: None,
            caption: None,
            read_only: false,
            disabled: false,
            visual_state: ControlState::Rest,
            on_change: None,
            clear_enabled: false,
        }
    }

    pub fn max_rating(mut self, max: usize) -> Self {
        self.max_rating = max.clamp(1, 10);
        self
    }

    pub fn value(mut self, value: Option<f32>) -> Self {
        self.value = value;
        self
    }

    pub fn placeholder_value(mut self, value: Option<f32>) -> Self {
        self.placeholder_value = value;
        self
    }

    pub fn caption(mut self, caption: impl Into<String>) -> Self {
        self.caption = Some(caption.into());
        self
    }

    pub fn read_only(mut self, read_only: bool) -> Self {
        self.read_only = read_only;
        self
    }

    pub fn disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }

    pub fn state(mut self, state: ControlState) -> Self {
        self.visual_state = state;
        self
    }

    pub fn on_change(mut self, f: impl Fn(&mut S, Option<f32>) + 'static) -> Self {
        self.on_change = Some(Rc::new(f));
        self
    }

    pub fn clear_enabled(mut self, enabled: bool) -> Self {
        self.clear_enabled = enabled;
        self
    }

    pub fn build(self, theme: &WinUiTheme) -> El {
        let state = effective_state(self.visual_state, self.disabled);
        let disabled = is_disabled(state);
        let interactive = !disabled && !self.read_only;
        let shown = self
            .value
            .or(self.placeholder_value)
            .unwrap_or(0.0)
            .clamp(0.0, self.max_rating as f32);
        let filled = if disabled {
            theme.colors.accent_fill_disabled
        } else {
            theme.colors.accent_fill_default
        };
        let empty = if disabled {
            theme.colors.text_disabled
        } else {
            theme.colors.text_secondary
        };
        let interactive = interactive && self.on_change.is_some();
        // WinUI's unfilled rating star is a hairline outline (~1 px at 150%),
        // much thinner than Lucide's nominal 2-unit stroke scaled to 20 dips.
        // Stroke the same contour at a reduced width to match native ink.
        let empty_star = |size: f32, color: Color| {
            canvas(Shape::new().view_box(24.0, 24.0).stroke_svg(
                LucideIcon::Star.path_data(),
                1.0,
                LineCap::Round,
                color,
            ))
            .size(size, size)
            .a11y_hidden()
        };
        // Native RatingControl measures a 24-dip item pitch on screen (20-dip
        // star + 4-dip gap at 150% scale = 36 physical px). `rating_item_spacing`
        // is 8, which would overshoot; the painted pitch is what matters.
        let mut stars = row()
            .key(key_suffix(&self.key, "stars"))
            .gap(4.0)
            .center_y();
        for index in 0..self.max_rating {
            let star_value = index as f32 + 1.0;
            let glyph = if shown >= star_value {
                FluentIcon::StarFill.el(20.0, filled)
            } else if shown >= star_value - 0.5 {
                row()
                    .size(20.0, 20.0)
                    .center()
                    .child(empty_star(20.0, empty))
                    .child(
                        FluentIcon::StarHalf
                            .el(20.0, filled)
                            .absolute(0.0, 0.0)
                            .a11y_hidden(),
                    )
                    .a11y_hidden()
            } else {
                empty_star(20.0, empty)
            };
            let mut star = row()
                .key(format!("{}-star-{index}", self.key))
                .size(20.0, 20.0)
                .center()
                .child(glyph);
            if interactive {
                let change = self.on_change.clone();
                let current = self.value;
                let clear_enabled = self.clear_enabled;
                star = star
                    .hit()
                    .focusable(true)
                    .press_on_return()
                    .cursor(Cursor::Pointer)
                    .role("button")
                    .label(format!("{} stars", index + 1))
                    .on_press(move |s: &mut S| {
                        if let Some(change) = &change {
                            let next = if clear_enabled
                                && current.is_some_and(|v| (v - star_value).abs() < 0.01)
                            {
                                None
                            } else {
                                Some(star_value)
                            };
                            change(s, next);
                        }
                    });
            }
            stars = stars.child(star);
        }

        let mut content = row()
            .key(key_suffix(&self.key, "content"))
            .center_y()
            .gap(8.0)
            .child(stars);
        if let Some(caption) = self.caption {
            content = content.child(
                caption_text(
                    theme,
                    caption,
                    if disabled {
                        theme.colors.text_disabled
                    } else {
                        theme.colors.text_secondary
                    },
                )
                .a11y_hidden(),
            );
        }
        let mut root = col()
            .key(self.key)
            .role("slider")
            .label("Rating")
            .range_value(f64::from(shown), 0.0, self.max_rating as f64)
            .range_step(0.5)
            .child(content);
        root = apply_focus_visual(root, theme, 4.0);
        if self.read_only {
            root = root.aria_disabled(true);
        }
        root.disabled(is_disabled(state))
    }
}
