use std::rc::Rc;

use rune::{Color, Cursor, El, Key, KeyEvent, Mods, ScrollSpec, Tx, col, el, row, spacer};
use winui_icons::FluentIcon;
use winui_tokens::{WinUiRadii, WinUiTheme};

use winui_controls_core::primitives::control_micro_motion;
use winui_controls_core::{IconSource, apply_focus_visual, selection_pill_vertical_with_radius};

use super::{
    IdCallback, body_text, caption_text, enabled_edge_index, enabled_nav_index,
    focus_reveal_and_select, key_suffix,
};

/// WinUI list-selection behavior.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum SelectionMode {
    /// Items are not selectable.
    None,
    /// At most one item is selected.
    #[default]
    Single,
    /// Every row shows a check box and toggles independently.
    Multiple,
    /// Windows' extended mouse/keyboard selection mode. In Rune's pointer model it toggles
    /// like multiple selection while retaining the single-selection chrome and callbacks.
    Extended,
}

impl SelectionMode {
    pub const fn allows_selection(self) -> bool {
        !matches!(self, Self::None)
    }

    pub const fn is_multi(self) -> bool {
        matches!(self, Self::Multiple | Self::Extended)
    }
}

/// One controlled item in a [`ListView`] or [`ListBox`].
///
/// The standard anatomy is icon + label/subtitle + optional trailing content. Use
/// [`ListViewItem::custom`] or [`ListViewItem::content`] when the row needs arbitrary content.
pub struct ListViewItem {
    pub id: String,
    pub label: String,
    pub subtitle: Option<String>,
    pub icon: Option<IconSource>,
    pub trailing: Option<El>,
    pub enabled: bool,
    pub content: Option<El>,
}

impl ListViewItem {
    pub fn new(id: impl Into<String>, label: impl Into<String>) -> Self {
        Self {
            id: id.into(),
            label: label.into(),
            subtitle: None,
            icon: None,
            trailing: None,
            enabled: true,
            content: None,
        }
    }

    pub fn custom(id: impl Into<String>, content: El) -> Self {
        let mut item = Self::new(id, "");
        item.content = Some(content);
        item
    }

    pub fn subtitle(mut self, subtitle: impl Into<String>) -> Self {
        self.subtitle = Some(subtitle.into());
        self
    }

    pub fn icon(mut self, icon: IconSource) -> Self {
        self.icon = Some(icon);
        self
    }

    pub fn trailing(mut self, trailing: El) -> Self {
        self.trailing = Some(trailing);
        self
    }

    pub fn content(mut self, content: El) -> Self {
        self.content = Some(content);
        self
    }

    pub fn enabled(mut self, enabled: bool) -> Self {
        self.enabled = enabled;
        self
    }

    pub fn disabled(mut self, disabled: bool) -> Self {
        self.enabled = !disabled;
        self
    }
}

fn item_key(key: &str, id: &str) -> String {
    format!("{key}-item-{id}")
}

fn text_color(theme: &WinUiTheme, enabled: bool) -> Color {
    if enabled {
        theme.colors.text_primary
    } else {
        theme.colors.text_disabled
    }
}

fn secondary_text_color(theme: &WinUiTheme, enabled: bool) -> Color {
    if enabled {
        theme.colors.text_secondary
    } else {
        theme.colors.text_disabled
    }
}

fn selection_checkbox(key: String, theme: &WinUiTheme, checked: bool, enabled: bool) -> El {
    let fill = if checked {
        if enabled {
            theme.colors.accent_fill_default
        } else {
            theme.colors.accent_fill_disabled
        }
    } else if enabled {
        theme.colors.control_alt_fill_secondary
    } else {
        theme.colors.control_alt_fill_disabled
    };
    let stroke = if checked && !theme.mode.is_high_contrast() {
        Color::TRANSPARENT
    } else if enabled {
        theme.colors.control_strong_stroke_default
    } else {
        theme.colors.control_strong_stroke_disabled
    };
    let mut box_el = el()
        .key(key)
        .size(20.0, 20.0)
        .radius(3.0)
        .fill(fill)
        .border(1.0, stroke)
        .center()
        .a11y_hidden();
    if checked {
        box_el = box_el.child(FluentIcon::Checkmark.el(12.0, theme.colors.text_on_accent_primary));
    }
    box_el
}

fn pill_overlay(theme: &WinUiTheme, key: String, matched_id: Option<&str>) -> El {
    let pill_key = key_suffix(&key, "indicator");
    el().key(key)
        .pin(Some(4.0), Some(0.0), None, Some(0.0))
        .w(3.0)
        .center_y()
        .a11y_hidden()
        .child(selection_pill_vertical_with_radius(theme, 1.5, matched_id).key(pill_key))
}

