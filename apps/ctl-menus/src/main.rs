#![forbid(unsafe_code)]

use rune::{Align, El, Side, Tx, col, row, text};
use winui_controls_buttons::Button;
use winui_controls_core::{IconSource, OverlayLayer, winui_root};
use winui_controls_rest::dialogs::{
    ContentDialog, DefaultButton, Flyout, MenuFlyout, MenuFlyoutEntry, TeachingTip,
};
use winui_controls_rest::menus::{
    CommandBar, CommandBarFlyout, CommandBarItem, MenuBar, MenuBarEntry, MenuBarItem,
};
use winui_icons::FluentIcon;
use winui_tokens::{AccentPalette, FontPreference, ThemeMode, WinUiTheme, WinUiType};

mod fonts {
    pub const MEDEO_SANS: &[u8] = include_bytes!("../../../assets/fonts/MedeoSans[opsz,wght].ttf");
    pub const MEDEO_MONO: &[u8] = include_bytes!("../../../assets/fonts/MedeoMono[wght].ttf");
    pub const MEDEO_FONTS: &[&[u8]] = &[MEDEO_SANS, MEDEO_MONO];
    pub const MEDEO_SANS_FAMILY: &str = "Medeo Sans";
    pub const MEDEO_MONO_FAMILY: &str = "Medeo Mono";
}

struct State {
    dark: bool,
    open_menu: Option<usize>,
    overflow_open: bool,
    dialog_open: bool,
    menu_flyout_open: bool,
    menu_flyout_sub_open: bool,
    tip_open: bool,
    flyout_open: bool,
    cbf_open: bool,
    cbf_expanded: bool,
    word_wrap: bool,
}

fn initial_state() -> State {
    let args: Vec<String> = std::env::args().collect();
    let light = args
        .windows(2)
        .any(|pair| pair[0] == "--theme" && pair[1] == "light");
    State {
        dark: !light,
        open_menu: None,
        overflow_open: false,
        dialog_open: false,
        menu_flyout_open: false,
        menu_flyout_sub_open: false,
        tip_open: false,
        flyout_open: false,
        cbf_open: false,
        cbf_expanded: false,
        word_wrap: true,
    }
}

fn theme(state: &State) -> WinUiTheme {
    WinUiTheme::new(
        if state.dark {
            ThemeMode::Dark
        } else {
            ThemeMode::Light
        },
        AccentPalette::WINDOWS_BLUE,
    )
    .with_fonts(FontPreference::Medeo)
}

fn caption(theme: &WinUiTheme, typeface: WinUiType, value: impl Into<String>) -> El {
    text(value)
        .font(typeface.caption)
        .color(theme.colors.text_secondary)
}

fn section_header(theme: &WinUiTheme, typeface: WinUiType, value: &'static str) -> El {
    text(value)
        .font(typeface.body_strong)
        .color(theme.colors.text_primary)
        .mb(10.0)
}

fn close_transients(s: &mut State) {
    s.open_menu = None;
    s.overflow_open = false;
    s.menu_flyout_open = false;
    s.menu_flyout_sub_open = false;
    s.tip_open = false;
    s.flyout_open = false;
    s.cbf_open = false;
}

