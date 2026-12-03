//! WinUI 3 AutoSuggestBox.

use std::rc::Rc;

use rune::{
    Color, Cursor, El, InputMode, Key, ScrollSpec, Span, TextEdit, Tx, col, el, rich, row, text,
};
use winui_icons::FluentIcon;
use winui_tokens::{FontPreference, WinUiMetrics, WinUiTheme};

use winui_controls_core::OverlayLayer;
use winui_controls_core::primitives::surface_flyout;

use super::input_chrome::{EditAccess, TextControl, TxCallback, subtle_icon_button};
use super::resolve_typeface;

type SuggestionCallback<S> = Rc<dyn Fn(&mut S, usize, &mut Tx)>;
type HighlightCallback<S> = Rc<dyn Fn(&mut S, Option<usize>, &mut Tx)>;

/// WinUI 3 text input with a query button and an anchored suggestion flyout.
pub struct AutoSuggestBox<S: 'static> {
    control: TextControl<S>,
    suggestions: Vec<String>,
    open: bool,
    highlighted_index: Option<usize>,
    highlight_matches: bool,
    on_query_submitted: Option<TxCallback<S>>,
    on_suggestion_chosen: Option<SuggestionCallback<S>>,
    on_highlight_change: Option<HighlightCallback<S>>,
    on_popup_dismiss: Option<TxCallback<S>>,
}