fn item_content(
    item: ListViewItem,
    theme: &WinUiTheme,
    key: &str,
    multiple: bool,
    selected: bool,
) -> El {
    let enabled = item.enabled;
    let mut content = row()
        .key(key_suffix(key, "content"))
        .w_full()
        .center_y()
        .gap(8.0);
    if multiple {
        content = content.child(selection_checkbox(
            key_suffix(key, "checkbox"),
            theme,
            selected,
            enabled,
        ));
    }
    if let Some(icon) = item.icon {
        content = content.child(
            icon.el(16.0, text_color(theme, enabled))
                .key(key_suffix(key, "icon"))
                .a11y_hidden(),
        );
    }

    if let Some(custom) = item.content {
        content = content.child(custom);
    } else {
        let mut lines = col().key(key_suffix(key, "text")).shrink();
        lines = lines
            .child(body_text(item.label.clone(), text_color(theme, enabled), theme).a11y_hidden());
        if let Some(subtitle) = item.subtitle {
            lines = lines.child(
                caption_text(subtitle, secondary_text_color(theme, enabled), theme).a11y_hidden(),
            );
        }
        content = content.child(lines);
    }

    if let Some(trailing) = item.trailing {
        content = content.child(spacer()).child(trailing);
    }
    content
}

fn selection_callback<S>(
    mode: SelectionMode,
    on_select: &Option<IdCallback<S>>,
    on_toggle: &Option<IdCallback<S>>,
) -> Option<IdCallback<S>> {
    match mode {
        SelectionMode::None => None,
        SelectionMode::Single => on_select.clone().or_else(|| on_toggle.clone()),
        SelectionMode::Multiple | SelectionMode::Extended => {
            on_toggle.clone().or_else(|| on_select.clone())
        }
    }
}

/// A pixel-faithful Windows 11 WinUI 3 `ListView`.
///
/// Items are controlled by application state. Single-selection rows invoke `on_select`;
/// multiple and extended rows invoke `on_toggle` (falling back to `on_select` when only one
/// callback is supplied). Return/Space activation uses the same press path as pointer input.
pub struct ListView<S> {
    key: String,
    items: Vec<ListViewItem>,
    selection_mode: SelectionMode,
    selected_ids: Vec<String>,
    compact: bool,
    scrollable: bool,
    matched_pill: Option<String>,
    width: Option<f32>,
    height: Option<f32>,
    max_height: Option<f32>,
    on_select: Option<IdCallback<S>>,
    on_toggle: Option<IdCallback<S>>,
}

