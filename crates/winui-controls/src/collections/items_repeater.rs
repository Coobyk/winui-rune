use rune::{Color, Cursor, El, ScrollSpec, col, el, row};
use winui_tokens::{WinUiRadii, WinUiTheme};

use crate::{apply_focus_visual, selection_pill_vertical_with_radius};

use super::list_view::SelectionMode;
use super::{IdCallback, body_text, caption_text, key_suffix};

/// Layout strategy used by [`ItemsRepeater`].
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum RepeaterLayout {
    StackVertical { gap: f32 },
    StackHorizontal { gap: f32 },
    UniformGrid { min_item_width: f32, gap: f32 },
}

impl Default for RepeaterLayout {
    fn default() -> Self {
        Self::StackVertical { gap: 0.0 }
    }
}

impl RepeaterLayout {
    pub const fn stack_vertical(gap: f32) -> Self {
        Self::StackVertical { gap }
    }

    pub const fn stack_horizontal(gap: f32) -> Self {
        Self::StackHorizontal { gap }
    }

    pub const fn uniform_grid(min_item_width: f32, gap: f32) -> Self {
        Self::UniformGrid {
            min_item_width,
            gap,
        }
    }
}

/// WinUI's layout-driven item repeater. It owns no selection or virtualization policy; it only
/// arranges the supplied elements with the requested layout.
pub struct ItemsRepeater {
    key: String,
    items: Vec<El>,
    layout: RepeaterLayout,
}

impl ItemsRepeater {
    pub fn new(key: impl Into<String>) -> Self {
        Self {
            key: key.into(),
            items: Vec::new(),
            layout: RepeaterLayout::default(),
        }
    }

    pub fn items(mut self, items: impl IntoIterator<Item = El>) -> Self {
        self.items = items.into_iter().collect();
        self
    }

    pub fn item(mut self, item: El) -> Self {
        self.items.push(item);
        self
    }

    pub fn layout(mut self, layout: RepeaterLayout) -> Self {
        self.layout = layout;
        self
    }

    pub fn build(self) -> El {
        match self.layout {
            RepeaterLayout::StackVertical { gap } => col()
                .key(self.key)
                .role("group")
                .w_full()
                .gap(gap.max(0.0))
                .children(self.items),
            RepeaterLayout::StackHorizontal { gap } => row()
                .key(self.key)
                .role("group")
                .gap(gap.max(0.0))
                .children(self.items),
            RepeaterLayout::UniformGrid {
                min_item_width,
                gap,
            } => el()
                .key(self.key)
                .role("group")
                .w_full()
                .items_start()
                .auto_fill_columns(min_item_width)
                .gaps(gap.max(0.0), gap.max(0.0))
                .children(self.items),
        }
    }
}

/// One selectable item hosted by an [`ItemsView`].
pub struct ItemsViewItem {
    pub id: String,
    pub content: El,
    pub enabled: bool,
}

