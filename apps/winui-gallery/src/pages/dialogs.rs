use winui_rune::controls::{basic_input, dialogs as dg};
use winui_rune::prelude::*;
use winui_rune::rune::{Align, El, Side, col, el, row};

use crate::state::{DialogSurface, Page, State};

use super::{caption, section_card, wrap_row};

fn icon(icon: FluentIcon) -> IconSource {
    IconSource::Fluent(icon)
}

pub fn page(state: &State, theme: &WinUiTheme, overlays: &mut OverlayLayer) -> El {
    let d = &state.dialogs;
    if d.dialog_open {
        dg::ContentDialog::<State>::new(*theme)
            .key("gallery-live-dialog")
            .title("Save your work?")
            .body("This modal ContentDialog is mounted into OverlayLayer with smoke, focus containment, and equal-width commands.")
            .primary_button("Save", |s: &mut State| {
                s.dialogs.last_action = "Saved".into();
                s.dialogs.dialog_open = false;
            })
            .close_button("Cancel", |s: &mut State| s.dialogs.dialog_open = false)
            .default_button(dg::DefaultButton::Primary)
            .light_dismiss(true)
            .on_dismiss(|s: &mut State| s.dialogs.dialog_open = false)
            .mount(overlays);
    }
    if d.flyout_open {
        dg::Flyout::<State>::new(*theme)
            .key("gallery-live-flyout")
            .content(
                col()
                    .key("gallery-flyout-content")
                    .gap(6.0)
                    .child(caption(theme, "A live anchored flyout.")),
            )
            .light_dismiss(true)
            .on_dismiss(|s: &mut State| s.dialogs.flyout_open = false)
            .mount("dialog-flyout-anchor", overlays);
    }
    if d.menu_open {
        dg::MenuFlyout::<State>::new(*theme)
            .key("gallery-live-menu")
            .entry(
                dg::MenuFlyoutEntry::<State>::item("open", "Open", |s: &mut State| {
                    s.dialogs.last_action = "Open invoked".into();
                    s.dialogs.menu_open = false;
                })
                .with_icon(icon(FluentIcon::OpenFile))
                .with_shortcut("Ctrl+O"),
            )
            .entry(dg::MenuFlyoutEntry::<State>::toggle(
                "pin",
                "Pin",
                true,
                |s: &mut State| {
                    s.dialogs.last_action = "Pin toggled".into();
                    s.dialogs.menu_open = false;
                },
            ))
            .entry(dg::MenuFlyoutEntry::separator())
            .entry(
                dg::MenuFlyoutEntry::<State>::item("delete", "Delete", |s: &mut State| {
                    s.dialogs.last_action = "Delete invoked".into();
                    s.dialogs.menu_open = false;
                })
                .with_icon(icon(FluentIcon::Delete)),
            )
            .light_dismiss(true)
            .on_dismiss(|s: &mut State| s.dialogs.menu_open = false)
            .mount("dialog-menu-anchor", overlays);
    }
    if d.tip_open {
        dg::TeachingTip::<State>::new(*theme)
            .key("gallery-live-tip")
            .icon(icon(FluentIcon::Info))
            .title("Try TeachingTip")
            .subtitle(
                "Hero content, action commands, tail geometry, and light-dismiss are all live.",
            )
            .action_button("Got it", |s: &mut State| s.dialogs.tip_open = false)
            .close_button("Dismiss", |s: &mut State| s.dialogs.tip_open = false)
            .light_dismiss(true)
            .on_close(|s: &mut State| s.dialogs.tip_open = false)
            .mount("dialog-tip-anchor", overlays);
    }
    if d.tooltip_open {
        dg::Tooltip::new(*theme)
            .key("gallery-live-tooltip")
            .text("A real anchored Tooltip")
            .mount("dialog-tooltip-anchor", Side::Top, overlays);
    }
    if d.popup_open {
        dg::Popup::<State>::anchored(
            el().key("gallery-popup-content")
                .padding(12.0)
                .fill(theme.colors.card_bg_default)
                .border(1.0, theme.colors.card_stroke_default)
                .radius(6.0)
                .child(caption(theme, "Anchored Popup")),
            "dialog-popup-anchor",
            Side::Right,
            Align::Center,
            8.0,
        )
        .key("gallery-live-popup")
        .light_dismiss(true)
        .on_dismiss(|s: &mut State| s.dialogs.popup_open = false)
        .mount(overlays);
    }

    let buttons = col()
        .gap(14.0)
        .child(wrap_row(vec![
            basic_input::Button::<State>::new("dialog-open-content", "Open ContentDialog")
                .variant(basic_input::ButtonVariant::Accent)
                .on_press(|s: &mut State| s.dialogs.open_only(DialogSurface::ContentDialog))
                .build(theme),
            basic_input::Button::<State>::new("dialog-flyout-anchor", "Open Flyout")
                .on_press(|s: &mut State| s.dialogs.open_only(DialogSurface::Flyout))
                .build(theme),
            basic_input::Button::<State>::new("dialog-menu-anchor", "Open MenuFlyout")
                .on_press(|s: &mut State| s.dialogs.open_only(DialogSurface::MenuFlyout))
                .build(theme),
        ]))
        .child(wrap_row(vec![
            basic_input::Button::<State>::new("dialog-tip-anchor", "Open TeachingTip")
                .on_press(|s: &mut State| s.dialogs.open_only(DialogSurface::TeachingTip))
                .build(theme),
            basic_input::Button::<State>::new(
                "dialog-tooltip-anchor",
                if d.tooltip_open {
                    "Hide Tooltip"
                } else {
                    "Show Tooltip"
                },
            )
            .on_press(|s: &mut State| {
                if s.dialogs.tooltip_open {
                    s.dialogs.tooltip_open = false;
                } else {
                    s.dialogs.open_only(DialogSurface::Tooltip);
                }
            })
            .build(theme),
            basic_input::Button::<State>::new("dialog-popup-anchor", "Open Popup")
                .on_press(|s: &mut State| s.dialogs.open_only(DialogSurface::Popup))
                .build(theme),
        ]))
        .child(caption(theme, format!("Last action: {}", d.last_action)));

    let previews = col()
        .gap(18.0)
        .child(
            dg::ContentDialog::<State>::new(*theme)
                .key("dialog-preview")
                .title("Inline ContentDialog preview")
                .body("Exact shell zones, divider, elevation, and command metrics.")
                .primary_button("Primary", |_| {})
                .close_button("Close", |_| {})
                .build_card(),
        )
        .child(row().gap(18.0).children(vec![
                dg::Flyout::<State>::new(*theme)
                    .key("flyout-preview")
                    .content(caption(theme, "Inline Flyout surface"))
                    .build_surface(),
                dg::MenuFlyout::<State>::new(*theme)
                    .key("menu-preview")
                    .entry(
                        dg::MenuFlyoutEntry::<State>::item("preview-open", "Open", |_| {})
                            .with_icon(icon(FluentIcon::OpenFile))
                            .with_shortcut("Ctrl+O"),
                    )
                    .entry(
                        dg::MenuFlyoutEntry::<State>::toggle(
                            "preview-toggle",
                            "Toggle",
                            true,
                            |_| {},
                        )
                        .with_shortcut("Ctrl+T"),
                    )
                    .entry(dg::MenuFlyoutEntry::separator())
                    .entry(
                        dg::MenuFlyoutEntry::<State>::item("preview-disabled", "Disabled", |_| {})
                            .disabled(true),
                    )
                    .build_surface(),
            ]))
        .child(
            dg::TeachingTip::<State>::new(*theme)
                .key("tip-preview")
                .hero_content(
                    el().key("tip-hero-fill")
                        .w_full()
                        .h(72.0)
                        .fill(theme.colors.accent_fill_default.alpha(0.24)),
                )
                .icon(icon(FluentIcon::Info))
                .title("Inline TeachingTip")
                .subtitle("Hero, icon, title, commands, and tail.")
                .action_button("Action", |_| {})
                .close_button("Close", |_| {})
                .tail(Side::Bottom)
                .build_card(),
        );

    super::page_shell(
        state,
        Page::Dialogs,
        vec![
            section_card(
                theme,
                "dialogs-live-card",
                "Live OverlayLayer triggers",
                buttons,
            ),
            section_card(theme, "dialogs-preview-card", "Inline surfaces", previews),
        ],
    )
}