impl<S: 'static> ListView<S> {
    pub fn new(key: impl Into<String>) -> Self {
        let key = key.into();
        Self {
            matched_pill: Some(format!("{key}-selection-pill")),
            key,
            items: Vec::new(),
            selection_mode: SelectionMode::Single,
            selected_ids: Vec::new(),
            compact: false,
            scrollable: true,
            width: None,
            height: None,
            max_height: None,
            on_select: None,
            on_toggle: None,
        }
    }

    pub fn items(mut self, items: impl IntoIterator<Item = ListViewItem>) -> Self {
        self.items = items.into_iter().collect();
        self
    }

    pub fn item(mut self, item: ListViewItem) -> Self {
        self.items.push(item);
        self
    }

    pub fn selection_mode(mut self, mode: SelectionMode) -> Self {
        self.selection_mode = mode;
        self
    }

    pub fn selected(mut self, id: impl Into<String>) -> Self {
        let id = id.into();
        self.selected_ids = if id.is_empty() { Vec::new() } else { vec![id] };
        self
    }

    pub fn selected_option(mut self, id: Option<String>) -> Self {
        self.selected_ids = id.into_iter().collect();
        self
    }

    pub fn selected_ids<I, T>(mut self, ids: I) -> Self
    where
        I: IntoIterator<Item = T>,
        T: Into<String>,
    {
        self.selected_ids = ids.into_iter().map(Into::into).collect();
        self
    }

    pub fn compact(mut self, compact: bool) -> Self {
        self.compact = compact;
        self
    }

    pub fn scrollable(mut self, scrollable: bool) -> Self {
        self.scrollable = scrollable;
        self
    }

    /// Opts the 3 x 16 selection pill into Rune's shared-element flight.
    pub fn matched_pill(mut self, id: impl Into<String>) -> Self {
        self.matched_pill = Some(id.into());
        self
    }

    pub fn no_matched_pill(mut self) -> Self {
        self.matched_pill = None;
        self
    }

    pub fn width(mut self, width: f32) -> Self {
        self.width = Some(width);
        self
    }

    pub fn height(mut self, height: f32) -> Self {
        self.height = Some(height);
        self
    }

    pub fn max_height(mut self, height: f32) -> Self {
        self.max_height = Some(height);
        self
    }

    pub fn on_select(mut self, f: impl Fn(&mut S, String) + 'static) -> Self {
        self.on_select = Some(std::rc::Rc::new(f));
        self
    }

    pub fn on_toggle(mut self, f: impl Fn(&mut S, String) + 'static) -> Self {
        self.on_toggle = Some(std::rc::Rc::new(f));
        self
    }

    pub fn build(self, theme: &WinUiTheme) -> El {
        let Self {
            key,
            items,
            selection_mode,
            selected_ids,
            compact,
            scrollable,
            matched_pill,
            width,
            height,
            max_height,
            on_select,
            on_toggle,
        } = self;
        let radii = WinUiRadii::default();
        let min_height = if compact { 32.0 } else { 40.0 };
        let vertical_padding = if compact { 4.0 } else { 0.0 };
        let count = items.len();
        let callback = selection_callback(selection_mode, &on_select, &on_toggle);
        let keyboard_callback = on_select.clone().or_else(|| on_toggle.clone());
        let nav_items = Rc::new(
            items
                .iter()
                .map(|item| (item.id.clone(), item.enabled))
                .collect::<Vec<_>>(),
        );
        let multiple = selection_mode == SelectionMode::Multiple;

        let mut list = col().key(key_suffix(&key, "items")).w_full();
        for (index, item) in items.into_iter().enumerate() {
            let id = item.id.clone();
            let enabled = item.enabled;
            let selected = selection_mode.allows_selection()
                && selected_ids.iter().any(|selected| selected == &id);
            let row_key = item_key(&key, &id);
            let accessible_label = if item.label.is_empty() {
                id.clone()
            } else {
                item.label.clone()
            };
            let content = item_content(item, theme, &row_key, multiple, selected);

            let rest_fill = if selected {
                theme.colors.subtle_fill_secondary
            } else {
                Color::TRANSPARENT
            };
            let hover_fill = if selected {
                theme.colors.subtle_fill_tertiary
            } else {
                theme.colors.subtle_fill_secondary
            };
            let visual = el()
                .key(key_suffix(&row_key, "visual"))
                .pin(Some(5.0), Some(2.0), Some(5.0), Some(2.0))
                .radius(radii.list_item)
                .clip_rounded(radii.list_item)
                .fill(rest_fill)
                .hover_fill(hover_fill)
                .press_fill(theme.colors.subtle_fill_tertiary)
                .a11y_hidden();

            let mut item_el = el()
                .key(row_key)
                .role("option")
                .label(accessible_label)
                .position_in_set(index + 1, count)
                .focus_selected(selected)
                .w_full()
                .min_h(min_height)
                .pl(16.0)
                .pr(12.0)
                .pt(vertical_padding)
                .pb(vertical_padding)
                .center_y()
                .hit()
                .focusable(enabled && selection_mode.allows_selection())
                .press_on_return()
                .cursor(Cursor::Pointer)
                .child(visual)
                .child(content);
            if selected {
                item_el = item_el.child(pill_overlay(
                    theme,
                    key_suffix(&item_key(&key, &id), "pill-host"),
                    matched_pill.as_deref(),
                ));
            }

            item_el = control_micro_motion(item_el);
            item_el = apply_focus_visual(item_el, theme, radii.list_item);
            if !enabled {
                item_el = item_el.disabled(true).focusable(false);
            } else if selection_mode.allows_selection() {
                if let Some(callback) = callback.clone() {
                    let id_value = id.clone();
                    item_el = item_el.on_press(move |s: &mut S| callback(s, id_value.clone()));
                }
                if let Some(callback) = keyboard_callback.clone() {
                    let control_key = key.clone();
                    let current_id = id.clone();
                    let nav_items = nav_items.clone();
                    item_el = item_el.on_key(move |s: &mut S, ev: &KeyEvent, tx: &mut Tx| {
                        if ev.mods != Mods::default() {
                            return false;
                        }
                        let target_index = match &ev.key {
                            Key::Down => enabled_nav_index(nav_items.as_slice(), &current_id, 1),
                            Key::Up => enabled_nav_index(nav_items.as_slice(), &current_id, -1),
                            Key::Home => enabled_edge_index(nav_items.as_slice(), false),
                            Key::End => enabled_edge_index(nav_items.as_slice(), true),
                            _ => return false,
                        };
                        if let Some(target_index) = target_index {
                            let target_id = nav_items[target_index].0.clone();
                            if target_id != current_id {
                                focus_reveal_and_select(
                                    s,
                                    tx,
                                    &callback,
                                    item_key(&control_key, &target_id),
                                    target_id,
                                );
                            }
                        }
                        true
                    });
                }
            }
            list = list.child(item_el);
        }

        let mut root = col()
            .key(key)
            .role("listbox")
            .label("ListView")
            .multiselectable(selection_mode.is_multi())
            .focus_group()
            .w_full()
            .min_h(0.0)
            .child(list);
        if scrollable {
            root = root.scroll(ScrollSpec {
                stick_bottom: false,
            });
        }
        if let Some(width) = width {
            root = root.w(width);
        }
        if let Some(height) = height {
            root = root.h(height);
        }
        if let Some(max_height) = max_height {
            root = root.max_h(max_height);
        }
        root
    }
}

