use std::rc::Rc;

use rune::{Color, Cursor, El, Key, KeyEvent, Mods, ScrollSpec, Tx, col, el, row};
use winui_icons::FluentIcon;
use winui_tokens::{WinUiRadii, WinUiTheme};

use winui_controls_core::primitives::control_micro_motion;
use winui_controls_core::{IconSource, apply_focus_visual, selection_pill_vertical_with_radius};

use super::list_view::SelectionMode;
use super::{IdCallback, body_text, enabled_nav_index, focus_reveal_and_select, key_suffix};

/// One recursive node in a WinUI `TreeView`.
#[derive(Clone, Debug, PartialEq)]
pub struct TreeNode {
    pub id: String,
    pub label: String,
    pub icon: Option<IconSource>,
    pub children: Vec<TreeNode>,
    pub expanded: bool,
    pub selected: bool,
    pub enabled: bool,
}

impl TreeNode {
    pub fn new(id: impl Into<String>, label: impl Into<String>) -> Self {
        Self {
            id: id.into(),
            label: label.into(),
            icon: None,
            children: Vec::new(),
            expanded: false,
            selected: false,
            enabled: true,
        }
    }

    pub fn branch(
        id: impl Into<String>,
        label: impl Into<String>,
        children: impl IntoIterator<Item = TreeNode>,
    ) -> Self {
        let mut node = Self::new(id, label);
        node.children = children.into_iter().collect();
        node
    }

    pub fn icon(mut self, icon: IconSource) -> Self {
        self.icon = Some(icon);
        self
    }

    pub fn children(mut self, children: impl IntoIterator<Item = TreeNode>) -> Self {
        self.children = children.into_iter().collect();
        self
    }

    pub fn child(mut self, child: TreeNode) -> Self {
        self.children.push(child);
        self
    }

    pub fn expanded(mut self, expanded: bool) -> Self {
        self.expanded = expanded;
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

    pub fn has_children(&self) -> bool {
        !self.children.is_empty()
    }
}

fn node_key(key: &str, id: &str) -> String {
    format!("{key}-item-{id}")
}

fn collect_visible_nav_items(nodes: &[TreeNode], out: &mut Vec<(String, bool)>) {
    for node in nodes {
        out.push((node.id.clone(), node.enabled));
        if node.expanded {
            collect_visible_nav_items(&node.children, out);
        }
    }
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

fn disclosure_button<S: 'static>(
    key: String,
    node_id: &str,
    label: &str,
    expanded: bool,
    enabled: bool,
    theme: &WinUiTheme,
    on_toggle_expand: &Option<IdCallback<S>>,
) -> El {
    let icon = if expanded {
        FluentIcon::ChevronDown
    } else {
        FluentIcon::ChevronRight
    };
    let verb = if expanded { "Collapse" } else { "Expand" };
    let mut button = el()
        .key(key)
        .role("button")
        .label(format!("{verb} {label}"))
        .size(40.0, 20.0)
        .center()
        .fill(Color::TRANSPARENT)
        .hit()
        .focusable(false)
        .cursor(Cursor::Pointer)
        .a11y_hidden()
        .child(icon.el(12.0, theme.colors.text_primary));
    if enabled {
        if let Some(callback) = on_toggle_expand.clone() {
            let id_value = node_id.to_string();
            button = button.on_press(move |s: &mut S| callback(s, id_value.clone()));
        }
    } else {
        button = button.disabled(true);
    }
    control_micro_motion(button)
}

/// A recursive Windows 11 WinUI 3 `TreeView` with disclosure chevrons, optional icons,
/// selection pill, and controlled expansion/selection state.
pub struct TreeView<S> {
    key: String,
    nodes: Vec<TreeNode>,
    selection_mode: SelectionMode,
    indentation: f32,
    scrollable: bool,
    width: Option<f32>,
    height: Option<f32>,
    matched_pill: Option<String>,
    on_select: Option<IdCallback<S>>,
    on_toggle_expand: Option<IdCallback<S>>,
}

impl<S: 'static> TreeView<S> {
    pub fn new(key: impl Into<String>) -> Self {
        let key = key.into();
        Self {
            matched_pill: Some(format!("{key}-selection-pill")),
            key,
            nodes: Vec::new(),
            selection_mode: SelectionMode::Single,
            indentation: 16.0,
            scrollable: true,
            width: None,
            height: None,
            on_select: None,
            on_toggle_expand: None,
        }
    }