fn menu_bar(state: &State, theme: &WinUiTheme) -> MenuBar<State> {
    let file = MenuBarItem::<State>::new("File")
        .key("menu-file")
        .entry(
            MenuBarEntry::item("file-new", "New", |s: &mut State| {
                s.open_menu = None;
            })
            .with_icon(IconSource::Fluent(FluentIcon::Add))
            .with_shortcut("Ctrl+N"),
        )
        .entry(
            MenuBarEntry::item("file-open", "Open...", |s: &mut State| {
                s.open_menu = None;
            })
            .with_icon(IconSource::Fluent(FluentIcon::FolderOpen)),
        )
        .entry(MenuBarEntry::separator())
        .entry(
            MenuBarEntry::item("file-save", "Save", |s: &mut State| {
                s.open_menu = None;
            })
            .with_icon(IconSource::Fluent(FluentIcon::Save))
            .with_shortcut("Ctrl+S"),
        )
        .entry(
            MenuBarEntry::item("file-save-as", "Save as...", |s: &mut State| {
                s.open_menu = None;
            })
            .with_shortcut("Ctrl+Shift+S"),
        );

    let edit = MenuBarItem::<State>::new("Edit")
        .key("menu-edit")
        .entry(
            MenuBarEntry::item("edit-undo", "Undo", |s: &mut State| {
                s.open_menu = None;
            })
            .with_icon(IconSource::Fluent(FluentIcon::Undo))
            .with_shortcut("Ctrl+Z"),
        )
        .entry(
            MenuBarEntry::item("edit-redo", "Redo", |s: &mut State| {
                s.open_menu = None;
            })
            .with_icon(IconSource::Fluent(FluentIcon::Redo))
            .with_shortcut("Ctrl+Y"),
        )
        .entry(MenuBarEntry::separator())
        .entry(
            MenuBarEntry::toggle(
                "edit-word-wrap",
                "Word wrap",
                state.word_wrap,
                |s: &mut State, checked| {
                    s.word_wrap = checked;
                },
            )
            .with_shortcut("Ctrl+Shift+W"),
        )
        .entry(MenuBarEntry::separator())
        .entry(
            MenuBarEntry::item("edit-find", "Find", |s: &mut State| {
                s.open_menu = None;
            })
            .with_icon(IconSource::Fluent(FluentIcon::Search)),
        );

    let view_menu = MenuBarItem::<State>::new("View")
        .key("menu-view")
        .entry(
            MenuBarEntry::item("view-zoom-in", "Zoom in", |s: &mut State| {
                s.open_menu = None;
            })
            .with_icon(IconSource::Fluent(FluentIcon::ZoomIn)),
        )
        .entry(
            MenuBarEntry::item("view-zoom-out", "Zoom out", |s: &mut State| {
                s.open_menu = None;
            })
            .with_icon(IconSource::Fluent(FluentIcon::ZoomOut)),
        )
        .entry(
            MenuBarEntry::item("view-refresh", "Refresh", |s: &mut State| {
                s.open_menu = None;
            })
            .with_icon(IconSource::Fluent(FluentIcon::Refresh)),
        );

    MenuBar::<State>::new(*theme)
        .key("top-menu-bar")
        .open_menu(state.open_menu)
        .on_menu_toggle(|s: &mut State, index| {
            s.open_menu = if s.open_menu == Some(index) {
                None
            } else {
                Some(index)
            };
            s.overflow_open = false;
            s.menu_flyout_open = false;
            s.tip_open = false;
            s.flyout_open = false;
            s.cbf_open = false;
        })
        .on_dismiss(|s: &mut State| {
            s.open_menu = None;
        })
        .item(file)
        .item(edit)
        .item(view_menu)
}

fn command_bar(state: &State, theme: &WinUiTheme) -> CommandBar<State> {
    CommandBar::<State>::new(*theme)
        .key("main-command-bar")
        .primary_command(CommandBarItem::button(
            "cmd-save",
            IconSource::Fluent(FluentIcon::Save),
            "Save",
            |s: &mut State| close_transients(s),
        ))
        .primary_command(CommandBarItem::button(
            "cmd-copy",
            IconSource::Fluent(FluentIcon::Copy),
            "Copy",
            |s: &mut State| close_transients(s),
        ))
        .primary_command(CommandBarItem::button(
            "cmd-cut",
            IconSource::Fluent(FluentIcon::Cut),
            "Cut",
            |s: &mut State| close_transients(s),
        ))
        .primary_command(CommandBarItem::toggle(
            "cmd-sync",
            IconSource::Fluent(FluentIcon::Refresh),
            "Auto-sync",
            state.word_wrap,
            |s: &mut State, checked| {
                s.word_wrap = checked;
            },
        ))
        .secondary_command(CommandBarItem::button(
            "cmd-share",
            IconSource::Fluent(FluentIcon::Share),
            "Share",
            |s: &mut State| {
                s.overflow_open = false;
            },
        ))
        .secondary_command(CommandBarItem::button(
            "cmd-print",
            IconSource::Fluent(FluentIcon::Print),
            "Print",
            |s: &mut State| {
                s.overflow_open = false;
            },
        ))
        .secondary_command(CommandBarItem::separator())
        .secondary_command(CommandBarItem::button(
            "cmd-download",
            IconSource::Fluent(FluentIcon::Download),
            "Download",
            |s: &mut State| {
                s.overflow_open = false;
            },
        ))
        .secondary_command(CommandBarItem::button(
            "cmd-upload",
            IconSource::Fluent(FluentIcon::Upload),
            "Upload",
            |s: &mut State| {
                s.overflow_open = false;
            },
        ))
        .overflow_open(state.overflow_open)
        .on_overflow_toggle(|s: &mut State| {
            s.overflow_open = !s.overflow_open;
            if s.overflow_open {
                close_transients_except_overflow(s);
            }
        })
        .on_overflow_dismiss(|s: &mut State| {
            s.overflow_open = false;
        })
}

