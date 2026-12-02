use std::rc::Rc;

use rune::{Color, Cursor, El, ScrollSpec, col, el, row};
use winui_icons::FluentIcon;
use winui_tokens::WinUiTheme;

use winui_controls_core::primitives::control_micro_motion;
use winui_controls_core::{apply_focus_visual, selection_pill_vertical_with_radius, winui_text};

use super::list_view::SelectionMode;
use super::{IdCallback, body_text, key_suffix};

/// Width behavior for one [`DataGridColumn`].
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum ColumnWidth {
    Fixed(f32),
    Flex(f32),
}

impl ColumnWidth {
    fn apply(self, element: El) -> El {
        match self {
            Self::Fixed(width) => element.w(width.max(0.0)),
            Self::Flex(weight) => element.w(0.0).grow(weight.max(0.0)).shrink(),
        }
    }
}

/// Sort direction shown in a data-grid header and reported by `on_sort`.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum SortDirection {
    #[default]
    Ascending,
    Descending,
}

impl SortDirection {
    pub const fn toggled(self) -> Self {
        match self {
            Self::Ascending => Self::Descending,
            Self::Descending => Self::Ascending,
        }
    }
}

/// One WinUI/Community-Toolkit-style data-grid column.
#[derive(Clone, Debug, PartialEq)]
pub struct DataGridColumn {
    pub id: String,
    pub header: String,
    pub width: ColumnWidth,
    pub sortable: bool,
}

impl DataGridColumn {
    pub fn new(id: impl Into<String>, header: impl Into<String>, width: ColumnWidth) -> Self {
        Self {
            id: id.into(),
            header: header.into(),
            width,
            sortable: false,
        }
    }

    pub fn fixed(id: impl Into<String>, header: impl Into<String>, width: f32) -> Self {
        Self::new(id, header, ColumnWidth::Fixed(width))
    }

    pub fn flex(id: impl Into<String>, header: impl Into<String>, weight: f32) -> Self {
        Self::new(id, header, ColumnWidth::Flex(weight))
    }

    pub fn sortable(mut self, sortable: bool) -> Self {
        self.sortable = sortable;
        self
    }
}

/// One controlled row. Cell elements are matched to columns by index.
pub struct DataGridRow {
    pub id: String,
    pub cells: Vec<El>,
    pub selected: bool,
    pub enabled: bool,
}

impl DataGridRow {
    pub fn new(id: impl Into<String>) -> Self {
        Self {
            id: id.into(),
            cells: Vec::new(),
            selected: false,
            enabled: true,
        }
    }

    pub fn cells(mut self, cells: impl IntoIterator<Item = El>) -> Self {
        self.cells = cells.into_iter().collect();
        self
    }

