//! WinUI 3 `TabView` tab strip and seamless content surface.

use rune::{Color, Cursor, El, col, el, row};
use winui_icons::FluentIcon;
use winui_tokens::{ElevationLevel, WinUiMetrics, WinUiTheme};

use winui_controls_core::{IconSource, apply_elevation_shadow, divider_v, winui_text};

use super::{IdCallback, PressCallback, interactive_fill, small_subtle_button};

/// One tab in a [`TabView`].
#[derive(Clone, Debug, PartialEq)]
pub struct TabItem {
    /// Stable application identifier passed to selection and close callbacks.
    pub id: String,
    /// Tab header text.
    pub header: String,
    /// Optional leading icon.
    pub icon: Option<IconSource>,
    /// Whether the trailing close button is shown.
    pub closable: bool,
}

impl TabItem {
    pub fn new(id: impl Into<String>, header: impl Into<String>) -> Self {
        Self {
            id: id.into(),
            header: header.into(),
            icon: None,
            closable: true,
        }
    }

    pub fn icon(mut self, icon: IconSource) -> Self {
        self.icon = Some(icon);
        self
    }

    pub fn closable(mut self, closable: bool) -> Self {
        self.closable = closable;
        self
    }
}

fn selected_tab_fill(theme: &WinUiTheme) -> Color {
    if theme.mode.is_high_contrast() {
        theme.colors.solid_bg_tertiary
    } else if theme.mode.is_dark() {
        rune::color::hex("#272727").unwrap_or(theme.colors.solid_bg_tertiary)
    } else {
        rune::color::hex("#F9F9F9").unwrap_or(theme.colors.solid_bg_tertiary)
    }
}

/// WinUI 3 `TabView` builder.
///
/// The strip is 40 px tall: WinUI's 32 px tab item height below an 8 px top margin. Tabs share
/// available width between 100 and 240 px, the selected tab rounds only its top corners, and the
/// content surface uses the same fill so the selected tab visually becomes the page.
pub struct TabView<S: 'static> {
    theme: WinUiTheme,
    key: String,
    tabs: Vec<TabItem>,
    selected_id: Option<String>,
    show_add_button: bool,
    leading: Option<El>,
    trailing: Option<El>,
    content: Option<El>,
    on_select: Option<IdCallback<S>>,
    on_close: Option<IdCallback<S>>,
    on_add: Option<PressCallback<S>>,
}