fn close_transients_except_overflow(s: &mut State) {
    s.open_menu = None;
    s.menu_flyout_open = false;
    s.tip_open = false;
    s.flyout_open = false;
    s.cbf_open = false;
}

fn view(state: &State, _: &mut rune::Cx<State>) -> El {
    let theme = theme(state);
    let typeface = theme.typeface();
    let mut overlays = OverlayLayer::new();

    let command_bar_el = command_bar(state, &theme).build(&mut overlays);
    let menu_bar_el = menu_bar(state, &theme).build(&mut overlays);

    let launcher_a = row()
        .gap(10.0)
        .child(
            Button::<State>::new("trigger-menu-flyout", "MenuFlyout")
                .width(120.0)
                .on_press_tx(|s: &mut State, tx: &mut Tx| {
                    close_transients(s);
                    s.menu_flyout_open = true;
                    // Keyboard opens (Enter/Space) land focus on the first item, like
                    // WinUI; pointer opens leave focus on the trigger.
                    if tx.by_keys() {
                        tx.focus_when_shown("mf-copy", true);
                    }
                })
                .build(&theme),
        )
        .child(
            Button::<State>::new("trigger-dialog", "ContentDialog")
                .width(120.0)
                .on_press(|s: &mut State| {
                    close_transients(s);
                    s.dialog_open = !s.dialog_open;
                })
                .build(&theme),
        )
        .child(
            Button::<State>::new("trigger-tip", "TeachingTip")
                .width(120.0)
                .on_press(|s: &mut State| {
                    close_transients(s);
                    s.tip_open = !s.tip_open;
                })
                .build(&theme),
        );

    let launcher_b = row()
        .gap(10.0)
        .child(
            Button::<State>::new("trigger-flyout", "Flyout")
                .width(100.0)
                .on_press(|s: &mut State| {
                    close_transients(s);
                    s.flyout_open = !s.flyout_open;
                })
                .build(&theme),
        )
        .child(
            Button::<State>::new("trigger-cbf", "CmdBarFlyout")
                .width(130.0)
                .on_press(|s: &mut State| {
                    close_transients(s);
                    s.cbf_open = !s.cbf_open;
                })
                .build(&theme),
        );

    let content = col()
        .w_full()
        .h_full()
        .padding(20.0)
        .gap(18.0)
        .child(menu_bar_el)
        .child(command_bar_el)
        .child(section_header(&theme, typeface, "Dialogs and flyouts"))
        .child(launcher_a)
        .child(launcher_b)
        .child(
            caption(
                &theme,
                typeface,
                "MenuBar menus, CommandBar overflow, ContentDialog, MenuFlyout, TeachingTip, Flyout, and CommandBarFlyout.",
            )
            .wrap(),
        );

    if state.dialog_open {
        ContentDialog::<State>::new(theme)
            .key("app-content-dialog")
            .title("Save changes?")
            .body("Do you want to save the changes you made to 'notes.txt'?")
            .primary_button("Save", |s: &mut State| {
                s.dialog_open = false;
            })
            .secondary_button("Don't save", |s: &mut State| {
                s.dialog_open = false;
            })
            .close_button("Cancel", |s: &mut State| {
                s.dialog_open = false;
            })
            .default_button(DefaultButton::Primary)
            .on_dismiss(|s: &mut State| {
                s.dialog_open = false;
            })
            .mount(&mut overlays);
    }

    if state.menu_flyout_open {
        MenuFlyout::<State>::new(theme)
            .key("app-menu-flyout")
            .item("mf-copy", "Copy", |s: &mut State| {
                s.menu_flyout_open = false;
            })
            .item("mf-duplicate", "Duplicate", |s: &mut State| {
                s.menu_flyout_open = false;
            })
            .separator()
            .toggle(
                "mf-readonly",
                "Read-only",
                state.word_wrap,
                |s: &mut State| {
                    s.word_wrap = !s.word_wrap;
                    s.menu_flyout_open = false;
                },
            )
            .radio("mf-large", "Large icons", true, |s: &mut State| {
                s.menu_flyout_open = false;
            })
            .separator()
            .entry(
                MenuFlyoutEntry::sub_item("mf-more", "More actions", |s: &mut State| {
                    s.menu_flyout_sub_open = true;
                })
                .submenu_focus("mf-sub-rename"),
            )
            .entry(MenuFlyoutEntry::item("mf-disabled", "Disabled action", |_| {}).disabled(true))
            .on_dismiss(|s: &mut State| {
                s.menu_flyout_open = false;
                s.menu_flyout_sub_open = false;
            })
            .mount("trigger-menu-flyout", &mut overlays);

        if state.menu_flyout_sub_open {
            // Cascade submenu: Right (or Enter) on "More actions" opens this; Left or
            // Escape closes it and `focus_return` lands back on the "mf-more" row.
            MenuFlyout::<State>::new(theme)
                .key("app-menu-flyout-sub")
                .submenu(true)
                .item("mf-sub-rename", "Rename", |s: &mut State| {
                    s.menu_flyout_sub_open = false;
                    s.menu_flyout_open = false;
                })
                .item("mf-sub-delete", "Delete", |s: &mut State| {
                    s.menu_flyout_sub_open = false;
                    s.menu_flyout_open = false;
                })
                .on_dismiss(|s: &mut State| {
                    s.menu_flyout_sub_open = false;
                })
                .mount("mf-more", &mut overlays);
        }
    }

    if state.tip_open {
        TeachingTip::<State>::new(theme)
            .key("app-teaching-tip")
            .title("CommandBar overflow")
            .subtitle("Secondary commands live behind the ellipsis button.")
            .icon(IconSource::Fluent(FluentIcon::Info))
            .action_button("Got it", |s: &mut State| {
                s.tip_open = false;
            })
            .tail(Side::Top)
            .light_dismiss(true)
            .on_close(|s: &mut State| {
                s.tip_open = false;
            })
            .mount("trigger-tip", &mut overlays);
    }

    if state.flyout_open {
        Flyout::<State>::new(theme)
            .key("app-flyout")
            .label("Flyout")
            .content(
                col()
                    .gap(6.0)
                    .child(text("A plain anchored Flyout surface.").font(typeface.body))
                    .child(
                        caption(
                            &theme,
                            typeface,
                            "Acrylic fill, flyout stroke, elevation, and directional entrance.",
                        )
                        .wrap(),
                    ),
            )
            .on_dismiss(|s: &mut State| {
                s.flyout_open = false;
            })
            .mount("trigger-flyout", &mut overlays);
    }

    if state.cbf_open {
        CommandBarFlyout::<State>::new(theme)
            .key("app-command-bar-flyout")
            .primary_command(CommandBarItem::button(
                "cbf-cut",
                IconSource::Fluent(FluentIcon::Cut),
                "Cut",
                |s: &mut State| {
                    s.cbf_open = false;
                },
            ))
            .primary_command(CommandBarItem::button(
                "cbf-copy",
                IconSource::Fluent(FluentIcon::Copy),
                "Copy",
                |s: &mut State| {
                    s.cbf_open = false;
                },
            ))
            .primary_command(CommandBarItem::button(
                "cbf-paste",
                IconSource::Fluent(FluentIcon::Paste),
                "Paste",
                |s: &mut State| {
                    s.cbf_open = false;
                },
            ))
            .secondary_command(CommandBarItem::button(
                "cbf-delete",
                IconSource::Fluent(FluentIcon::Delete),
                "Delete",
                |s: &mut State| {
                    s.cbf_open = false;
                },
            ))
            .secondary_command(CommandBarItem::button(
                "cbf-share",
                IconSource::Fluent(FluentIcon::Share),
                "Share",
                |s: &mut State| {
                    s.cbf_open = false;
                },
            ))
            .secondary_command(CommandBarItem::button(
                "cbf-print",
                IconSource::Fluent(FluentIcon::Print),
                "Print",
                |s: &mut State| {
                    s.cbf_open = false;
                },
            ))
            .expanded(state.cbf_expanded)
            .placement(Side::Top, Align::Center)
            .on_expand_toggle(|s: &mut State| {
                s.cbf_expanded = !s.cbf_expanded;
            })
            .on_dismiss(|s: &mut State| {
                s.cbf_open = false;
                s.cbf_expanded = false;
            })
            .mount("trigger-cbf", &mut overlays);
    }

    winui_root(&theme, content, overlays)
}

fn main() {
    let spec = rune::AppSpec::<State> {
        min_size: Some((720.0, 480.0)),
        fonts: fonts::MEDEO_FONTS,
        families: (fonts::MEDEO_SANS_FAMILY, fonts::MEDEO_MONO_FAMILY),
        ..rune::AppSpec::new("ctl-menus", (880.0, 560.0), initial_state, view)
    };
    rune::run(spec);
}
