//! WinUI 3 RichTextBlock and RichEditBox.

use std::rc::Rc;

use rune::{
    Align, Color, Cursor, El, Mark, RichStyle, Span, TextEdit, Tx, col, el, rich, row, text,
};
use winui_icons::FluentIcon;
use winui_tokens::{FontPreference, WinUiTheme};

use super::input_chrome::TextControl;
use super::text_block::{TextStyleVariant, TextTone};
use super::{resolve_fonts, resolve_typeface};

/// One styled run in a [`RichTextBlock`]. Helpers cover the common WinUI text
/// treatments and can be refined with [`color`](Self::color),
/// [`weight`](Self::weight), and [`background`](Self::background).
#[derive(Clone, Debug, PartialEq)]
pub struct RichRun {
    pub text: String,
    pub weight: Option<f32>,
    pub italic: bool,
    pub mono: bool,
    pub accent: bool,
    pub muted: bool,
    pub underline: bool,
    pub color: Option<Color>,
    pub background: Option<(Color, f32)>,
}

impl RichRun {
    pub fn plain(text: impl Into<String>) -> Self {
        Self {
            text: text.into(),
            weight: None,
            italic: false,
            mono: false,
            accent: false,
            muted: false,
            underline: false,
            color: None,
            background: None,
        }
    }

    pub fn strong(text: impl Into<String>) -> Self {
        Self::plain(text).weight(600.0)
    }

    pub fn italic(text: impl Into<String>) -> Self {
        let mut run = Self::plain(text);
        run.italic = true;
        run
    }

    pub fn accent(text: impl Into<String>) -> Self {
        let mut run = Self::plain(text);
        run.accent = true;
        run
    }

    pub fn code(text: impl Into<String>) -> Self {
        let mut run = Self::plain(text);
        run.mono = true;
        run
    }

    pub fn muted(text: impl Into<String>) -> Self {
        let mut run = Self::plain(text);
        run.muted = true;
        run
    }

    pub fn underline(text: impl Into<String>) -> Self {
        let mut run = Self::plain(text);
        run.underline = true;
        run
    }

    pub fn weight(mut self, weight: f32) -> Self {
        self.weight = Some(weight);
        self
    }

    pub fn color(mut self, color: Color) -> Self {
        self.color = Some(color);
        self
    }

    pub fn background(mut self, color: Color, padding: f32) -> Self {
        self.background = Some((color, padding));
        self
    }
}

/// Rich, read-only WinUI text composed from semantic [`RichRun`]s.
#[derive(Clone, Debug)]
pub struct RichTextBlock {
    runs: Vec<RichRun>,
    variant: TextStyleVariant,
    tone: TextTone,
    fonts: Option<FontPreference>,
    wrap: bool,
    truncate: bool,
    align: Option<Align>,
    max_lines: Option<usize>,
    key: Option<String>,
}

impl RichTextBlock {
    pub fn new() -> Self {
        Self {
            runs: Vec::new(),
            variant: TextStyleVariant::default(),
            tone: TextTone::default(),
            fonts: None,
            wrap: true,
            truncate: false,
            align: None,
            max_lines: None,
            key: None,
        }
    }

    pub fn from_runs(runs: impl IntoIterator<Item = RichRun>) -> Self {
        Self::new().runs(runs)
    }

    pub fn runs(mut self, runs: impl IntoIterator<Item = RichRun>) -> Self {
        self.runs = runs.into_iter().collect();
        self
    }

    pub fn run(mut self, run: RichRun) -> Self {
        self.runs.push(run);
        self
    }

    pub fn plain(self, text: impl Into<String>) -> Self {
        self.run(RichRun::plain(text))
    }