impl<S: 'static> TabView<S> {
    pub fn new(theme: WinUiTheme) -> Self {
        Self {
            theme,
            key: "winui-tab-view".into(),
            tabs: Vec::new(),
            selected_id: None,
            show_add_button: false,
            leading: None,
            trailing: None,
            content: None,
            on_select: None,
            on_close: None,
            on_add: None,
        }
    }

    pub fn key(mut self, key: impl Into<String>) -> Self {
        self.key = key.into();
        self
    }

    pub fn tabs(mut self, tabs: Vec<TabItem>) -> Self {
        self.tabs = tabs;
        self
    }

    pub fn selected(mut self, id: impl Into<String>) -> Self {
        self.selected_id = Some(id.into());
        self
    }

    pub fn add_button(mut self, visible: bool) -> Self {
        self.show_add_button = visible;
        self
    }

    pub fn leading_content(mut self, content: El) -> Self {
        self.leading = Some(content);
        self
    }

    pub fn trailing_content(mut self, content: El) -> Self {
        self.trailing = Some(content);
        self
    }

    pub fn content(mut self, content: El) -> Self {
        self.content = Some(content);
        self
    }

    pub fn on_select(mut self, callback: impl Fn(&mut S, String) + 'static) -> Self {
        self.on_select = Some(std::rc::Rc::new(callback));
        self
    }

    pub fn on_close(mut self, callback: impl Fn(&mut S, String) + 'static) -> Self {
        self.on_close = Some(std::rc::Rc::new(callback));
        self
    }

    pub fn on_add(mut self, callback: impl Fn(&mut S) + 'static) -> Self {
        self.on_add = Some(std::rc::Rc::new(callback));
        self
    }

    fn selected_or_first(&self) -> Option<&str> {
        self.selected_id
            .as_deref()
            .or_else(|| self.tabs.first().map(|tab| tab.id.as_str()))
    }

    pub fn build(self) -> El {
        let metrics = WinUiMetrics::default();
        let item_h = metrics.tab_item_min_height;
        let theme = self.theme;
        let selected_id = self.selected_or_first().map(str::to_string);

        let mut strip = row()
            .key(format!("{}-strip", self.key))
            .w_full()
            .h(metrics.tab_item_min_height + 8.0)
            .pt(8.0)
            .items_end();

        strip.push_child(
            el().key(format!("{}-bottom-seam", self.key))
                .pin(Some(0.0), None, Some(0.0), Some(0.0))
                .h(1.0)
                .fill(Color::TRANSPARENT)
                .a11y_hidden(),
        );

        if let Some(leading) = self.leading.clone() {
            strip.push_child(el().h(item_h).center_y().child(leading));
        }

        let mut items = row()
            .key(format!("{}-items", self.key))
            .grow(1.0)
            .min_w(0.0)
            .h(item_h)
            .items_end()
            .pl(9.0)
            .pr(9.0)
            .scroll_x();
        for index in 0..self.tabs.len() {
            let tab = &self.tabs[index];
            let selected = selected_id.as_deref() == Some(tab.id.as_str());
            items.push_child(self.tab_element(tab, selected));
            if index + 1 < self.tabs.len() {
                let next_selected =
                    selected_id.as_deref() == Some(self.tabs[index + 1].id.as_str());
                if !selected && !next_selected {
                    items.push_child(
                        el().key(format!("{}-divider-{index}", self.key))
                            .w(1.0)
                            .h(16.0)
                            .mb(8.0)
                            .child(divider_v(&theme).h(16.0))
                            .a11y_hidden(),
                    );
                }
            }
        }
        strip.push_child(items);

        if self.show_add_button {
            let add = small_subtle_button(
                format!("{}-add", self.key),
                "Add tab",
                metrics.tab_add_button_width,
                metrics.tab_add_button_height,
                &theme,
                true,
            )
            .ml(4.0)
            .mb(4.0)
            .child(FluentIcon::Add.el(12.0, theme.colors.text_primary));
            let add = if let Some(callback) = &self.on_add {
                let callback = callback.clone();
                add.on_press(move |s: &mut S| callback(s))
            } else {
                add
            };
            strip.push_child(add);
        }

        if let Some(trailing) = self.trailing.clone() {
            strip.push_child(el().h(item_h).center_y().child(trailing));
        }

        let content_panel = el()
            .key(format!("{}-content-panel", self.key))
            .w_full()
            .grow(1.0)
            .min_h(0.0)
            .fill(Color::TRANSPARENT)
            .child(
                el().key(format!("{}-content", self.key))
                    .w_full()
                    .h_full()
                    .child(self.content.clone().unwrap_or_else(el).w_full().h_full()),
            );

        col()
            .key(self.key)
            .w_full()
            .h_full()
            .min_h(0.0)
            .child(strip)
            .child(content_panel)
    }

    pub fn el(self) -> El {
        self.build()
    }

    fn tab_element(&self, tab: &TabItem, selected: bool) -> El {
        let metrics = WinUiMetrics::default();
        let item_h = metrics.tab_item_min_height;
        let theme = self.theme;
        let typography = theme.typeface();
        let fill = selected_tab_fill(&theme);
        let ink = theme.colors.text_primary;
        let secondary = theme.colors.text_secondary;

        let mut content = row()
            .w_full()
            .h(item_h)
            .center_y()
            .gap(4.0)
            .pl(metrics.tab_header_padding.left)
            .pr(if tab.closable && selected {
                metrics.tab_header_padding.right
            } else {
                8.0
            });

        let mut header_style = typography.caption;
        header_style.weight = if selected { 600.0 } else { 400.0 };
        let header_ink = if selected {
            ink
        } else {
            theme.colors.text_secondary
        };
        if let Some(icon) = tab.icon {
            content.push_child(icon.el(16.0, header_ink).mr(6.0));
        }
        content.push_child(
            winui_text(tab.header.clone(), header_style, header_ink)
                .truncate()
                .grow(1.0)
                .shrink(),
        );

        // WinUI's `CloseButtonOverlayMode.Auto` reveals the close glyph on unselected tabs
        // only while hovered; selected tabs always show it. Rune builds the tree from app
        // state, so unselected tabs omit the button until hover state is plumbed through.
        if tab.closable && selected {
            let close = small_subtle_button(
                format!("{}-tab-{}-close", self.key, tab.id),
                format!("Close {}", tab.header),
                metrics.tab_close_target_width,
                metrics.tab_close_target_height,
                &theme,
                true,
            )
            .hover_alone()
            .child(FluentIcon::Dismiss.el(12.0, secondary));
            let close = if let Some(callback) = &self.on_close {
                let callback = callback.clone();
                let id = tab.id.clone();
                close.on_press(move |s: &mut S| callback(s, id.clone()))
            } else {
                close
            };
            content.push_child(close);
        }

        let chrome = row()
            .key(format!("{}-tab-{}", self.key, tab.id))
            .role("tab")
            .label(tab.header.clone())
            .checked(selected)
            .focusable(true)
            .press_on_return()
            .hit()
            .cursor(Cursor::Pointer)
            .min_w(metrics.tab_item_min_width)
            .max_w(metrics.tab_item_max_width)
            .grow(1.0)
            .shrink()
            .h(item_h)
            .corners(if selected {
                [8.0, 8.0, 0.0, 0.0]
            } else {
                [4.0, 4.0, 0.0, 0.0]
            })
            .child(content);

        let chrome = interactive_fill(
            chrome,
            &theme,
            true,
            if selected { fill } else { Color::TRANSPARENT },
        );
        let chrome = if selected {
            apply_elevation_shadow(chrome, &theme, ElevationLevel::Tooltip)
        } else {
            chrome
        };
        let chrome = winui_controls_core::apply_focus_visual(chrome, &theme, 8.0);
        let chrome = if let Some(callback) = &self.on_select {
            let callback = callback.clone();
            let id = tab.id.clone();
            chrome.on_press(move |s: &mut S| callback(s, id.clone()))
        } else {
            chrome
        };

        chrome
    }
}

/// Creates a [`TabView`] builder.
pub fn tab_view<S: 'static>(theme: WinUiTheme) -> TabView<S> {
    TabView::new(theme)
}