    pub fn cell(mut self, cell: El) -> Self {
        self.cells.push(cell);
        self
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

const FIRST_COLUMN_LEFT_PADDING: f32 = 20.0;

fn cell_host(key: String, column: &DataGridColumn, content: El, header: bool) -> El {
    let host = row()
        .key(key)
        .min_h(36.0)
        .center_y()
        .px(12.0)
        .child(content);
    let host = column.width.apply(host);
    if header { host } else { host.shrink() }
}

fn pill_overlay(theme: &WinUiTheme, key: String) -> El {
    let pill_key = key_suffix(&key, "indicator");
    el().key(key)
        .pin(Some(0.0), Some(0.0), None, Some(0.0))
        .w(3.0)
        .center_y()
        .a11y_hidden()
        .child(selection_pill_vertical_with_radius(theme, 1.5, None).key(pill_key))
}

/// A Windows 11 Community Toolkit / WinUI 3 styled `DataGrid`.
///
/// Sorting and selection are controlled: clicking a sortable header reports the column and the
/// requested direction through `on_sort`; applications reorder their row model and pass it back
/// in. Rows report selection through `on_select` or `on_toggle` according to `SelectionMode`.
pub struct DataGrid<S> {
    key: String,
    columns: Vec<DataGridColumn>,
    rows: Vec<DataGridRow>,
    selection_mode: SelectionMode,
    sort_column: Option<String>,
    sort_direction: SortDirection,
    alternating_rows: bool,
    width: Option<f32>,
    height: Option<f32>,
    on_select: Option<IdCallback<S>>,
    on_toggle: Option<IdCallback<S>>,
    on_sort: Option<Rc<dyn Fn(&mut S, String, SortDirection) + 'static>>,
}

impl<S: 'static> DataGrid<S> {
    pub fn new(key: impl Into<String>) -> Self {
        Self {
            key: key.into(),
            columns: Vec::new(),
            rows: Vec::new(),
            selection_mode: SelectionMode::Single,
            sort_column: None,
            sort_direction: SortDirection::Ascending,
            alternating_rows: true,
            width: None,
            height: None,
            on_select: None,
            on_toggle: None,
            on_sort: None,
        }
    }

    pub fn columns(mut self, columns: impl IntoIterator<Item = DataGridColumn>) -> Self {
        self.columns = columns.into_iter().collect();
        self
    }

    pub fn column(mut self, column: DataGridColumn) -> Self {
        self.columns.push(column);
        self
    }

    pub fn rows(mut self, rows: impl IntoIterator<Item = DataGridRow>) -> Self {
        self.rows = rows.into_iter().collect();
        self
    }

    pub fn row(mut self, row: DataGridRow) -> Self {
        self.rows.push(row);
        self
    }

    pub fn selection_mode(mut self, mode: SelectionMode) -> Self {
        self.selection_mode = mode;
        self
    }

    pub fn sort(mut self, column: Option<String>, direction: SortDirection) -> Self {
        self.sort_column = column;
        self.sort_direction = direction;
        self
    }

    pub fn alternating_rows(mut self, alternating: bool) -> Self {
        self.alternating_rows = alternating;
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
        self.on_select = Some(Rc::new(f));
        self
    }

    pub fn on_toggle(mut self, f: impl Fn(&mut S, String) + 'static) -> Self {
        self.on_toggle = Some(Rc::new(f));
        self
    }

    pub fn on_sort(mut self, f: impl Fn(&mut S, String, SortDirection) + 'static) -> Self {
        self.on_sort = Some(Rc::new(f));
        self
    }

    fn header_cell(&self, theme: &WinUiTheme, column: &DataGridColumn, column_index: usize) -> El {
        let sorted = self.sort_column.as_deref() == Some(column.id.as_str());
        let mut content = row()
            .key(format!("{}-header-{}-content", self.key, column.id))
            .center_y()
            .gap(4.0)
            .child(
                winui_text(
                    column.header.clone(),
                    theme.typeface().body_strong,
                    theme.colors.text_secondary,
                )
                .a11y_hidden(),
            );
        if sorted {
            let icon = match self.sort_direction {
                SortDirection::Ascending => FluentIcon::ChevronUp,
                SortDirection::Descending => FluentIcon::ChevronDown,
            };
            content = content.child(
                icon.el(10.0, theme.colors.text_secondary)
                    .key(format!("{}-sort-{}", self.key, column.id))
                    .a11y_hidden(),
            );
        }

        let mut host = cell_host(
            format!("{}-header-{}", self.key, column.id),
            column,
            content,
            true,
        );
        if column_index == 0 {
            host = host.pl(FIRST_COLUMN_LEFT_PADDING);
        }
        let mut cell = host
            .role("columnheader")
            .label(column.header.clone())
            .position_in_set(column_index + 1, self.columns.len())
            .fill(Color::TRANSPARENT);
        if column.sortable {
            cell = cell
                .hit()
                .focusable(true)
                .press_on_return()
                .cursor(Cursor::Pointer)
                .hover_fill(theme.colors.subtle_fill_secondary)
                .press_fill(theme.colors.subtle_fill_tertiary);

            cell = control_micro_motion(cell);
            cell = apply_focus_visual(cell, theme, 0.0);
            if let Some(on_sort) = self.on_sort.clone() {
                let column_id = column.id.clone();
                let direction = if sorted {
                    self.sort_direction.toggled()
                } else {
                    SortDirection::Ascending
                };
                cell = cell.on_press(move |s: &mut S| {
                    on_sort(s, column_id.clone(), direction);
                });
            }
        }
        cell
    }

    pub fn build(self, theme: &WinUiTheme) -> El {
        let key = self.key.clone();
        let columns = self.columns.clone();
        let mut header = row()
            .key(key_suffix(&key, "header"))
            .role("row")
            .w_full()
            .min_h(36.0)
            .fill(theme.colors.card_bg_secondary)
            .border_sides([0.0, 0.0, 1.0, 0.0], theme.colors.divider_stroke_default);
        for (index, column) in columns.iter().enumerate() {
            header = header.child(self.header_cell(theme, column, index));
        }

        let row_count = self.rows.len();
        let mut body_rows = col().key(key_suffix(&key, "rows")).w_full();
        for (row_index, grid_row) in self.rows.into_iter().enumerate() {
            let id = grid_row.id;
            let enabled = grid_row.enabled;
            let selected = grid_row.selected && self.selection_mode.allows_selection();
            let rest = if selected {
                theme.colors.subtle_fill_secondary
            } else if self.alternating_rows && row_index % 2 == 1 {
                theme.colors.subtle_fill_secondary
            } else {
                Color::TRANSPARENT
            };
            let row_key = format!("{key}-row-{id}");
            let mut cell_row = row()
                .key(key_suffix(&row_key, "cells"))
                .w_full()
                .min_h(36.0)
                .center_y();
            let mut cells = grid_row.cells.into_iter();
            for (column_index, column) in columns.iter().enumerate() {
                let cell = cells.next().unwrap_or_else(el);
                let mut host = cell_host(
                    format!("{row_key}-cell-{column_index}"),
                    column,
                    cell,
                    false,
                );
                if column_index == 0 {
                    host = host.pl(FIRST_COLUMN_LEFT_PADDING);
                }
                cell_row = cell_row.child(host);
            }

            let mut row_el = el()
                .key(row_key.clone())
                .role("row")
                .label(id.clone())
                .position_in_set(row_index + 1, row_count)
                .focus_selected(selected)
                .w_full()
                .min_h(36.0)
                .fill(rest)
                .hit()
                .focusable(enabled && self.selection_mode.allows_selection())
                .press_on_return()
                .cursor(Cursor::Pointer)
                .child(cell_row);
            row_el = if selected {
                row_el
                    .hover_fill(theme.colors.subtle_fill_tertiary)
                    .press_fill(theme.colors.subtle_fill_tertiary)
                    .child(pill_overlay(theme, key_suffix(&row_key, "pill-host")))
            } else {
                row_el
                    .hover_fill(theme.colors.subtle_fill_secondary)
                    .press_fill(theme.colors.subtle_fill_tertiary)
            };

            row_el = control_micro_motion(row_el);
            row_el = apply_focus_visual(row_el, theme, 0.0);
            if !enabled {
                row_el = row_el.disabled(true).focusable(false);
            } else if self.selection_mode.allows_selection() {
                let callback = match self.selection_mode {
                    SelectionMode::None => None,
                    SelectionMode::Single => {
                        self.on_select.clone().or_else(|| self.on_toggle.clone())
                    }
                    SelectionMode::Multiple | SelectionMode::Extended => {
                        self.on_toggle.clone().or_else(|| self.on_select.clone())
                    }
                };
                if let Some(callback) = callback {
                    let id_value = id.clone();
                    row_el = row_el.on_press(move |s: &mut S| callback(s, id_value.clone()));
                }
            }
            body_rows = body_rows.child(row_el);
        }

        let body = col()
            .key(key_suffix(&key, "body"))
            .w_full()
            .min_h(0.0)
            .grow(1.0)
            .scroll(ScrollSpec {
                stick_bottom: false,
            })
            .child(body_rows);

        let mut root = col()
            .key(key)
            .role("grid")
            .label("DataGrid")
            .multiselectable(self.selection_mode.is_multi())
            .focus_group()
            .w_full()
            .min_h(0.0)
            .radius(4.0)
            .fill(theme.colors.card_bg_default)
            .border(1.0, theme.colors.card_stroke_default)
            .clip_rounded(4.0)
            .child(header)
            .child(body);
        if let Some(width) = self.width {
            root = root.w(width);
        }
        if let Some(height) = self.height {
            root = root.h(height);
        }
        root
    }
}

/// Convenience constructor for a body-styled text cell in the caller's active theme.
pub fn data_grid_text_cell(content: impl Into<String>, theme: &WinUiTheme) -> El {
    body_text(content, theme.colors.text_primary, theme)
}