    pub fn nodes(mut self, nodes: impl IntoIterator<Item = TreeNode>) -> Self {
        self.nodes = nodes.into_iter().collect();
        self
    }

    pub fn node(mut self, node: TreeNode) -> Self {
        self.nodes.push(node);
        self
    }

    pub fn selection_mode(mut self, mode: SelectionMode) -> Self {
        self.selection_mode = mode;
        self
    }

    pub fn indentation(mut self, indentation: f32) -> Self {
        self.indentation = indentation.max(0.0);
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

    pub fn matched_pill(mut self, id: impl Into<String>) -> Self {
        self.matched_pill = Some(id.into());
        self
    }

    pub fn no_matched_pill(mut self) -> Self {
        self.matched_pill = None;
        self
    }

    pub fn on_select(mut self, f: impl Fn(&mut S, String) + 'static) -> Self {
        self.on_select = Some(std::rc::Rc::new(f));
        self
    }

    pub fn on_toggle_expand(mut self, f: impl Fn(&mut S, String) + 'static) -> Self {
        self.on_toggle_expand = Some(std::rc::Rc::new(f));
        self
    }

    #[allow(clippy::too_many_arguments)]
    fn push_node(
        mut list: El,
        control_key: &str,
        node: &TreeNode,
        depth: usize,
        position: usize,
        sibling_count: usize,
        indentation: f32,
        selection_mode: SelectionMode,
        theme: &WinUiTheme,
        pill_id: Option<&str>,
        on_select: &Option<IdCallback<S>>,
        on_toggle_expand: &Option<IdCallback<S>>,
        nav_items: &Rc<Vec<(String, bool)>>,
    ) -> El {
        let radii = WinUiRadii::default();
        let has_children = node.has_children();
        let row_key = node_key(control_key, &node.id);
        let enabled = node.enabled;
        let selected = node.selected && selection_mode.allows_selection();
        let text_color = if enabled {
            theme.colors.text_primary
        } else {
            theme.colors.text_disabled
        };

        let leading = if has_children {
            disclosure_button(
                key_suffix(&row_key, "disclosure"),
                &node.id,
                &node.label,
                node.expanded,
                enabled,
                theme,
                on_toggle_expand,
            )
        } else {
            el().key(key_suffix(&row_key, "leaf-spacer"))
                .size(40.0, 20.0)
                .a11y_hidden()
        };

        let mut content = row()
            .key(key_suffix(&row_key, "content"))
            .w_full()
            .center_y()
            .child(leading);
        if let Some(icon) = node.icon {
            content = content.child(
                icon.el(16.0, text_color)
                    .key(key_suffix(&row_key, "icon"))
                    .a11y_hidden(),
            );
        }
        content = content.child(body_text(node.label.clone(), text_color, theme).a11y_hidden());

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
            .pin(Some(4.0), Some(2.0), Some(4.0), Some(2.0))
            .radius(radii.control)
            .clip_rounded(radii.control)
            .fill(rest_fill)
            .hover_fill(hover_fill)
            .press_fill(theme.colors.subtle_fill_tertiary)
            .a11y_hidden();

        let mut item = el()
            .key(row_key.clone())
            .role("treeitem")
            .label(node.label.clone())
            .level(depth as u32 + 1)
            .position_in_set(position, sibling_count)
            .focus_selected(selected)
            .w_full()
            .min_h(32.0)
            .pl(4.0 + indentation * depth as f32)
            .pr(4.0)
            .pt(5.0)
            .pb(7.0)
            .center_y()
            .radius(radii.control)
            .clip_rounded(radii.control)
            .hit()
            .focusable(enabled && selection_mode.allows_selection())
            .press_on_return()
            .cursor(Cursor::Pointer)
            .child(visual)
            .child(content);
        if has_children {
            item = item.expanded(node.expanded);
        }
        if selected {
            item = item.child(pill_overlay(
                theme,
                key_suffix(&row_key, "pill-host"),
                pill_id,
            ));
        }
        item = control_micro_motion(item);
        item = apply_focus_visual(item, theme, radii.control);
        if !enabled {
            item = item.disabled(true).focusable(false);
        } else if selection_mode.allows_selection() {
            if let Some(callback) = on_select.clone() {
                let id_value = node.id.clone();
                item = item.on_press(move |s: &mut S| callback(s, id_value.clone()));
            }
            let select_callback = on_select.clone();
            let toggle_callback = on_toggle_expand.clone();
            if select_callback.is_some() || toggle_callback.is_some() {
                let control_key = control_key.to_string();
                let current_id = node.id.clone();
                let expanded = node.expanded;
                let nav_items = nav_items.clone();
                item = item.on_key(move |s: &mut S, ev: &KeyEvent, tx: &mut Tx| {
                    if ev.mods != Mods::default() {
                        return false;
                    }
                    match &ev.key {
                        Key::Right if has_children && !expanded => {
                            let Some(toggle) = toggle_callback.as_ref() else {
                                return false;
                            };
                            toggle(s, current_id.clone());
                            true
                        }
                        Key::Left if has_children && expanded => {
                            let Some(toggle) = toggle_callback.as_ref() else {
                                return false;
                            };
                            toggle(s, current_id.clone());
                            true
                        }
                        Key::Down | Key::Up => {
                            let Some(select) = select_callback.as_ref() else {
                                return false;
                            };
                            let offset = if matches!(&ev.key, Key::Down) { 1 } else { -1 };
                            if let Some(target_index) =
                                enabled_nav_index(nav_items.as_slice(), &current_id, offset)
                            {
                                let target_id = nav_items[target_index].0.clone();
                                if target_id != current_id {
                                    focus_reveal_and_select(
                                        s,
                                        tx,
                                        select,
                                        node_key(&control_key, &target_id),
                                        target_id,
                                    );
                                }
                            }
                            true
                        }
                        _ => false,
                    }
                });
            }
        }
        list = list.child(item);

        if node.expanded {
            let child_count = node.children.len();
            for (index, child) in node.children.iter().enumerate() {
                list = Self::push_node(
                    list,
                    control_key,
                    child,
                    depth + 1,
                    index + 1,
                    child_count,
                    indentation,
                    selection_mode,
                    theme,
                    pill_id,
                    on_select,
                    on_toggle_expand,
                    nav_items,
                );
            }
        }
        list
    }

    pub fn build(self, theme: &WinUiTheme) -> El {
        let Self {
            key,
            nodes,
            selection_mode,
            indentation,
            scrollable,
            width,
            height,
            matched_pill,
            on_select,
            on_toggle_expand,
        } = self;
        let count = nodes.len();
        let mut flat_nav_items = Vec::new();
        collect_visible_nav_items(&nodes, &mut flat_nav_items);
        let nav_items = Rc::new(flat_nav_items);
        let mut items = col().key(key_suffix(&key, "items")).w_full();
        for (index, node) in nodes.iter().enumerate() {
            items = Self::push_node(
                items,
                &key,
                node,
                0,
                index + 1,
                count,
                indentation,
                selection_mode,
                theme,
                matched_pill.as_deref(),
                &on_select,
                &on_toggle_expand,
                &nav_items,
            );
        }

        let mut root = col()
            .key(key)
            .role("tree")
            .label("TreeView")
            .multiselectable(selection_mode.is_multi())
            .focus_group()
            .w_full()
            .min_h(0.0)
            .child(items);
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
