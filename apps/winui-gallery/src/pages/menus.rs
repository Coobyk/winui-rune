use winui_rune::controls::menus as mn;
use winui_rune::prelude::*;
use winui_rune::rune::{Color, El, col};

use crate::state::{Page, State};

use super::{caption, section_card, wrap_row};

fn icon(i: FluentIcon) -> IconSource {
    IconSource::Fluent(i)
}
fn invoke(s: &mut State, action: &'static str) {
    s.menus.last_action = action.into();
}

pub fn page(state: &State, theme: &WinUiTheme, overlays: &mut OverlayLayer) -> El {
    let m = &state.menus;
    if m.command_flyout_open {
        mn::CommandBarFlyout::<State>::new(*theme)
            .key("menus-command-flyout")
            .primary_commands(command_items())
            .secondary_commands(secondary_items())
            .expanded(true)
            .light_dismiss(true)
            .on_dismiss(|s: &mut State| s.menus.command_flyout_open = false)
            .mount("menus-flyout-anchor", overlays);
    }

    let menu_bar = mn::MenuBar::<State>::new(*theme)
        .key("menus-menu-bar")
        .open_menu(m.menu_open)
        .item(
            mn::MenuBarItem::<State>::new("File")
                .entry(
                    mn::MenuBarEntry::item("new", "New", |s: &mut State| invoke(s, "File → New"))
                        .with_icon(icon(FluentIcon::Add))
                        .with_shortcut("Ctrl+N"),
                )
                .entry(
                    mn::MenuBarEntry::item("open", "Open", |s: &mut State| {
                        invoke(s, "File → Open")
                    })
                    .with_icon(icon(FluentIcon::OpenFile))
                    .with_shortcut("Ctrl+O"),
                )
                .entry(mn::MenuBarEntry::separator())
                .entry(mn::MenuBarEntry::item("exit", "Exit", |s: &mut State| {
                    invoke(s, "File → Exit")
                })),
        )
        .item(
            mn::MenuBarItem::<State>::new("Edit")
                .entry(
                    mn::MenuBarEntry::item("undo", "Undo", |s: &mut State| {
                        invoke(s, "Edit → Undo")
                    })
                    .with_icon(icon(FluentIcon::Undo))
                    .with_shortcut("Ctrl+Z"),
                )
                .entry(
                    mn::MenuBarEntry::toggle("select", "Select all", false, |s: &mut State, _| {
                        invoke(s, "Edit → Select all")
                    })
                    .with_shortcut("Ctrl+A"),
                ),
        )
        .item(
            mn::MenuBarItem::<State>::new("View")
                .entry(mn::MenuBarEntry::radio(
                    "compact",
                    "Compact",
                    false,
                    |s: &mut State| invoke(s, "View → Compact"),
                ))
                .entry(mn::MenuBarEntry::radio(
                    "comfortable",
                    "Comfortable",
                    true,
                    |s: &mut State| invoke(s, "View → Comfortable"),
                )),
        )
        .on_menu_toggle(|s: &mut State, index| s.menus.menu_open = Some(index))
        .on_dismiss(|s: &mut State| s.menus.menu_open = None)
        .build(overlays);

    let command_bar = mn::CommandBar::<State>::new(*theme)
        .key("menus-command-bar")
        .content(caption(theme, "CommandBar content"))
        .primary_commands(command_items())
        .secondary_commands(secondary_items())
        .default_label_position(mn::LabelPosition::Right)
        .overflow_open(m.command_overflow_open)
        .on_overflow_toggle(|s: &mut State| {
            s.menus.command_overflow_open = !s.menus.command_overflow_open
        })
        .on_overflow_dismiss(|s: &mut State| s.menus.command_overflow_open = false)
        .build(overlays);

    let inline_appbar = wrap_row(vec![
        mn::AppBarButton::<State>::new("appbar-save", icon(FluentIcon::Save), "Save")
            .on_press(|s: &mut State| invoke(s, "Save"))
            .build(theme),
        mn::AppBarToggleButton::<State>::new("appbar-pin", icon(FluentIcon::Pin), "Pin")
            .checked(m.appbar_checked)
            .on_toggle(|s: &mut State, checked| s.menus.appbar_checked = checked)
            .build(theme),
        mn::AppBarButton::<State>::new("appbar-disabled", icon(FluentIcon::Delete), "Delete")
            .disabled(true)
            .build(theme),
    ]);

    let swipe = mn::SwipeControl::<State>::new(*theme)
        .key("menus-swipe")
        .content(
            col()
                .key("swipe-content")
                .padding(12.0)
                .fill(theme.colors.card_bg_secondary)
                .child(caption(theme, "Swipe horizontally to reveal actions")),
        )
        .left_item(
            mn::SwipeItem::<State>::new(
                "favorite",
                "Favorite",
                theme.colors.accent_fill_default,
                |s: &mut State| invoke(s, "Favorite"),
            )
            .icon(icon(FluentIcon::Favorite)),
        )
        .right_item(
            mn::SwipeItem::<State>::new(
                "delete",
                "Delete",
                theme.colors.system_critical,
                |s: &mut State| invoke(s, "Delete"),
            )
            .icon(icon(FluentIcon::Delete))
            .foreground(Color::WHITE),
        )
        .revealed_side(m.swipe_revealed)
        .width(430.0)
        .height(54.0)
        .on_reveal(|s: &mut State, side| s.menus.swipe_revealed = side)
        .build();

    super::page_shell(
        state,
        Page::Menus,
        vec![
            section_card(theme, "menus-bar-card", "MenuBar", menu_bar),
            section_card(
                theme,
                "menus-command-card",
                "CommandBar",
                col().gap(12.0).child(command_bar).child(inline_appbar),
            ),
            section_card(
                theme,
                "menus-flyout-card",
                "CommandBarFlyout and SwipeControl",
                col()
                    .gap(14.0)
                    .child(
                        mn::AppBarButton::<State>::new(
                            "menus-flyout-anchor",
                            icon(FluentIcon::More),
                            "Open flyout",
                        )
                        .on_press(|s: &mut State| s.menus.command_flyout_open = true)
                        .build(theme),
                    )
                    .child(swipe)
                    .child(caption(theme, format!("Last action: {}", m.last_action))),
            ),
        ],
    )
}

fn command_items() -> Vec<mn::CommandBarItem<State>> {
    vec![
        mn::CommandBarItem::button("cmd-add", icon(FluentIcon::Add), "Add", |s: &mut State| {
            invoke(s, "Add")
        })
        .with_shortcut("Ctrl+N"),
        mn::CommandBarItem::button(
            "cmd-share",
            icon(FluentIcon::Share),
            "Share",
            |s: &mut State| invoke(s, "Share"),
        ),
        mn::CommandBarItem::toggle(
            "cmd-pin",
            icon(FluentIcon::Pin),
            "Pin",
            false,
            |s: &mut State, _| invoke(s, "Pin"),
        ),
        mn::CommandBarItem::separator(),
        mn::CommandBarItem::button(
            "cmd-disabled",
            icon(FluentIcon::Delete),
            "Delete",
            |s: &mut State| invoke(s, "Delete"),
        )
        .disabled(true),
    ]
}

fn secondary_items() -> Vec<mn::CommandBarItem<State>> {
    vec![
        mn::CommandBarItem::text_button("cmd-settings", "Settings", |s: &mut State| {
            invoke(s, "Settings")
        }),
        mn::CommandBarItem::text_button("cmd-feedback", "Send feedback", |s: &mut State| {
            invoke(s, "Send feedback")
        }),
    ]
}