impl<S: 'static> AutoSuggestBox<S> {
    pub fn new(key: impl Into<String>, edit: &TextEdit) -> Self {
        let mut control = TextControl::new(key, edit);
        control.input_mode = InputMode::Search;
        Self {
            control,
            suggestions: Vec::new(),
            open: false,
            highlighted_index: None,
            highlight_matches: true,
            on_query_submitted: None,
            on_suggestion_chosen: None,
            on_highlight_change: None,
            on_popup_dismiss: None,
        }
    }

    pub fn suggestions<I, T>(mut self, suggestions: I) -> Self
    where
        I: IntoIterator<Item = T>,
        T: Into<String>,
    {
        self.suggestions = suggestions.into_iter().map(Into::into).collect();
        self
    }

    /// Whether the popup is open. Interactive apps own this bool and update it
    /// through query/edit/focus and dismiss callbacks.
    pub fn open(mut self, open: bool) -> Self {
        self.open = open;
        self
    }

    pub fn highlighted_index(mut self, index: Option<usize>) -> Self {
        self.highlighted_index = index;
        self
    }

    pub fn highlight_matches(mut self, highlight: bool) -> Self {
        self.highlight_matches = highlight;
        self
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

    /// Called by the trailing search button and by submitting the text field.
    pub fn on_query_submitted(mut self, f: impl Fn(&mut S, &mut Tx) + 'static) -> Self {
        self.on_query_submitted = Some(Rc::new(f));
        self
    }

    /// Called with the chosen row index after the built-in choice path writes
    /// the suggestion back into the bound edit model when one is available.
    pub fn on_suggestion_chosen(mut self, f: impl Fn(&mut S, usize, &mut Tx) + 'static) -> Self {
        self.on_suggestion_chosen = Some(Rc::new(f));
        self
    }

    pub fn on_highlight_change(
        mut self,
        f: impl Fn(&mut S, Option<usize>, &mut Tx) + 'static,
    ) -> Self {
        self.on_highlight_change = Some(Rc::new(f));
        self
    }

    /// Called by the transparent light-dismiss scrim. Use it to set the state
    /// backing [`open`](Self::open) to false.
    pub fn on_popup_dismiss(mut self, f: impl Fn(&mut S, &mut Tx) + 'static) -> Self {
        self.on_popup_dismiss = Some(Rc::new(f));
        self
    }

    fn prepare_control(mut self, theme: &WinUiTheme) -> Self {
        let enabled = !self.control.disabled && !self.control.read_only;
        if let Some(query) = self.on_query_submitted.clone() {
            self.control.submit_handlers.insert(0, query);
        }

        if let Some(index) = self
            .highlighted_index
            .filter(|index| *index < self.suggestions.len())
        {
            self.control.active_descendant =
                Some(format!("{}-suggestion-{index}", self.control.key));
        }

        let key_base = self.control.key.clone();
        let key_open = self.open;
        let key_suggestions = self.suggestions.clone();
        let key_highlighted = self.highlighted_index;
        let key_access = self.control.on_edit.clone();
        let key_chosen = self.on_suggestion_chosen.clone();
        let key_highlight = self.on_highlight_change.clone();
        let key_dismiss = self.on_popup_dismiss.clone();
        self.control.input_key_handlers.insert(
            0,
            Rc::new(move |s: &mut S, ev: &rune::KeyEvent, tx: &mut Tx| {
                if ev.mods.shift || ev.mods.ctrl || ev.mods.alt || ev.mods.cmd {
                    return false;
                }
                let len = key_suggestions.len();
                if len == 0 {
                    return false;
                }
                match ev.key {
                    Key::Down if key_open => {
                        let next = match key_highlighted {
                            Some(index) if index + 1 < len => index + 1,
                            Some(index) => index,
                            None => 0,
                        };
                        if key_highlighted != Some(next) {
                            if let Some(on_highlight) = &key_highlight {
                                on_highlight(s, Some(next), tx);
                            }
                            tx.scroll_into_view_in(
                                format!("{key_base}-suggestion-items"),
                                format!("{key_base}-suggestion-{next}"),
                            );
                        }
                        true
                    }
                    Key::Up if key_open => {
                        let next = match key_highlighted {
                            Some(index) if index > 0 => index - 1,
                            Some(index) => index,
                            None => len - 1,
                        };
                        if key_highlighted != Some(next) {
                            if let Some(on_highlight) = &key_highlight {
                                on_highlight(s, Some(next), tx);
                            }
                            tx.scroll_into_view_in(
                                format!("{key_base}-suggestion-items"),
                                format!("{key_base}-suggestion-{next}"),
                            );
                        }
                        true
                    }
                    Key::Enter if key_open => {
                        let Some(index) = key_highlighted.filter(|index| *index < len) else {
                            return false;
                        };
                        choose_suggestion(
                            s,
                            tx,
                            &key_access,
                            &key_chosen,
                            index,
                            key_suggestions[index].clone(),
                        );
                        true
                    }
                    Key::Escape if key_open => {
                        if let Some(dismiss) = &key_dismiss {
                            dismiss(s, tx);
                        }
                        true
                    }
                    _ => false,
                }
            }),
        );

        self.control.trailing.push(
            subtle_icon_button(
                format!("{}-query", self.control.key),
                FluentIcon::Search,
                12.0,
                32.0,
                28.0,
                theme,
                enabled,
                "Submit query",
                self.on_query_submitted.clone(),
            )
            .ml(2.0)
            .mr(4.0),
        );
        self
    }

    fn suggestion_row(&self, theme: &WinUiTheme, index: usize, suggestion: &str) -> El {
        let metrics = WinUiMetrics::default();
        let key = format!("{}-suggestion-{index}", self.control.key);
        let typeface = resolve_typeface(self.control.fonts, theme);
        let content = if self.highlight_matches {
            highlighted_suggestion(suggestion, &self.control.edit.text, theme, typeface.body)
        } else {
            text(suggestion)
                .font(typeface.body)
                .color(theme.colors.text_primary)
        };

        let access = self.control.on_edit.clone();
        let chosen = self.on_suggestion_chosen.clone();
        let chosen_text = suggestion.to_owned();
        let on_press: TxCallback<S> = Rc::new(move |s: &mut S, tx: &mut Tx| {
            choose_suggestion(s, tx, &access, &chosen, index, chosen_text.clone());
        });
        let highlighted = self.highlighted_index == Some(index);

        row()
            .key(key)
            .role("option")
            .label(suggestion)
            .w_full()
            .min_h(36.0)
            .px(metrics.combo_item_padding.left)
            .py(metrics.combo_item_padding.top)
            .items_center()
            .radius(metrics.combo_item_radius)
            .fill(if highlighted {
                theme.colors.subtle_fill_secondary
            } else {
                Color::TRANSPARENT
            })
            .hover_fill(theme.colors.subtle_fill_secondary)
            .press_fill(theme.colors.subtle_fill_tertiary)
            .hit()
            .focusable(true)
            .cursor(Cursor::Pointer)
            .on_press_tx(move |s: &mut S, tx: &mut Tx| on_press(s, tx))
            .child(content)
    }

    fn mount_popup(&self, theme: &WinUiTheme, overlay: &mut OverlayLayer) {
        if !self.open || self.suggestions.is_empty() || self.control.disabled {
            return;
        }
        let base = self.control.key.clone();
        // Transient light-dismiss layer (not modal: the popup is its sibling,
        // and a modal would make the popup itself inert). Pointer, hover and
        // wheel events pass focus semantics below while the layer catches the
        // outside press.
        let dismiss = self.on_popup_dismiss.clone();
        overlay.push(
            el().key(format!("{base}-suggestions-scrim"))
                .absolute(0.0, 0.0)
                .w_full()
                .h_full()
                .fill(Color::TRANSPARENT)
                .hit()
                .press_focuses_below()
                .hover_passes_below()
                .wheel_dismiss_below(true)
                .a11y_hidden()
                .on_press_tx(move |s: &mut S, tx: &mut Tx| {
                    if let Some(dismiss) = &dismiss {
                        dismiss(s, tx);
                    }
                }),
        );

        let mut items = col()
            .key(format!("{base}-suggestion-items"))
            .padding(4.0)
            .gap(2.0)
            .w_full()
            .min_h(0.0)
            .max_h(374.0)
            .scroll(ScrollSpec::default());
        for (index, suggestion) in self.suggestions.iter().enumerate() {
            items.push_child(self.suggestion_row(theme, index, suggestion));
        }

        // WinUI sizes the suggestion popup exactly to the input's laid-out
        // width. Rune's anchored overlays at this revision cannot read the
        // anchor's laid-out width (they lay out in a separate window-level
        // subtree), so exact coupling is only possible when the app passes an
        // explicit `.width(..)`; without one the intrinsic row width applies,
        // floored to the text-control minimum.
        let width = self.control.width;
        let mut popup = surface_flyout(theme)
            .key(format!("{base}-suggestions"))
            .anchored_fit(&base, rune::Side::Bottom, rune::Align::Start, 4.0)
            .anchored_round()
            .max_h(374.0)
            .min_w(width.unwrap_or(WinUiMetrics::default().text_control_min_width))
            .role("listbox")
            .label(format!("{base} suggestions"));
        if let Some(width) = width {
            popup = popup.w(width);
        }
        popup.push_child(items);
        overlay.push(popup);
    }

    pub fn build(self, theme: &WinUiTheme) -> El {
        self.prepare_control(theme).control.build(theme)
    }

    /// Builds the input and, when open, mounts the light-dismiss scrim and
    /// anchored suggestion flyout into `overlay`.
    pub fn build_with_overlay(mut self, theme: &WinUiTheme, overlay: &mut OverlayLayer) -> El {
        self = self.prepare_control(theme);
        self.mount_popup(theme, overlay);
        self.control.build(theme)
    }

    pub fn el(self, theme: &WinUiTheme) -> El {
        self.build(theme)
    }
}

