use std::rc::Rc;

use rune::{Color, Cursor, El, Key, KeyEvent, Mods, ScrollSpec, Tx, el};
use winui_icons::FluentIcon;
use winui_tokens::{WinUiRadii, WinUiTheme};

use winui_controls_core::apply_focus_visual;
use winui_controls_core::primitives::control_micro_motion;

use super::list_view::SelectionMode;
use super::{
    IdCallback, enabled_edge_index, enabled_nav_index, focus_reveal_and_select, key_suffix,
};

/// One content tile in a WinUI `GridView`.
pub struct GridViewItem {
    pub id: String,
    pub content: El,
    pub selected: bool,
    pub enabled: bool,
}

impl GridViewItem {
    pub fn new(id: impl Into<String>, content: El) -> Self {
        Self {
            id: id.into(),
            content,
            selected: false,
            enabled: true,
        }
    }

    pub fn selected(mut self, selected: bool) -> Self {
        self.selected = selected;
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

fn check_badge(key: String, theme: &WinUiTheme) -> El {
    el().key(key)
        .pin(None, Some(4.0), Some(4.0), None)
        .size(20.0, 20.0)
        .radius(10.0)
        .fill(theme.colors.accent_fill_default)
        .center()
        .a11y_hidden()
        .child(FluentIcon::Checkmark.el(12.0, theme.colors.text_on_accent_primary))
}

fn keyboard_columns(
    columns: Option<usize>,
    width: Option<f32>,
    min_tile_width: f32,
    gap: f32,
) -> usize {
    if let Some(columns) = columns {
        return columns.max(1);
    }
    let Some(width) = width else { return 1 };
    let track = min_tile_width.max(1.0) + gap.max(0.0);
    ((width + gap.max(0.0)) / track).floor().max(1.0) as usize
}

/// A responsive multi-column Windows 11 WinUI 3 `GridView`.
///
/// Tiles are arbitrary Rune content. Selection is controlled per [`GridViewItem`]; activation
/// reports the tile id through `on_select` for single selection or `on_toggle` for multiple and
/// extended selection.
pub struct GridView<S> {
    key: String,
    items: Vec<GridViewItem>,
    selection_mode: SelectionMode,
    min_tile_width: f32,
    columns: Option<usize>,
    gap: f32,
    scrollable: bool,
    width: Option<f32>,
    height: Option<f32>,
    on_select: Option<IdCallback<S>>,
    on_toggle: Option<IdCallback<S>>,
}

impl<S: 'static> GridView<S> {
    pub fn new(key: impl Into<String>) -> Self {
        Self {
            key: key.into(),
            items: Vec::new(),
            selection_mode: SelectionMode::Single,
            min_tile_width: 160.0,
            columns: None,
            gap: 8.0,
            scrollable: true,
            width: None,
            height: None,
            on_select: None,
            on_toggle: None,
        }
    }

    pub fn items(mut self, items: impl IntoIterator<Item = GridViewItem>) -> Self {
        self.items = items.into_iter().collect();
        self
    }

    pub fn item(mut self, item: GridViewItem) -> Self {
        self.items.push(item);
        self
    }

    pub fn selection_mode(mut self, mode: SelectionMode) -> Self {
        self.selection_mode = mode;
        self
    }

    /// Uses a CSS-like `repeat(auto-fill, minmax(min_width, 1fr))` track layout.
    pub fn min_tile_width(mut self, width: f32) -> Self {
        self.min_tile_width = width;
        self.columns = None;
        self
    }

    /// Uses exactly `columns` equal-width tracks instead of auto-fill sizing.
    pub fn columns(mut self, columns: usize) -> Self {
        self.columns = Some(columns.max(1));
        self
    }

    pub fn gap(mut self, gap: f32) -> Self {
        self.gap = gap.max(0.0);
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
            min_tile_width,
            columns,
            gap,
            scrollable,
            width,
            height,
            on_select,
            on_toggle,
        } = self;
        let radii = WinUiRadii::default();
        let count = items.len();
        let keyboard_callback = on_select.clone().or_else(|| on_toggle.clone());
        let nav_items = Rc::new(
            items
                .iter()
                .map(|item| (item.id.clone(), item.enabled))
                .collect::<Vec<_>>(),
        );
        let nav_columns = keyboard_columns(columns, width, min_tile_width, gap);
        let mut tiles = Vec::with_capacity(count);
        for (index, item) in items.into_iter().enumerate() {
            let id = item.id;
            let enabled = item.enabled;
            let selected = item.selected && selection_mode.allows_selection();
            let border = if selected {
                theme.colors.accent_fill_default
            } else {
                Color::TRANSPARENT
            };
            let tile_key = format!("{key}-item-{id}");
            let mut tile = el()
                .key(tile_key.clone())
                .role("gridcell")
                .label(id.clone())
                .position_in_set(index + 1, count)
                .focus_selected(selected)
                .w_full()
                .radius(radii.list_item)
                .fill(if selected {
                    theme.colors.subtle_fill_secondary
                } else {
                    Color::TRANSPARENT
                })
                .border(2.0, border)
                .clip_rounded(radii.list_item)
                .hit()
                .focusable(enabled && selection_mode.allows_selection())
                .press_on_return()
                .cursor(Cursor::Pointer)
                .child(item.content);
            tile = tile
                .hover_fill(theme.colors.subtle_fill_secondary)
                .press_fill(theme.colors.subtle_fill_tertiary);
            if selected {
                tile = tile.child(check_badge(key_suffix(&tile_key, "check"), theme));
            }

            tile = control_micro_motion(tile);
            tile = apply_focus_visual(tile, theme, radii.list_item);
            if !enabled {
                tile = tile.disabled(true).focusable(false);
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
                    tile = tile.on_press(move |s: &mut S| callback(s, id_value.clone()));
                }
                if let Some(callback) = keyboard_callback.clone() {
                    let control_key = key.clone();
                    let current_id = id.clone();
                    let nav_items = nav_items.clone();
                    tile = tile.on_key(move |s: &mut S, ev: &KeyEvent, tx: &mut Tx| {
                        if ev.mods != Mods::default() {
                            return false;
                        }
                        let vertical = nav_columns as isize;
                        let target_index = match &ev.key {
                            Key::Right => enabled_nav_index(nav_items.as_slice(), &current_id, 1),
                            Key::Left => enabled_nav_index(nav_items.as_slice(), &current_id, -1),
                            Key::Down => {
                                enabled_nav_index(nav_items.as_slice(), &current_id, vertical)
                            }
                            Key::Up => {
                                enabled_nav_index(nav_items.as_slice(), &current_id, -vertical)
                            }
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
                                    format!("{control_key}-item-{target_id}"),
                                    target_id,
                                );
                            }
                        }
                        true
                    });
                }
            }
            tiles.push(tile);
        }

        let mut grid = el()
            .key(key_suffix(&key, "tiles"))
            .w_full()
            .items_start()
            .gaps(gap, gap)
            .children(tiles);
        grid = if let Some(columns) = columns {
            grid.equal_columns(columns)
        } else {
            grid.auto_fill_columns(min_tile_width)
        };

        let mut root = el()
            .key(key)
            .role("grid")
            .label("GridView")
            .multiselectable(selection_mode.is_multi())
            .directional_focus()
            .w_full()
            .min_h(0.0)
            .child(grid);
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
        root
    }
}
