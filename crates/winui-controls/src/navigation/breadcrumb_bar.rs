//! WinUI 3 `BreadcrumbBar`.

use rune::{Color, Cursor, El, el, row};
use winui_icons::FluentIcon;
use winui_tokens::{WinUiTheme, WinUiType};

use crate::winui_text;

use super::{IndexCallback, interactive_fill};

/// Horizontal WinUI 3 breadcrumb trail.
///
/// Every item before the final current item is interactive. The current item uses the strong
/// body style and does not invoke the click callback.
pub struct BreadcrumbBar<S: 'static> {
    theme: WinUiTheme,
    key: String,
    items: Vec<String>,
    on_item_clicked: Option<IndexCallback<S>>,
}

impl<S: 'static> BreadcrumbBar<S> {
    pub fn new(theme: WinUiTheme) -> Self {
        Self {
            theme,
            key: "winui-breadcrumb-bar".into(),
            items: Vec::new(),
            on_item_clicked: None,
        }
    }

    pub fn key(mut self, key: impl Into<String>) -> Self {
        self.key = key.into();
        self
    }

    pub fn items(mut self, items: Vec<String>) -> Self {
        self.items = items;
        self
    }

    pub fn on_item_clicked(mut self, callback: impl Fn(&mut S, usize) + 'static) -> Self {
        self.on_item_clicked = Some(std::rc::Rc::new(callback));
        self
    }

    pub fn build(self) -> El {
        let typography = WinUiType::medeo();
        let mut bar = row()
            .key(self.key.clone())
            .h(26.0)
            .center_y()
            .gap(2.0)
            .role("navigation");

        for (index, item) in self.items.iter().enumerate() {
            let current = index + 1 == self.items.len();
            if index > 0 {
                bar.push_child(
                    el().size(16.0, 20.0)
                        .center()
                        .child(FluentIcon::ChevronRight.el(10.0, self.theme.colors.text_secondary))
                        .a11y_hidden(),
                );
            }

            if current {
                bar.push_child(
                    el().key(format!("{}-item-{index}", self.key))
                        .h(26.0)
                        .px(1.0)
                        .py(3.0)
                        .center()
                        .child(winui_text(
                            item.clone(),
                            typography.body_strong,
                            self.theme.colors.text_primary,
                        )),
                );
            } else {
                let text = winui_text(
                    item.clone(),
                    typography.body,
                    self.theme.colors.text_secondary,
                )
                .group_color(self.theme.colors.text_primary);
                let button = row()
                    .key(format!("{}-item-{index}", self.key))
                    .role("button")
                    .label(item.clone())
                    .focusable(true)
                    .press_on_return()
                    .hit()
                    .cursor(Cursor::Pointer)
                    .h(26.0)
                    .px(1.0)
                    .center_y()
                    .radius(4.0)
                    .hover_group()
                    .child(text);
                let button = interactive_fill(button, &self.theme, true, Color::TRANSPARENT);
                let button = crate::apply_focus_visual(button, &self.theme, 4.0);
                let button = if let Some(callback) = &self.on_item_clicked {
                    let callback = callback.clone();
                    button.on_press(move |s: &mut S| callback(s, index))
                } else {
                    button
                };
                bar.push_child(button);
            }
        }
        bar
    }

    pub fn el(self) -> El {
        self.build()
    }
}

/// Creates a [`BreadcrumbBar`] builder.
pub fn breadcrumb_bar<S: 'static>(theme: WinUiTheme) -> BreadcrumbBar<S> {
    BreadcrumbBar::new(theme)
}
