//! WinUI 3 collection controls: ListView, ListBox, GridView, TreeView, FlipView,
//! ItemsRepeater, ItemsView, and DataGrid.
//!
//! Controls are controlled-component builders: application state owns selection, expansion,
//! sorting, and the active page; callbacks report requested changes back to that state.

use std::rc::Rc;

use rune::{Color, El, Tx, text};
use winui_tokens::WinUiTheme;

mod data_grid;
mod flip_view;
mod grid_view;
mod items_repeater;
mod list_view;
mod tree_view;

pub use data_grid::{
    ColumnWidth, DataGrid, DataGridColumn, DataGridRow, SortDirection, data_grid_text_cell,
};
pub use flip_view::FlipView;
pub use grid_view::{GridView, GridViewItem};
pub use items_repeater::{ItemsRepeater, ItemsView, ItemsViewItem, RepeaterLayout};
pub use list_view::{ListBox, ListView, ListViewItem, SelectionMode};
pub use tree_view::{TreeNode, TreeView};

#[cfg(test)]
mod tests;

pub(crate) type IdCallback<S> = Rc<dyn Fn(&mut S, String) + 'static>;
pub(crate) type IndexCallback<S> = Rc<dyn Fn(&mut S, usize) + 'static>;
pub(crate) type PressCallback<S> = Rc<dyn Fn(&mut S) + 'static>;

pub(crate) fn key_suffix(key: &str, suffix: &str) -> String {
    let mut out = String::with_capacity(key.len() + suffix.len() + 1);
    out.push_str(key);
    out.push('-');
    out.push_str(suffix);
    out
}

pub(crate) fn enabled_nav_index(
    items: &[(String, bool)],
    current: &str,
    offset: isize,
) -> Option<usize> {
    debug_assert_ne!(offset, 0);
    let start = items.iter().position(|(id, _)| id == current)? as isize;
    let len = items.len() as isize;
    let mut index = start + offset;
    while (0..len).contains(&index) {
        if items[index as usize].1 {
            return Some(index as usize);
        }
        index += offset;
    }
    None
}

pub(crate) fn enabled_edge_index(items: &[(String, bool)], end: bool) -> Option<usize> {
    if end {
        items.iter().rposition(|(_, enabled)| *enabled)
    } else {
        items.iter().position(|(_, enabled)| *enabled)
    }
}

pub(crate) fn focus_reveal_and_select<S>(
    s: &mut S,
    tx: &mut Tx,
    callback: &IdCallback<S>,
    key: String,
    id: String,
) {
    tx.scroll_into_view(key.clone());
    tx.focus(key, true);
    callback(s, id);
}

pub(crate) fn body_text(content: impl Into<String>, color: Color, theme: &WinUiTheme) -> El {
    text(content).font(theme.typeface().body).color(color)
}

pub(crate) fn caption_text(content: impl Into<String>, color: Color, theme: &WinUiTheme) -> El {
    text(content).font(theme.typeface().caption).color(color)
}
