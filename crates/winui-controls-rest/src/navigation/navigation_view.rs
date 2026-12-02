//! WinUI 3 `NavigationView`: left, compact, minimal, and top panes with hierarchical
//! items, footer actions, an animated selection pill, and a rounded content host.

use rune::{Color, Cursor, El, ScrollSpec, Spring, col, el, row, spacer};
use winui_icons::FluentIcon;
use winui_tokens::{ElevationLevel, WinUiMetrics, WinUiTheme};

use winui_controls_core::{
    apply_elevation_shadow, divider_h, divider_v, selection_pill_horizontal, winui_text,
};

use super::navigation_view_items::push_item_rows;
use super::{IdCallback, NavItem, PressCallback, interactive_fill, small_subtle_button};

/// WinUI 3 pane placement and sizing mode.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum PaneDisplayMode {
    /// Inline left pane: 320 px open, 48 px compact when closed.
    #[default]
    Left,
    /// Compact left rail: 320 px open, 48 px compact when closed.
    LeftCompact,
    /// Minimal left navigation: 320 px open, no inline pane when closed.
    LeftMinimal,
    /// Horizontal 48 px top navigation strip.
    Top,
}

/// Pane open/close uses SplitView's 200 ms pane animation
/// (`SplitViewPaneAnimationOpenDuration`); measured native transitions run
/// ~200-215 ms in both directions.
const PANE_MOTION: Spring = Spring::new(0.2, 0.0);

/// A WinUI 3 `NavigationView` builder.
///
/// The control is intentionally stateless: selection, pane openness, and group expansion live in
/// the host application. Callbacks are invoked with the affected item id and the app redraws with
/// updated data, which is what allows the shared selection pill to glide with Rune's matched
/// element motion.
pub struct NavigationView<S: 'static> {
    theme: WinUiTheme,
    key: String,
    mode: PaneDisplayMode,
    pane_open: bool,
    open_pane_length: Option<f32>,
    pane_title: Option<String>,
    show_back_button: bool,
    search_box: Option<El>,
    items: Vec<NavItem>,
    footer_items: Vec<NavItem>,
    selected_id: Option<String>,
    header: Option<String>,
    content: Option<El>,
    on_select: Option<IdCallback<S>>,
    on_toggle_pane: Option<PressCallback<S>>,
    on_toggle_group: Option<IdCallback<S>>,
    on_back: Option<PressCallback<S>>,
}

