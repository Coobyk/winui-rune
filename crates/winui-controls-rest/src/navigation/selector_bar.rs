//! WinUI 3 `SelectorBar` with the animated 16 x 3 accent selection pill.

use rune::{Cursor, El, col, el, row};
use winui_tokens::{WinUiMetrics, WinUiTheme};

use winui_controls_core::{IconSource, selection_pill_horizontal, winui_text};

use super::IdCallback;

/// One item in a [`SelectorBar`].
#[derive(Clone, Debug, PartialEq)]
pub struct SelectorBarItem {
    /// Stable application identifier passed to the selection callback.
    pub id: String,
    /// Display text.
    pub text: String,
    /// Optional leading icon.
    pub icon: Option<IconSource>,
    /// Whether the item is interactive.
    pub enabled: bool,
}

impl SelectorBarItem {
    pub fn new(id: impl Into<String>, text: impl Into<String>) -> Self {
        Self {
            id: id.into(),
            text: text.into(),
            icon: None,
            enabled: true,
        }
    }

    pub fn icon(mut self, icon: IconSource) -> Self {
        self.icon = Some(icon);
        self
    }

    pub fn enabled(mut self, enabled: bool) -> Self {
        self.enabled = enabled;
        self
    }
}

/// WinUI 3 `SelectorBar` builder.
pub struct SelectorBar<S: 'static> {
    theme: WinUiTheme,
    key: String,
    items: Vec<SelectorBarItem>,
    selected_id: Option<String>,
    on_select: Option<IdCallback<S>>,
}

impl<S: 'static> SelectorBar<S> {
    pub fn new(theme: WinUiTheme) -> Self {
        Self {
            theme,
            key: "winui-selector-bar".into(),
            items: Vec::new(),
            selected_id: None,
            on_select: None,
        }
    }

    pub fn key(mut self, key: impl Into<String>) -> Self {
        self.key = key.into();
        self
    }

    pub fn items(mut self, items: Vec<SelectorBarItem>) -> Self {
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
        let selected_id = self.selected_or_first().map(str::to_string);
        let pill_id = format!("{}-selection-pill-flight", self.key);
        let mut bar = row()
            .key(self.key.clone())
            .h(48.0)
            .py(4.0)
            .center_y()
            .role("tablist");

        for item in &self.items {
            let selected = selected_id.as_deref() == Some(item.id.as_str());
            bar.push_child(self.item_element(item, selected, &pill_id));
        }
        bar
    }

    pub fn el(self) -> El {
        self.build()
    }

    fn item_element(&self, item: &SelectorBarItem, selected: bool, pill_id: &str) -> El {
        let metrics = WinUiMetrics::default();
        let typography = self.theme.typeface();
        let ink = if !item.enabled {
            self.theme.colors.text_disabled
        } else if selected {
            self.theme.colors.text_primary
        } else {
            self.theme.colors.text_secondary
        };
        let style = typography.body;

        let mut content = row()
            .h(20.0)
            .center_y()
            .gap(metrics.selector_bar_item_spacing);
        if let Some(icon) = item.icon {
            content.push_child(
                icon.el(16.0 * metrics.selector_bar_icon_scale, ink)
                    .group_color(if item.enabled {
                        self.theme.colors.text_primary
                    } else {
                        self.theme.colors.text_disabled
                    }),
            );
        }
        content.push_child(
            winui_text(item.text.clone(), style, ink)
                .group_color(if item.enabled {
                    self.theme.colors.text_primary
                } else {
                    self.theme.colors.text_disabled
                })
                .truncate(),
        );
        let content = el()
            .h(37.0)
            .px(12.0)
            .pt(10.0)
            .pb(7.0)
            .center()
            .child(content);

        let pill = if selected {
            selection_pill_horizontal(&self.theme, 16.0, Some(pill_id))
                .key(format!("{}-selection-pill", self.key))
        } else {
            el().size(16.0, 3.0).a11y_hidden()
        };

        let button = col()
            .key(format!("{}-item-{}", self.key, item.id))
            .role("tab")
            .label(item.text.clone())
            .checked(selected)
            .focusable(item.enabled)
            .press_on_return()
            .hit()
            .cursor(Cursor::Pointer)
            .h(40.0)
            .items_center()
            .radius(4.0)
            .hover_group()
            .press_color(self.theme.colors.text_tertiary)
            .child(content)
            .child(pill);
        let button = winui_controls_core::apply_focus_visual(button, &self.theme, 4.0);
        let button = if item.enabled {
            button
        } else {
            button.disabled(true)
        };
        if !item.enabled {
            return button;
        }
        if let Some(callback) = &self.on_select {
            let callback = callback.clone();
            let id = item.id.clone();
            button.on_press(move |s: &mut S| callback(s, id.clone()))
        } else {
            button
        }
    }
}

/// Creates a [`SelectorBar`] builder.
pub fn selector_bar<S: 'static>(theme: WinUiTheme) -> SelectorBar<S> {
    SelectorBar::new(theme)
}
