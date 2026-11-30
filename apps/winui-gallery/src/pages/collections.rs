use winui_rune::controls::collections as co;
use winui_rune::prelude::*;
use winui_rune::rune::{El, col, el, row, text};

use crate::state::{Page, State};

use super::{caption, section_card, strong};

fn icon(i: FluentIcon) -> IconSource {
    IconSource::Fluent(i)
}
fn item_label(theme: &WinUiTheme, label: &'static str) -> El {
    el().center().padding(8.0).child(caption(theme, label))
}

pub fn page(state: &State, theme: &WinUiTheme) -> El {
    let c = &state.collections;
    let items = [
        "Photos",
        "Documents",
        "Music",
        "Videos",
        "Downloads",
        "Desktop",
    ];
    let mut list = co::ListView::<State>::new("collection-list")
        .selection_mode(co::SelectionMode::Multiple)
        .selected_ids(c.list_multi.iter().cloned())
        .height(210.0)
        .on_toggle(|s: &mut State, id| {
            if let Some(position) = s.collections.list_multi.iter().position(|item| item == &id) {
                s.collections.list_multi.remove(position);
            } else {
                s.collections.list_multi.push(id);
            }
        });
    for (i, label) in items.iter().enumerate() {
        list = list.item(
            co::ListViewItem::new(format!("item-{i}"), *label)
                .subtitle(format!("{} items", 20 + i * 4))
                .icon(icon(if i % 2 == 0 {
                    FluentIcon::Folder
                } else {
                    FluentIcon::Document
                })),
        );
    }

    let mut listbox = co::ListBox::<State>::new("collection-listbox")
        .selection_mode(co::SelectionMode::Single)
        .selected(c.list_selected.clone())
        .height(170.0)
        .on_select(|s: &mut State, id| s.collections.list_selected = id);
    for (i, label) in items.iter().enumerate() {
        listbox = listbox.item(
            co::ListViewItem::new(format!("lb-{i}"), *label).icon(icon(FluentIcon::Checkmark)),
        );
    }

    let mut grid = co::GridView::<State>::new("collection-grid")
        .selection_mode(co::SelectionMode::Single)
        .min_tile_width(96.0)
        .gap(10.0)
        .height(190.0)
        .on_select(|s: &mut State, id| s.collections.grid_selected = id);
    for (i, label) in items.iter().enumerate() {
        let id = format!("grid-{i}");
        grid = grid.item(
            co::GridViewItem::new(
                id.clone(),
                col()
                    .center()
                    .gap(6.0)
                    .padding(10.0)
                    .child(FluentIcon::Photo.el(28.0, theme.colors.accent_fill_default))
                    .child(caption(theme, *label)),
            )
            .selected(c.grid_selected == id),
        );
    }

    let root_children = vec![
        co::TreeNode::new("tree-controls", "Controls").icon(icon(FluentIcon::AllApps)),
        co::TreeNode::branch(
            "tree-input",
            "Input",
            vec![
                co::TreeNode::new("tree-button", "Button")
                    .icon(icon(FluentIcon::CheckboxComposite)),
                co::TreeNode::new("tree-checkbox", "CheckBox")
                    .icon(icon(FluentIcon::CheckboxComposite)),
            ],
        )
        .expanded(c.tree_expanded)
        .icon(icon(FluentIcon::Edit)),
    ];
    let tree = co::TreeView::<State>::new("collection-tree")
        .nodes(vec![
            co::TreeNode::branch("tree-winui", "WinUI", root_children)
                .expanded(c.tree_expanded)
                .selected(c.tree_selected == "tree-winui")
                .icon(icon(FluentIcon::Library)),
        ])
        .height(230.0)
        .on_select(|s: &mut State, id| s.collections.tree_selected = id)
        .on_toggle_expand(|s: &mut State, _id| {
            s.collections.tree_expanded = !s.collections.tree_expanded;
        })
        .build(theme);

    let flip = co::FlipView::<State>::new("collection-flip")
        .slides([
            centered_slide(theme, "Slide 1", 0.20),
            centered_slide(theme, "Slide 2", 0.38),
            centered_slide(theme, "Slide 3", 0.56),
        ])
        .selected(c.flip_selected)
        .width(420.0)
        .height(180.0)
        .on_select(|s: &mut State, index| s.collections.flip_selected = index)
        .on_previous(|s: &mut State| {
            s.collections.flip_selected = s.collections.flip_selected.saturating_sub(1)
        })
        .on_next(|s: &mut State| {
            s.collections.flip_selected = (s.collections.flip_selected + 1).min(2)
        })
        .build(theme);

    let mut repeater_items = Vec::new();
    for i in 0..10 {
        repeater_items.push(item_label(
            theme,
            match i {
                0 => "One",
                1 => "Two",
                2 => "Three",
                3 => "Four",
                4 => "Five",
                5 => "Six",
                6 => "Seven",
                7 => "Eight",
                8 => "Nine",
                _ => "Ten",
            },
        ));
    }
    let repeater = co::ItemsRepeater::new("collection-repeater")
        .items(repeater_items)
        .layout(co::RepeaterLayout::uniform_grid(96.0, 8.0))
        .build();

    let mut items_view = co::ItemsView::<State>::new("collection-itemsview")
        .layout(co::RepeaterLayout::uniform_grid(110.0, 8.0))
        .selection_mode(co::SelectionMode::Single)
        .selected(c.items_selected.clone())
        .header_text("ItemsView", theme)
        .height(170.0)
        .on_select(|s: &mut State, id| s.collections.items_selected = id);
    for i in 0..8 {
        items_view = items_view.item(co::ItemsViewItem::new(
            format!("iv-{i}"),
            item_label(theme, "Item"),
        ));
    }

    let dg = co::DataGrid::<State>::new("collection-datagrid")
        .columns(vec![
            co::DataGridColumn::fixed("name", "Name", 180.0).sortable(true),
            co::DataGridColumn::flex("kind", "Type", 1.0).sortable(true),
            co::DataGridColumn::fixed("modified", "Modified", 130.0).sortable(true),
        ])
        .rows(vec![
            co::DataGridRow::new("row-1")
                .cells(vec![
                    co::data_grid_text_cell("Button", theme),
                    co::data_grid_text_cell("Basic input", theme),
                    co::data_grid_text_cell("Today", theme),
                ])
                .selected(c.data_selected == "row-1"),
            co::DataGridRow::new("row-2")
                .cells(vec![
                    co::data_grid_text_cell("NavigationView", theme),
                    co::data_grid_text_cell("Navigation", theme),
                    co::data_grid_text_cell("Yesterday", theme),
                ])
                .selected(c.data_selected == "row-2"),
            co::DataGridRow::new("row-3")
                .cells(vec![
                    co::data_grid_text_cell("SettingsCard", theme),
                    co::data_grid_text_cell("Layout", theme),
                    co::data_grid_text_cell("Last week", theme),
                ])
                .selected(c.data_selected == "row-3"),
        ])
        .selection_mode(co::SelectionMode::Single)
        .sort(c.data_sort_column.clone(), c.data_sort_direction)
        .alternating_rows(true)
        .height(210.0)
        .on_select(|s: &mut State, id| s.collections.data_selected = id)
        .on_sort(|s: &mut State, column, direction| {
            s.collections.data_sort_column = Some(column);
            s.collections.data_sort_direction = direction;
        })
        .build(theme);

    super::page_shell(
        state,
        Page::Collections,
        vec![
            section_card(
                theme,
                "collections-list-card",
                "ListView and ListBox",
                row().gap(20.0).children(vec![
                    col()
                        .grow(1.0)
                        .gap(8.0)
                        .child(strong(theme, "ListView multiple"))
                        .child(list.build(theme)),
                    col()
                        .grow(1.0)
                        .gap(8.0)
                        .child(strong(theme, "ListBox single"))
                        .child(listbox.build(theme)),
                ]),
            ),
            section_card(
                theme,
                "collections-grid-card",
                "GridView and TreeView",
                row().gap(20.0).children(vec![
                    col().grow(1.0).child(grid.build(theme)),
                    col().grow(1.0).child(tree),
                ]),
            ),
            section_card(
                theme,
                "collections-flip-card",
                "FlipView, ItemsRepeater, and ItemsView",
                col()
                    .gap(18.0)
                    .child(flip)
                    .child(row().gap(18.0).children(vec![
                        col()
                            .grow(1.0)
                            .gap(8.0)
                            .child(strong(theme, "ItemsRepeater"))
                            .child(repeater),
                        col().grow(1.0).child(items_view.build(theme)),
                    ])),
            ),
            section_card(theme, "collections-datagrid-card", "DataGrid", dg),
        ],
    )
}

fn centered_slide(theme: &WinUiTheme, label: &'static str, alpha: f32) -> El {
    el().w_full()
        .h_full()
        .center()
        .fill(theme.colors.accent_fill_default.alpha(alpha))
        .child(
            text(label)
                .font(WinUiType::medeo().title)
                .color(theme.colors.text_primary),
        )
}