impl<S: 'static> NavigationView<S> {
    pub fn new(theme: WinUiTheme) -> Self {
        Self {
            theme,
            key: "winui-navigation-view".into(),
            mode: PaneDisplayMode::Left,
            pane_open: true,
            open_pane_length: None,
            pane_title: None,
            show_back_button: false,
            search_box: None,
            items: Vec::new(),
            footer_items: Vec::new(),
            selected_id: None,
            header: None,
            content: None,
            on_select: None,
            on_toggle_pane: None,
            on_toggle_group: None,
            on_back: None,
        }
    }

    pub fn key(mut self, key: impl Into<String>) -> Self {
        self.key = key.into();
        self
    }

    pub fn pane_display_mode(mut self, mode: PaneDisplayMode) -> Self {
        self.mode = mode;
        self
    }

    pub fn pane_open(mut self, open: bool) -> Self {
        self.pane_open = open;
        self
    }

    /// WinUI's `OpenPaneLength`: the expanded left-pane width in effective pixels.
    /// When unset, the standard 320 px default is used.
    pub fn open_pane_length(mut self, width: f32) -> Self {
        self.open_pane_length = Some(if width.is_finite() {
            width.max(0.0)
        } else {
            320.0
        });
        self
    }

    pub fn pane_title(mut self, title: impl Into<String>) -> Self {
        self.pane_title = Some(title.into());
        self
    }

    pub fn back_button(mut self, enabled: bool) -> Self {
        self.show_back_button = enabled;
        self
    }

    /// Supplies the expanded-mode search box. Compact mode replaces it with the standard
    /// Search glyph button, as WinUI's compact navigation pane does.
    pub fn search_box(mut self, search_box: El) -> Self {
        self.search_box = Some(search_box);
        self
    }

    pub fn items(mut self, items: Vec<NavItem>) -> Self {
        self.items = items;
        self
    }

    pub fn footer_items(mut self, items: Vec<NavItem>) -> Self {
        self.footer_items = items;
        self
    }

    pub fn selected(mut self, id: impl Into<String>) -> Self {
        self.selected_id = Some(id.into());
        self
    }

    pub fn clear_selected(mut self) -> Self {
        self.selected_id = None;
        self
    }

    pub fn header(mut self, header: impl Into<String>) -> Self {
        self.header = Some(header.into());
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

    pub fn on_toggle_pane(mut self, callback: impl Fn(&mut S) + 'static) -> Self {
        self.on_toggle_pane = Some(std::rc::Rc::new(callback));
        self
    }

    pub fn on_toggle_group(mut self, callback: impl Fn(&mut S, String) + 'static) -> Self {
        self.on_toggle_group = Some(std::rc::Rc::new(callback));
        self
    }

    pub fn on_back(mut self, callback: impl Fn(&mut S) + 'static) -> Self {
        self.on_back = Some(std::rc::Rc::new(callback));
        self
    }

    /// Effective inline pane width in points. Overlaying compact and minimal expansion does
    /// not reserve the open-pane width; `Top` has no left pane and returns zero.
    pub fn pane_width(mode: PaneDisplayMode, open: bool) -> f32 {
        let metrics = WinUiMetrics::default();
        match mode {
            PaneDisplayMode::Left => {
                if open {
                    metrics.nav_pane_open_width
                } else {
                    metrics.nav_pane_compact_width
                }
            }
            PaneDisplayMode::LeftCompact => metrics.nav_pane_compact_width,
            PaneDisplayMode::LeftMinimal | PaneDisplayMode::Top => 0.0,
        }
    }

    fn open_pane_width(&self) -> f32 {
        self.open_pane_length
            .unwrap_or(WinUiMetrics::default().nav_pane_open_width)
    }

    fn inline_pane_width(&self) -> f32 {
        match self.mode {
            PaneDisplayMode::Left => {
                if self.pane_open {
                    self.open_pane_width()
                } else {
                    WinUiMetrics::default().nav_pane_compact_width
                }
            }
            PaneDisplayMode::LeftCompact => WinUiMetrics::default().nav_pane_compact_width,
            PaneDisplayMode::LeftMinimal | PaneDisplayMode::Top => 0.0,
        }
    }

    pub fn build(self) -> El {
        if self.mode == PaneDisplayMode::Top {
            let pane = self.top_pane();
            let content = self.content_host();
            col()
                .key(self.key)
                .w_full()
                .h_full()
                .fill(Color::TRANSPARENT)
                .child(pane)
                .child(content)
        } else {
            let overlay_open = self.overlay_open();
            let content = self.content_host();
            let mut root = row()
                .key(self.key.clone())
                .w_full()
                .h_full()
                .fill(Color::TRANSPARENT)
                .motion(PANE_MOTION)
                .animate_layout();

            if overlay_open {
                let inline_width = self.inline_pane_width();
                root.push_child(
                    el().key(format!("{}-pane-inline-space", self.key))
                        .w(inline_width)
                        .h_full()
                        .a11y_hidden(),
                );
                root.push_child(content);
                root.push_child(self.light_dismiss_layer());
                root.push_child(
                    self.left_pane(self.open_pane_width(), false, true)
                        .absolute(0.0, 0.0)
                        .h_full(),
                );
            } else {
                root.push_child(self.left_pane(self.inline_pane_width(), self.compact(), false));
                root.push_child(content);
                if self.mode == PaneDisplayMode::LeftMinimal && !self.pane_open {
                    root.push_child(self.minimal_closed_header().absolute(0.0, 0.0));
                }
            }
            root
        }
    }

    pub fn el(self) -> El {
        self.build()
    }

    fn compact(&self) -> bool {
        self.mode != PaneDisplayMode::Top && !self.pane_open
    }

    fn overlay_open(&self) -> bool {
        matches!(
            self.mode,
            PaneDisplayMode::LeftCompact | PaneDisplayMode::LeftMinimal
        ) && self.pane_open
    }

    fn selection_pill_id(&self) -> String {
        format!("{}-selection-pill-flight", self.key)
    }

    fn left_pane(&self, width: f32, compact: bool, overlay: bool) -> El {
        let pane_key = format!("{}-pane", self.key);
        if width <= 0.0 {
            return el().key(pane_key).w(0.0).h_full().a11y_hidden();
        }

        let mut pane = col()
            .key(pane_key)
            .w(width)
            .h_full()
            .min_h(0.0)
            .fill(Color::TRANSPARENT)
            .pt(5.5)
            .motion(PANE_MOTION)
            .animate_layout();
        if overlay {
            pane = pane.border_sides(
                [0.0, 1.0, 0.0, 0.0],
                self.theme.colors.surface_stroke_flyout,
            );
            pane = apply_elevation_shadow(pane, &self.theme, ElevationLevel::Flyout);
        }
        pane.push_child(self.pane_header(compact));

        if self.search_box.is_some() {
            pane.push_child(self.search_area(compact));
        }

        let pill_id = self.selection_pill_id();
        let mut menu_items = Vec::new();
        push_item_rows(
            &self.items,
            0,
            compact,
            self.selected_id.as_deref(),
            &self.key,
            "main",
            &pill_id,
            &self.theme,
            &self.on_select,
            &self.on_toggle_group,
            &mut menu_items,
        );
        let menu = col()
            .key(format!("{}-menu-scroll", self.key))
            .w_full()
            .grow(1.0)
            .min_h(0.0)
            .scroll(ScrollSpec {
                stick_bottom: false,
            })
            .children(menu_items);
        pane.push_child(menu);

        if !self.footer_items.is_empty() {
            let mut footer = col().key(format!("{}-footer", self.key)).w_full();
            footer.push_child(divider_h(&self.theme));
            let mut footer_items = Vec::new();
            push_item_rows(
                &self.footer_items,
                0,
                compact,
                self.selected_id.as_deref(),
                &self.key,
                "footer",
                &pill_id,
                &self.theme,
                &self.on_select,
                &self.on_toggle_group,
                &mut footer_items,
            );
            footer.extend_children(footer_items);
            pane.push_child(footer);
        }

        pane
    }

    fn top_pane(&self) -> El {
        let metrics = WinUiMetrics::default();
        let pill_id = self.selection_pill_id();
        let mut strip = row()
            .key(format!("{}-pane", self.key))
            .w_full()
            .h(metrics.nav_top_pane_height)
            .center_y()
            .px(4.0)
            .fill(Color::TRANSPARENT)
            .child(self.top_leading());

        if self.search_box.is_some() {
            strip.push_child(
                el().h(40.0)
                    .w(220.0)
                    .center_y()
                    .child(self.search_box.clone().unwrap().w_full().h(32.0)),
            );
        }

        let mut items_row = row().h_full().center_y().gap(2.0);
        for item in &self.items {
            if let Some(item_el) = self.top_item(item, &pill_id) {
                items_row.push_child(item_el);
            }
        }
        strip.push_child(
            el().grow(1.0)
                .min_w(0.0)
                .h_full()
                .child(items_row.scroll_x().h_full()),
        );

        for item in &self.footer_items {
            if let Some(item_el) = self.top_item(item, &pill_id) {
                strip.push_child(item_el);
            }
        }
        strip
    }

    fn top_leading(&self) -> El {
        let mut leading = row().h_full().center_y().gap(2.0);
        if self.show_back_button {
            leading.push_child(self.back_button_el());
        }
        leading.push_child(self.hamburger_button());
        if let Some(title) = &self.pane_title {
            leading.push_child(el().h(36.0).px(8.0).center().child(winui_text(
                title.clone(),
                self.theme.typeface().body_strong,
                self.theme.colors.text_primary,
            )));
        }
        leading
    }

    fn top_item(&self, item: &NavItem, pill_id: &str) -> Option<El> {
        match item {
            NavItem::Header(_) => None,
            NavItem::Separator => Some(
                el().w(9.0)
                    .h_full()
                    .center()
                    .child(divider_v(&self.theme).h(20.0))
                    .a11y_hidden(),
            ),
            NavItem::Item {
                id,
                label,
                icon,
                badge,
                children,
                enabled,
                ..
            } => {
                let selected = self.selected_id.as_deref() == Some(id.as_str());
                let ink = if *enabled {
                    self.theme.colors.text_primary
                } else {
                    self.theme.colors.text_disabled
                };
                let mut content = row().h(29.0).center_y().gap(6.0);
                if let Some(icon) = icon {
                    content.push_child(icon.el(16.0, ink));
                }
                content.push_child(
                    winui_text(label.clone(), self.theme.typeface().body, ink).truncate(),
                );
                if let Some(badge) = badge {
                    content.push_child(winui_text(
                        badge.clone(),
                        self.theme.typeface().caption,
                        self.theme.colors.text_secondary,
                    ));
                }
                if !children.is_empty() {
                    content.push_child(
                        FluentIcon::ChevronDown.el(10.0, self.theme.colors.text_secondary),
                    );
                }

                let pill = if selected {
                    selection_pill_horizontal(&self.theme, 16.0, Some(pill_id))
                        .key(format!("{}-top-pill", self.key))
                } else {
                    el().size(16.0, 3.0).a11y_hidden()
                };
                let button = col()
                    .key(format!("{}-item-{}", self.key, id))
                    .role("button")
                    .label(label.clone())
                    .checked(selected)
                    .focusable(*enabled)
                    .press_on_return()
                    .hit()
                    .cursor(Cursor::Pointer)
                    .h(40.0)
                    .px(10.0)
                    .pt(3.0)
                    .items_center()
                    .radius(4.0)
                    .press_color(self.theme.colors.text_secondary)
                    .child(content)
                    .child(spacer())
                    .child(pill);
                let button = interactive_fill(
                    button,
                    &self.theme,
                    *enabled,
                    if selected {
                        self.theme.colors.subtle_fill_secondary
                    } else {
                        Color::TRANSPARENT
                    },
                );
                let button = if *enabled {
                    button
                } else {
                    button.disabled(true)
                };
                if !*enabled {
                    return Some(button);
                }
                let id_value = id.clone();
                let callback = if children.is_empty() {
                    self.on_select.clone()
                } else {
                    self.on_toggle_group.clone()
                };
                Some(if let Some(callback) = callback {
                    button.on_press(move |s: &mut S| callback(s, id_value.clone()))
                } else {
                    button
                })
            }
        }
    }

    fn light_dismiss_layer(&self) -> El {
        let layer = el()
            .key(format!("{}-light-dismiss", self.key))
            .pin(Some(0.0), Some(0.0), Some(0.0), Some(0.0))
            .fill(Color::TRANSPARENT)
            .hit()
            .a11y_hidden();
        if let Some(callback) = &self.on_toggle_pane {
            let callback = callback.clone();
            layer.on_press(move |s: &mut S| callback(s))
        } else {
            layer
        }
    }

    fn minimal_closed_header(&self) -> El {
        let mut header = row()
            .key(format!("{}-minimal-header", self.key))
            .h(40.0)
            .center_y()
            .pl(4.0);
        if self.show_back_button {
            header.push_child(self.back_button_el());
        }
        header.push_child(self.hamburger_button());
        header
    }

    fn pane_header(&self, compact: bool) -> El {
        let mut header = row()
            .key(format!("{}-pane-header", self.key))
            .w_full()
            .h(40.0)
            .center_y()
            .pl(4.0);
        if self.show_back_button {
            header.push_child(self.back_button_el());
        }
        header.push_child(self.hamburger_button());
        if !compact {
            if let Some(title) = &self.pane_title {
                header.push_child(el().h(36.0).px(8.0).center().child(winui_text(
                    title.clone(),
                    self.theme.typeface().body_strong,
                    self.theme.colors.text_primary,
                )));
            }
        }
        header
    }

    fn back_button_el(&self) -> El {
        let button = small_subtle_button(
            format!("{}-back", self.key),
            "Back",
            40.0,
            36.0,
            &self.theme,
            self.on_back.is_some(),
        )
        .child(FluentIcon::Back.el(14.0, self.theme.colors.text_primary));
        if let Some(callback) = &self.on_back {
            let callback = callback.clone();
            button.on_press(move |s: &mut S| callback(s))
        } else {
            button
        }
    }

    fn hamburger_button(&self) -> El {
        let button = small_subtle_button(
            format!("{}-pane-toggle", self.key),
            "Toggle navigation pane",
            40.0,
            36.0,
            &self.theme,
            true,
        )
        .child(FluentIcon::GlobalNavButton.el(14.0, self.theme.colors.text_primary));
        if let Some(callback) = &self.on_toggle_pane {
            let callback = callback.clone();
            button.on_press(move |s: &mut S| callback(s))
        } else {
            button
        }
    }

    fn search_area(&self, compact: bool) -> El {
        if compact {
            let button = small_subtle_button(
                format!("{}-compact-search", self.key),
                "Search",
                40.0,
                36.0,
                &self.theme,
                true,
            )
            .child(FluentIcon::Search.el(16.0, self.theme.colors.text_primary));
            let button = if let Some(callback) = &self.on_toggle_pane {
                let callback = callback.clone();
                button.on_press(move |s: &mut S| callback(s))
            } else {
                button
            };
            return el()
                .key(format!("{}-search-area", self.key))
                .w_full()
                .h(WinUiMetrics::default().nav_auto_suggest_area_height)
                .px(4.0)
                .center_y()
                .child(button);
        }

        let search = self.search_box.clone().unwrap_or_else(el);
        el().key(format!("{}-search-area", self.key))
            .w_full()
            .h(WinUiMetrics::default().nav_auto_suggest_area_height)
            .mb(8.0)
            .px(16.0)
            .center_y()
            .child(search.w_full().h(32.0))
    }

    fn content_host(&self) -> El {
        let typography = self.theme.typeface();
        let left_mode = matches!(
            self.mode,
            PaneDisplayMode::Left | PaneDisplayMode::LeftCompact
        );
        let corners = if left_mode {
            [8.0, 0.0, 0.0, 0.0]
        } else {
            [0.0, 0.0, 0.0, 0.0]
        };
        let border = if left_mode {
            [1.0, 0.0, 0.0, 1.0]
        } else {
            [1.0, 0.0, 0.0, 0.0]
        };
        let mut host = col()
            .key(format!("{}-content-host", self.key))
            .grow(1.0)
            .min_w(0.0)
            .min_h(0.0)
            .h_full()
            .corners(corners)
            .clip_corners(corners)
            .fill(self.theme.colors.layer_fill_default)
            .border_sides(border, self.theme.colors.card_stroke_default);
        if let Some(header) = &self.header {
            host.push_child(el().w_full().pl(56.0).pt(44.0).child(winui_text(
                header.clone(),
                typography.title,
                self.theme.colors.text_primary,
            )));
        }
        host.child(
            el().key(format!("{}-content", self.key))
                .w_full()
                .grow(1.0)
                .min_h(0.0)
                .child(self.content.clone().unwrap_or_else(el).w_full().h_full()),
        )
    }
}

/// Creates a [`NavigationView`] builder.
pub fn navigation_view<S: 'static>(theme: WinUiTheme) -> NavigationView<S> {
    NavigationView::new(theme)
}