    pub fn strong(self, text: impl Into<String>) -> Self {
        self.run(RichRun::strong(text))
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
        self.wrap = false;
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

    pub fn build(self, theme: &WinUiTheme) -> El {
        let base_color = self.tone.color(theme);
        let mut content = String::new();
        let mut spans = Vec::new();
        for run in self.runs {
            let start = content.len();
            content.push_str(&run.text);
            let end = content.len();
            if start == end {
                continue;
            }

            let color = run.color.or(if run.accent {
                Some(theme.colors.accent_text_primary)
            } else if run.muted {
                Some(theme.colors.text_secondary)
            } else {
                None
            });
            let mut span = Span::new(start, end);
            if let Some(weight) = run.weight {
                span = span.weight(weight);
            }
            if run.italic {
                span = span.italic();
            }
            if run.mono {
                span = span.mono();
            }
            if let Some(color) = color {
                span = span.color(color);
            }
            if run.underline {
                span = span.underline(color.unwrap_or(base_color));
            }
            if let Some((bg, pad)) = run.background.or(run
                .mono
                .then_some((theme.colors.control_alt_fill_tertiary, 2.0)))
            {
                span = span.bg(bg, pad);
            }
            if span != Span::new(start, end) {
                spans.push(span);
            }
        }

        let fonts = resolve_fonts(self.fonts, theme);
        let mut element = rich(content, spans)
            .font(self.variant.style(fonts))
            .color(base_color);
        if let Some(key) = self.key {
            element = element.key(key);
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

    pub fn el(self, theme: &WinUiTheme) -> El {
        self.build(theme)
    }
}

impl Default for RichTextBlock {
    fn default() -> Self {
        Self::new()
    }
}

/// Multiline WinUI rich-text editing surface with TextBox chrome and an
/// optional compact formatting bar.
pub struct RichEditBox<S: 'static> {
    control: TextControl<S>,
    formatting_bar: bool,
}

impl<S: 'static> RichEditBox<S> {
    pub fn new(key: impl Into<String>, edit: &TextEdit) -> Self {
        let rich_edit = if edit.is_rich() {
            edit.clone()
        } else {
            edit.clone().rich()
        };
        let mut control = TextControl::new(key, &rich_edit);
        control.multiline = true;
        control.min_height = Some(96.0);
        Self {
            control,
            formatting_bar: false,
        }
    }

    pub fn header(mut self, header: impl Into<String>) -> Self {
        self.control.header = Some(header.into());
        self
    }

    pub fn description(mut self, description: impl Into<String>) -> Self {
        self.control.description = Some(description.into());
        self
    }

    pub fn placeholder(mut self, placeholder: impl Into<String>) -> Self {
        self.control.placeholder = Some(placeholder.into());
        self
    }

    pub fn fonts(mut self, fonts: FontPreference) -> Self {
        self.control.fonts = Some(fonts);
        self
    }

    pub fn formatting_bar(mut self, enabled: bool) -> Self {
        self.formatting_bar = enabled;
        self
    }

    pub fn focused(mut self, focused: bool) -> Self {
        self.control.focused = focused;
        self
    }

    /// Hides Rune's caret so the application can draw its own — pair with
    /// [`crate::blinking_caret`] for WinUI's ~530 ms blink. The caret position is
    /// read from [`rune::Cx::caret`] keyed by this control's key.
    pub fn external_caret(mut self, external: bool) -> Self {
        self.control.external_caret = external;
        self
    }

    pub fn disabled(mut self, disabled: bool) -> Self {
        self.control.disabled = disabled;
        self
    }

    pub fn read_only(mut self, read_only: bool) -> Self {
        self.control.read_only = read_only;
        self
    }

    pub fn required(mut self, required: bool) -> Self {
        self.control.required = required;
        self
    }

    pub fn width(mut self, width: f32) -> Self {
        self.control.width = Some(width);
        self
    }

    pub fn min_width(mut self, width: f32) -> Self {
        self.control.min_width = width;
        self
    }

    pub fn min_height(mut self, height: f32) -> Self {
        self.control.min_height = Some(height);
        self
    }

    pub fn spellcheck(mut self, enabled: bool) -> Self {
        self.control.spellcheck = Some(enabled);
        self
    }

    pub fn label(mut self, label: impl Into<String>) -> Self {
        self.control.a11y_label = Some(label.into());
        self
    }

    pub fn on_edit(
        mut self,
        access: impl for<'a> Fn(&'a mut S) -> &'a mut TextEdit + 'static,
    ) -> Self {
        self.control.on_edit = Some(Rc::new(access));
        self
    }

    pub fn on_input_change(mut self, f: impl Fn(&mut S, &mut Tx) + 'static) -> Self {
        self.control.input_change_handlers.push(Rc::new(f));
        self
    }

    pub fn on_focus_within_change(mut self, f: impl Fn(&mut S, bool, &mut Tx) + 'static) -> Self {
        self.control.on_focus_within = Some(Rc::new(f));
        self
    }