fn choose_suggestion<S: 'static>(
    s: &mut S,
    tx: &mut Tx,
    access: &Option<EditAccess<S>>,
    chosen: &Option<SuggestionCallback<S>>,
    index: usize,
    text: String,
) {
    if let Some(access) = access {
        access(s).replace_text(text);
    }
    if let Some(chosen) = chosen {
        chosen(s, index, tx);
    }
}

fn highlighted_suggestion(
    suggestion: &str,
    query: &str,
    theme: &WinUiTheme,
    style: rune::TextStyle,
) -> El {
    let trimmed = query.trim();
    if trimmed.is_empty() {
        return text(suggestion)
            .font(style)
            .color(theme.colors.text_primary);
    }
    let Some((start, end)) = highlight_match_range(suggestion, trimmed) else {
        return text(suggestion)
            .font(style)
            .color(theme.colors.text_primary);
    };
    rich(
        suggestion,
        vec![
            Span::new(start, end)
                .bold()
                .color(theme.colors.text_primary),
        ],
    )
    .font(style)
    .color(theme.colors.text_secondary)
}

pub(crate) fn highlight_match_range(suggestion: &str, query: &str) -> Option<(usize, usize)> {
    let query = query.trim();
    if query.is_empty() {
        return None;
    }

    let mut lower = String::new();
    let mut owners = Vec::with_capacity(suggestion.len());
    for (original_start, ch) in suggestion.char_indices() {
        let original_end = original_start + ch.len_utf8();
        let lower_start = lower.len();
        lower.extend(ch.to_lowercase());
        for _ in lower_start..lower.len() {
            owners.push((original_start, original_end));
        }
    }

    let needle = query.to_lowercase();
    let start = lower.find(&needle)?;
    let end = start + needle.len();
    if start == end || end > owners.len() {
        return None;
    }
    let (original_start, _) = owners[start];
    let (_, original_end) = owners[end - 1];
    Some((original_start, original_end))
}

/// Convenience constructor for a WinUI [`AutoSuggestBox`].
pub fn auto_suggest_box<S: 'static>(key: impl Into<String>, edit: &TextEdit) -> AutoSuggestBox<S> {
    AutoSuggestBox::new(key, edit)
}