/// A compact bordered WinUI `ListBox`, built on the same row anatomy as [`ListView`].
pub struct ListBox<S> {
    key: String,
    items: Vec<ListViewItem>,
    selection_mode: SelectionMode,
    selected_ids: Vec<String>,
    scrollable: bool,
    width: Option<f32>,
    height: Option<f32>,
    on_select: Option<IdCallback<S>>,
    on_toggle: Option<IdCallback<S>>,
}

impl<S: 'static> ListBox<S> {
    pub fn new(key: impl Into<String>) -> Self {
        Self {
            key: key.into(),
            items: Vec::new(),
            selection_mode: SelectionMode::Single,
            selected_ids: Vec::new(),
            scrollable: true,
            width: None,
            height: None,
            on_select: None,
            on_toggle: None,
        }
    }

    pub fn items(mut self, items: impl IntoIterator<Item = ListViewItem>) -> Self {
        self.items = items.into_iter().collect();
        self
    }

    pub fn item(mut self, item: ListViewItem) -> Self {
        self.items.push(item);
        self
    }

    pub fn selection_mode(mut self, mode: SelectionMode) -> Self {
        self.selection_mode = mode;
        self
    }

    pub fn selected(mut self, id: impl Into<String>) -> Self {
        let id = id.into();
        self.selected_ids = if id.is_empty() { Vec::new() } else { vec![id] };
        self
    }

    pub fn selected_ids<I, T>(mut self, ids: I) -> Self
    where
        I: IntoIterator<Item = T>,
        T: Into<String>,
    {
        self.selected_ids = ids.into_iter().map(Into::into).collect();
        self
    }

    pub fn scrollable(mut self, scrollable: bool) -> Self {
        self.scrollable = scrollable;
        self
    }

    pub fn width(mut self, width: f32) -> Self {
        self.width = Some(width);
        self
    }

    pub fn height(mut self, height: f32) -> Self {
        self.height = Some(height);
        self
    }

    pub fn on_select(mut self, f: impl Fn(&mut S, String) + 'static) -> Self {
        self.on_select = Some(std::rc::Rc::new(f));
        self
    }

    pub fn on_toggle(mut self, f: impl Fn(&mut S, String) + 'static) -> Self {
        self.on_toggle = Some(std::rc::Rc::new(f));
        self
    }

    pub fn build(self, theme: &WinUiTheme) -> El {
        let Self {
            key,
            items,
            selection_mode,
            selected_ids,
            scrollable,
            width,
            height,
            on_select,
            on_toggle,
        } = self;
        let mut list = ListView::<S>::new(key_suffix(&key, "list"))
            .items(items)
            .selection_mode(selection_mode)
            .selected_ids(selected_ids)
            .compact(true)
            .scrollable(scrollable)
            .matched_pill(format!("{key}-selection-pill"));
        if let Some(on_select) = on_select {
            list = list.on_select(move |s: &mut S, id| on_select(s, id));
        }
        if let Some(on_toggle) = on_toggle {
            list = list.on_toggle(move |s: &mut S, id| on_toggle(s, id));
        }

        let mut root = el()
            .key(key)
            .role("group")
            .label("ListBox")
            .w_full()
            .radius(4.0)
            .fill(Color::TRANSPARENT)
            .border(1.0, theme.colors.card_stroke_default)
            .clip_rounded(4.0)
            .child(list.build(theme));
        if let Some(width) = width {
            root = root.w(width);
        }
        if let Some(height) = height {
            root = root.h(height);
        }
        root
    }
}