impl ItemsViewItem {
    pub fn new(id: impl Into<String>, content: El) -> Self {
        Self {
            id: id.into(),
            content,
            enabled: true,
        }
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

fn pill_overlay(theme: &WinUiTheme, key: String, matched_id: Option<&str>) -> El {
    let pill_key = key_suffix(&key, "indicator");
    el().key(key)
        .pin(Some(0.0), Some(0.0), None, Some(0.0))
        .w(3.0)
        .center_y()
        .a11y_hidden()
        .child(selection_pill_vertical_with_radius(theme, 1.5, matched_id).key(pill_key))
}

/// A scrollable, selection-aware WinUI `ItemsView` wrapper around [`ItemsRepeater`].
pub struct ItemsView<S> {
    key: String,
    items: Vec<ItemsViewItem>,
    layout: RepeaterLayout,
    selection_mode: SelectionMode,
    selected_ids: Vec<String>,
    header: Option<El>,
    empty_state: Option<El>,
    scrollable: bool,
    width: Option<f32>,
    height: Option<f32>,
    on_select: Option<IdCallback<S>>,
    on_toggle: Option<IdCallback<S>>,
}

impl<S: 'static> ItemsView<S> {
    pub fn new(key: impl Into<String>) -> Self {
        Self {
            key: key.into(),
            items: Vec::new(),
            layout: RepeaterLayout::default(),
            selection_mode: SelectionMode::Single,
            selected_ids: Vec::new(),
            header: None,
            empty_state: None,
            scrollable: true,
            width: None,
            height: None,
            on_select: None,
            on_toggle: None,
        }
    }

    pub fn items(mut self, items: impl IntoIterator<Item = ItemsViewItem>) -> Self {
        self.items = items.into_iter().collect();
        self
    }

    pub fn item(mut self, item: ItemsViewItem) -> Self {
        self.items.push(item);
        self
    }

    pub fn layout(mut self, layout: RepeaterLayout) -> Self {
        self.layout = layout;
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

    pub fn header(mut self, header: El) -> Self {
        self.header = Some(header);
        self
    }

    pub fn header_text(mut self, header: impl Into<String>, theme: &WinUiTheme) -> Self {
        self.header = Some(
            body_text(header, theme.colors.text_primary).key(key_suffix(&self.key, "header-text")),
        );
        self
    }

    pub fn empty_state(mut self, empty: El) -> Self {
        self.empty_state = Some(empty);
        self
    }

    pub fn empty_text(mut self, empty: impl Into<String>, theme: &WinUiTheme) -> Self {
        self.empty_state = Some(
            caption_text(empty, theme.colors.text_secondary)
                .key(key_suffix(&self.key, "empty-text")),
        );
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
            layout,
            selection_mode,
            selected_ids,
            header,
            empty_state,
            scrollable,
            width,
            height,
            on_select,
            on_toggle,
        } = self;
        let radii = WinUiRadii::default();
        let count = items.len();
        let pill_id = format!("{key}-selection-pill");
        let mut rendered = Vec::with_capacity(count);
        for (index, item) in items.into_iter().enumerate() {
            let id = item.id;
            let enabled = item.enabled;
            let selected = selection_mode.allows_selection()
                && selected_ids.iter().any(|selected| selected == &id);
            let item_key = format!("{key}-item-{id}");
            let mut wrapper = el()
                .key(item_key.clone())
                .role("option")
                .label(id.clone())
                .position_in_set(index + 1, count)
                .focus_selected(selected)
                .w_full()
                .min_h(32.0)
                .padding(2.0)
                .radius(radii.list_item)
                .fill(if selected {
                    theme.colors.subtle_fill_secondary
                } else {
                    Color::TRANSPARENT
                })
                .clip_rounded(radii.list_item)
                .hit()
                .focusable(enabled && selection_mode.allows_selection())
                .press_on_return()
                .cursor(Cursor::Pointer)
                .child(item.content);
            wrapper = if selected {
                wrapper
                    .hover_fill(theme.colors.subtle_fill_tertiary)
                    .press_fill(theme.colors.subtle_fill_tertiary)
                    .child(pill_overlay(
                        theme,
                        key_suffix(&item_key, "pill-host"),
                        Some(&pill_id),
                    ))
            } else {
                wrapper
                    .hover_fill(theme.colors.subtle_fill_secondary)
                    .press_fill(theme.colors.subtle_fill_tertiary)
            };
            wrapper = apply_focus_visual(wrapper, theme, radii.list_item);
            if !enabled {
                wrapper = wrapper.disabled(true).focusable(false);
            } else if selection_mode.allows_selection() {
                let callback = match selection_mode {
                    SelectionMode::None => None,
                    SelectionMode::Single => on_select.clone().or_else(|| on_toggle.clone()),
                    SelectionMode::Multiple | SelectionMode::Extended => {
                        on_toggle.clone().or_else(|| on_select.clone())
                    }
                };
                if let Some(callback) = callback {
                    let id_value = id.clone();
                    wrapper = wrapper.on_press(move |s: &mut S| callback(s, id_value.clone()));
                }
            }
            rendered.push(wrapper);
        }

        let repeater = ItemsRepeater::new(key_suffix(&key, "repeater"))
            .layout(layout)
            .items(rendered)
            .build();
        let mut viewport = col()
            .key(key_suffix(&key, "items"))
            .role("listbox")
            .label("ItemsView items")
            .multiselectable(selection_mode.is_multi())
            .focus_group()
            .w_full()
            .min_h(0.0)
            .child(repeater);
        if scrollable {
            viewport = match layout {
                RepeaterLayout::StackHorizontal { .. } => viewport.scroll_x(),
                _ => viewport.scroll(ScrollSpec {
                    stick_bottom: false,
                }),
            };
        }

        let mut root = col()
            .key(key.clone())
            .role("group")
            .label("ItemsView")
            .w_full()
            .min_h(0.0)
            .gap(8.0);
        if let Some(header) = header {
            root = root.child(header);
        }
        if count == 0 {
            if let Some(empty_state) = empty_state {
                root = root.child(
                    el().key(key_suffix(&key, "empty"))
                        .w_full()
                        .min_h(64.0)
                        .center()
                        .child(empty_state),
                );
            }
        } else {
            root = root.child(viewport);
        }
        if let Some(width) = width {
            root = root.w(width);
        }
        if let Some(height) = height {
            root = root.h(height);
        }
        root
    }
}