    pub fn build(mut self, theme: &WinUiTheme) -> El {
        self.control.rich_style = Some(RichStyle {
            code_fg: Some(theme.colors.text_primary),
            code_bg: theme.colors.control_alt_fill_tertiary,
            code_block_bg: theme.colors.control_alt_fill_secondary,
            link: theme.colors.accent_text_primary,
            quote_bar: theme.colors.control_strong_stroke_default,
            marker: Some(theme.colors.text_secondary),
        });
        let key = self.control.key.clone();
        let bar = self.formatting_bar.then(|| self.format_bar(theme, &key));
        let control = self.control.build(theme);
        let Some(bar) = bar else {
            return control;
        };

        col()
            .key(format!("{key}-richedit-root"))
            .w_full()
            .gap(6.0)
            .child(bar)
            .child(control)
    }

    fn format_bar(&self, theme: &WinUiTheme, key: &str) -> El {
        let edit = &self.control.edit;
        row()
            .key(format!("{key}-format-bar"))
            .h(28.0)
            .gap(2.0)
            .items_center()
            .child(self.format_button(
                theme,
                key,
                "bold",
                "B",
                Mark::Bold,
                edit.has_mark(&Mark::Bold),
            ))
            .child(self.format_button(
                theme,
                key,
                "italic",
                "I",
                Mark::Italic,
                edit.has_mark(&Mark::Italic),
            ))
            .child(self.format_button(
                theme,
                key,
                "underline",
                "U",
                Mark::Underline,
                edit.has_mark(&Mark::Underline),
            ))
            .child(self.format_icon_button(
                theme,
                key,
                "code",
                Mark::Code,
                edit.has_mark(&Mark::Code),
            ))
    }

    fn format_button(
        &self,
        theme: &WinUiTheme,
        key: &str,
        name: &str,
        label: &'static str,
        mark: Mark,
        active: bool,
    ) -> El {
        let typeface = resolve_typeface(self.control.fonts, theme);
        let style = match name {
            "bold" => typeface.body_strong,
            "italic" => typeface.body.italic(),
            _ => typeface.body,
        };
        let content = if name == "underline" {
            rich(
                label,
                vec![Span::new(0, label.len()).underline(theme.colors.text_primary)],
            )
            .font(style)
            .color(theme.colors.text_primary)
        } else {
            text(label).font(style).color(theme.colors.text_primary)
        };
        self.format_button_shell(theme, key, name, label, mark, active, content)
    }

    fn format_icon_button(
        &self,
        theme: &WinUiTheme,
        key: &str,
        name: &str,
        mark: Mark,
        active: bool,
    ) -> El {
        self.format_button_shell(
            theme,
            key,
            name,
            "Toggle code",
            mark,
            active,
            FluentIcon::Code.el(12.0, theme.colors.text_primary),
        )
    }

    fn format_button_shell(
        &self,
        theme: &WinUiTheme,
        key: &str,
        name: &str,
        label: &'static str,
        mark: Mark,
        active: bool,
        content: El,
    ) -> El {
        let enabled =
            !self.control.disabled && !self.control.read_only && self.control.on_edit.is_some();
        let access = self.control.on_edit.clone();
        let fill = if active {
            theme.colors.subtle_fill_secondary
        } else {
            Color::TRANSPARENT
        };
        let mut button = el()
            .key(format!("{key}-format-{name}"))
            .role("button")
            .label(label)
            .checked(active)
            .size(28.0, 24.0)
            .center()
            .radius(3.0)
            .fill(fill)
            .child(content);
        if enabled {
            button = button
                .hit()
                .focusable(true)
                .cursor(Cursor::Pointer)
                .hover_fill(theme.colors.subtle_fill_secondary)
                .press_fill(theme.colors.subtle_fill_tertiary)
                .on_press(move |s: &mut S| {
                    if let Some(access) = &access {
                        access(s).toggle_mark(mark.clone());
                    }
                });
        } else {
            button = button.disabled(true).focusable(false);
        }
        button
    }

    pub fn el(self, theme: &WinUiTheme) -> El {
        self.build(theme)
    }
}

/// Convenience constructor for a read-only rich text block.
pub fn rich_text_block() -> RichTextBlock {
    RichTextBlock::new()
}

/// Convenience constructor for a WinUI [`RichEditBox`].
pub fn rich_edit_box<S: 'static>(key: impl Into<String>, edit: &TextEdit) -> RichEditBox<S> {
    RichEditBox::new(key, edit)
}
