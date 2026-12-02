//! WinUI 3 `Pivot`: optional title, 24 px SemiLight subtitle headers, animated underline,
//! and the selected item's content body.

use rune::{Color, Cursor, El, col, el, row};
use winui_tokens::{WinUiMotion, WinUiTheme};

use winui_controls_core::winui_text;

use super::{IdCallback, interactive_fill};

/// One pivot header and its page content.
#[derive(Clone)]
pub struct PivotItem {
    /// Stable application identifier passed to the selection callback.
    pub id: String,
    /// Header text.
    pub header: String,
    /// Page content shown while this pivot item is selected.
    pub content: El,
}

impl PivotItem {
    pub fn new(id: impl Into<String>, header: impl Into<String>, content: El) -> Self {
        Self {
            id: id.into(),
            header: header.into(),
            content,
        }
    }
}

/// WinUI 3 `Pivot` builder.
pub struct Pivot<S: 'static> {
    theme: WinUiTheme,
    key: String,
    title: Option<String>,
    items: Vec<PivotItem>,
    selected_id: Option<String>,
    on_select: Option<IdCallback<S>>,
}

impl<S: 'static> Pivot<S> {
    pub fn new(theme: WinUiTheme) -> Self {
        Self {
            theme,
            key: "winui-pivot".into(),
            title: None,
            items: Vec::new(),
            selected_id: None,
            on_select: None,
        }
    }

    pub fn key(mut self, key: impl Into<String>) -> Self {
        self.key = key.into();
        self
    }

    pub fn title(mut self, title: impl Into<String>) -> Self {
        self.title = Some(title.into());
        self
    }

    pub fn items(mut self, items: Vec<PivotItem>) -> Self {
        self.items = items;
        self
    }

    pub fn selected(mut self, id: impl Into<String>) -> Self {
        self.selected_id = Some(id.into());
        self
    }

    pub fn on_select(mut self, callback: impl Fn(&mut S, String) + 'static) -> Self {
        self.on_select = Some(std::rc::Rc::new(callback));
        self
    }

    fn selected_or_first(&self) -> Option<&str> {
        self.selected_id
            .as_deref()
            .or_else(|| self.items.first().map(|item| item.id.as_str()))
    }

    pub fn build(self) -> El {
        let typography = self.theme.typeface();
        let selected_id = self.selected_or_first().map(str::to_string);
        let pill_id = format!("{}-selection-pill-flight", self.key);

        let mut root = col().key(self.key.clone()).w_full().h_full().min_h(0.0);
        if let Some(title) = &self.title {
            let mut title_style = typography.body_strong;
            title_style.weight = 700.0;
            title_style.line_height = 20.0;
            root.push_child(
                el().key(format!("{}-title", self.key))
                    .w_full()
                    .ml(12.0)
                    .mt(14.0)
                    .mb(13.0)
                    .child(winui_text(
                        title.clone(),
                        title_style,
                        self.theme.colors.text_primary,
                    )),
            );
        }

        let mut headers = row()
            .key(format!("{}-headers", self.key))
            .w_full()
            .h(48.0)
            .items_end()
            .role("tablist");
        let mut selected_content = None;
        for item in &self.items {
            let selected = selected_id.as_deref() == Some(item.id.as_str());
            if selected {
                selected_content = Some(item.content.clone());
            }
            headers.push_child(self.header_element(item, selected, &pill_id));
        }

        root.push_child(headers);
        let content_key = self
            .items
            .iter()
            .find(|item| selected_id.as_deref() == Some(item.id.as_str()))
            .map_or_else(
                || format!("{}-content-empty", self.key),
                |item| format!("{}-content-{}", self.key, item.id),
            );
        root.child(
            el().key(format!("{}-content-host", self.key))
                .w_full()
                .grow(1.0)
                .min_h(0.0)
                .child(
                    el().key(content_key)
                        .w_full()
                        .h_full()
                        .child(selected_content.unwrap_or_else(el).w_full().h_full()),
                ),
        )
    }

    pub fn el(self) -> El {
        self.build()
    }

    fn header_element(&self, item: &PivotItem, selected: bool, pill_id: &str) -> El {
        let typography = self.theme.typeface();
        let ink = if selected {
            self.theme.colors.text_primary
        } else {
            self.theme.colors.text_secondary
        };
        let mut header_style = typography.subtitle;
        header_style.size = 24.0;
        header_style.weight = 350.0;
        header_style.line_height = 0.0;
        header_style.tracking = -0.025 * header_style.size;
        let pill = if selected {
            el().w_full()
                .h(3.0)
                .radius(1.5)
                .fill(self.theme.colors.accent_fill_default)
                .key(format!("{}-selection-pill", self.key))
                .matched(pill_id)
                .lead(
                    WinUiMotion::navigation_indicator_lead(),
                    WinUiMotion::navigation_indicator_trail(),
                )
                .a11y_hidden()
        } else {
            el().w_full().h(3.0).a11y_hidden()
        };
        let header = col()
            .key(format!("{}-header-{}", self.key, item.id))
            .role("tab")
            .label(item.header.clone())
            .checked(selected)
            .focusable(true)
            .press_on_return()
            .hit()
            .cursor(Cursor::Pointer)
            .h(48.0)
            .px(12.0)
            .pb(2.0)
            .items_center()
            .radius(4.0)
            .hover_group()
            .child(
                el().grow(1.0).w_full().center().child(
                    winui_text(item.header.clone(), header_style, ink)
                        .group_color(self.theme.colors.text_primary)
                        .truncate(),
                ),
            )
            .child(pill);
        let header = interactive_fill(header, &self.theme, true, Color::TRANSPARENT);
        let header = winui_controls_core::apply_focus_visual(header, &self.theme, 4.0);
        if let Some(callback) = &self.on_select {
            let callback = callback.clone();
            let id = item.id.clone();
            header.on_press(move |s: &mut S| callback(s, id.clone()))
        } else {
            header
        }
    }
}

/// Creates a [`Pivot`] builder.
pub fn pivot<S: 'static>(theme: WinUiTheme) -> Pivot<S> {
    Pivot::new(theme)
}
