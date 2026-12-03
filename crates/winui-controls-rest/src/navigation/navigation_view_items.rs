//! Left-pane item rows for WinUI 3 `NavigationView`.

use rune::{Color, Cursor, El, el, row};
use winui_icons::FluentIcon;
use winui_tokens::{WinUiMetrics, WinUiTheme};

use winui_controls_core::{IconSource, divider_h, selection_pill_vertical, winui_text};

use super::{IdCallback, NavItem, caption_strong, interactive_fill};

#[allow(clippy::too_many_arguments)]
pub(super) fn push_item_rows<S: 'static>(
    items: &[NavItem],
    depth: usize,
    compact: bool,
    selected_id: Option<&str>,
    control_key: &str,
    section: &str,
    pill_id: &str,
    theme: &WinUiTheme,
    on_select: &Option<IdCallback<S>>,
    on_toggle_group: &Option<IdCallback<S>>,
    output: &mut Vec<El>,
) {
    for (index, item) in items.iter().enumerate() {
        let path = format!("{section}-{depth}-{index}");
        match item {
            NavItem::Header(header) => {
                if !compact {
                    output.push(
                        el().key(format!("{control_key}-header-{path}"))
                            .w_full()
                            .px(16.0)
                            .pt(12.0)
                            .pb(4.0)
                            .child(winui_text(
                                header.to_uppercase(),
                                caption_strong(theme),
                                theme.colors.text_secondary,
                            )),
                    );
                }
            }
            NavItem::Separator => {
                // `NavigationViewItemSeparatorMargin`/`...CompactItemSeparatorMargin` are both
                // 0,3,0,4: 3 px above the line, 4 px below it.
                output.push(
                    el().key(format!("{control_key}-separator-{path}"))
                        .w_full()
                        .px(4.0)
                        .pt(3.0)
                        .pb(4.0)
                        .child(divider_h(theme)),
                );
            }
            NavItem::Item {
                id,
                label,
                icon,
                badge,
                children,
                expanded,
                enabled,
            } => {
                output.push(left_item_row::<S>(
                    id,
                    label,
                    *icon,
                    badge.as_deref(),
                    !children.is_empty(),
                    *expanded,
                    *enabled,
                    depth,
                    compact,
                    selected_id == Some(id.as_str()),
                    control_key,
                    &path,
                    pill_id,
                    theme,
                    on_select,
                    on_toggle_group,
                ));
                if *expanded && !compact && !children.is_empty() {
                    push_item_rows(
                        children,
                        depth + 1,
                        compact,
                        selected_id,
                        control_key,
                        &format!("{section}-{}", id),
                        pill_id,
                        theme,
                        on_select,
                        on_toggle_group,
                        output,
                    );
                }
            }
        }
    }
}

#[allow(clippy::too_many_arguments)]
fn left_item_row<S: 'static>(
    id: &str,
    label: &str,
    icon: Option<IconSource>,
    badge: Option<&str>,
    has_children: bool,
    expanded: bool,
    enabled: bool,
    depth: usize,
    compact: bool,
    selected: bool,
    control_key: &str,
    path: &str,
    pill_id: &str,
    theme: &WinUiTheme,
    on_select: &Option<IdCallback<S>>,
    on_toggle_group: &Option<IdCallback<S>>,
) -> El {
    let metrics = WinUiMetrics::default();
    let typography = theme.typeface();
    let ink = if enabled {
        theme.colors.text_primary
    } else {
        theme.colors.text_disabled
    };
    let indent = if compact { 0.0 } else { depth as f32 * 28.0 };

    // `NavigationViewItemContentPresenterMargin` is 4,-1,8,-1 in the expanded left pane and
    // `NavigationViewCompactItemContentPresenterMargin` is 0,0,0,0 in the compact rail. Rune
    // margins cannot be negative, so the -1 px vertical outset is not modeled; the horizontal
    // insets are exact.
    let (content_ml, content_mr) = if compact { (0.0, 0.0) } else { (4.0, 8.0) };
    let mut content = row()
        .w_full()
        .h(metrics.nav_item_min_height)
        .center_y()
        .ml(content_ml)
        .mr(content_mr);
    content.push_child(
        el().size(metrics.nav_icon_box_width, metrics.nav_item_min_height)
            .center()
            .child(
                icon.map(|icon| icon.el(16.0, ink))
                    .unwrap_or_else(|| el().size(16.0, 16.0).a11y_hidden()),
            ),
    );

    if !compact {
        content.push_child(
            winui_text(label, typography.body, ink)
                .truncate()
                .grow(1.0)
                .shrink(),
        );
        if let Some(badge) = badge {
            content.push_child(el().px(6.0).center_y().child(winui_text(
                badge,
                typography.caption,
                theme.colors.text_secondary,
            )));
        }
        if has_children {
            content.push_child(
                el().size(28.0, metrics.nav_item_min_height).center().child(
                    (if expanded {
                        FluentIcon::ChevronUp
                    } else {
                        FluentIcon::ChevronDown
                    })
                    .el(12.0, theme.colors.text_secondary),
                ),
            );
        } else {
            content.push_child(el().w(8.0).h_full().a11y_hidden());
        }
    }

    let mut button = row()
        .key(format!("{control_key}-item-{id}"))
        .role("button")
        .label(label)
        .checked(selected)
        .expanded(if has_children { expanded } else { false })
        .focusable(enabled)
        .press_on_return()
        .hit()
        .cursor(Cursor::Pointer)
        .w_full()
        .min_h(metrics.nav_item_min_height)
        .radius(4.0)
        .pl(indent)
        .hover_group()
        .press_color(theme.colors.text_secondary)
        .child(content);

    if selected {
        button.push_child(
            selection_pill_vertical(theme, Some(pill_id))
                .key(format!("{control_key}-selection-pill"))
                .absolute(0.0, 10.0),
        );
    }

    let rest = if selected {
        theme.colors.subtle_fill_secondary
    } else {
        Color::TRANSPARENT
    };
    let button = interactive_fill(button, theme, enabled, rest);
    let button = winui_controls_core::apply_focus_visual(button, theme, 4.0);
    let button = if enabled {
        button
    } else {
        button.disabled(true)
    };

    let id_value = id.to_string();
    let callback = if has_children {
        on_toggle_group.clone()
    } else {
        on_select.clone()
    };
    let button = if enabled {
        if let Some(callback) = callback {
            button.on_press(move |s: &mut S| callback(s, id_value.clone()))
        } else {
            button
        }
    } else {
        button
    };

    // `NavigationViewItemButtonMargin` is the symmetric 4,2 around every item button; the
    // expanded/compact asymmetry native shows comes from the content-presenter margins
    // inside the button, not from any extra left shift on the button itself.
    el().key(format!("{control_key}-item-slot-{path}-{id}"))
        .w_full()
        .pl(metrics.nav_item_button_margin_horizontal)
        .pr(metrics.nav_item_button_margin_horizontal)
        .py(metrics.nav_item_button_margin_vertical)
        .child(button)
}
