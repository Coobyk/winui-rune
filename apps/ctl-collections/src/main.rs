#![forbid(unsafe_code)]

use rune::{AppSpec, Cx, El, col, el, row, text};
use winui_controls_core::{IconSource, OverlayLayer, winui_root};
use winui_controls_rest::collections::{ListView, ListViewItem, SelectionMode, TreeNode, TreeView};
use winui_controls_rest::layout::Expander;
use winui_controls_rest::menus::{CommandBar, CommandBarItem};
use winui_icons::FluentIcon;
use winui_tokens::{AccentPalette, FontPreference, ThemeMode, WinUiTheme};

mod fonts {
    pub const MEDEO_SANS: &[u8] = include_bytes!("../../../assets/fonts/MedeoSans[opsz,wght].ttf");
    pub const MEDEO_MONO: &[u8] = include_bytes!("../../../assets/fonts/MedeoMono[wght].ttf");
    pub const MEDEO_FONTS: &[&[u8]] = &[MEDEO_SANS, MEDEO_MONO];
    pub const MEDEO_SANS_FAMILY: &str = "Medeo Sans";
    pub const MEDEO_MONO_FAMILY: &str = "Medeo Mono";
}

struct State {
    dark: bool,
    list_selected: String,
    tree_nodes: Vec<TreeNode>,
    command_overflow_open: bool,
    collapsed_expander_open: bool,
    expanded_expander_open: bool,
}

fn initial_state() -> State {
    let args: Vec<String> = std::env::args().collect();
    let light = args
        .windows(2)
        .any(|pair| pair[0] == "--theme" && pair[1] == "light");
    State {
        dark: !light,
        list_selected: "selected".into(),
        tree_nodes: vec![
            TreeNode::branch(
                "work",
                "Work Documents",
                vec![
                    TreeNode::new("spec", "XYZ Functional Spec"),
                    TreeNode::new("schedule", "Feature Schedule"),
                ],
            )
            .expanded(true),
            TreeNode::branch(
                "personal",
                "Personal Documents",
                vec![
                    TreeNode::branch(
                        "home",
                        "Home Remodel",
                        vec![
                            TreeNode::new("contractor", "Contractor Contact Info"),
                            TreeNode::new("paint", "Paint Color Scheme"),
                        ],
                    )
                    .expanded(true),
                ],
            )
            .expanded(true),
        ],
        command_overflow_open: false,
        collapsed_expander_open: false,
        expanded_expander_open: true,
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
    .with_fonts(FontPreference::SegoeUi)
}

fn select_tree_node(nodes: &mut [TreeNode], id: &str) {
    for node in nodes {
        node.selected = node.id == id;
        select_tree_node(&mut node.children, id);
    }
}

fn toggle_tree_node(nodes: &mut [TreeNode], id: &str) -> bool {
    for node in nodes {
        if node.id == id {
            node.expanded = !node.expanded;
            return true;
        }
        if toggle_tree_node(&mut node.children, id) {
            return true;
        }
    }
    false
}

fn flex(element: El, weight: f32) -> El {
    element.grow(weight).shrink().min_w(0.0)
}

fn sheet_card(theme: &WinUiTheme, key: &'static str, height: f32, padding: f32, content: El) -> El {
    col()
        .key(key)
        .w_full()
        .h(height)
        .padding(padding)
        .radius(8.0)
        .fill(theme.colors.card_bg_default)
        .border(1.0, theme.colors.card_stroke_default)
        .border_layout()
        .child(content.w_full().min_w(0.0))
}

fn view(state: &State, _: &mut Cx<State>) -> El {
    let theme = theme(state);
    let typeface = theme.typeface();
    let mut overlays = OverlayLayer::new();

    let title = text("Collections, layout, pickers, and dialogs")
        .font(typeface.title_large)
        .color(theme.colors.text_primary);
    let subtitle = text("Native collection controls, calendar and color surfaces, command layout, and popup anatomy")
        .font(typeface.body)
        .color(theme.colors.text_secondary);

    let command_strip = CommandBar::<State>::new(theme)
        .key("ns-command-bar")
        .primary_commands(vec![
            CommandBarItem::button(
                "ns-command-add",
                IconSource::Fluent(FluentIcon::Add),
                "Add",
                |_: &mut State| {},
            ),
            CommandBarItem::button(
                "ns-command-edit",
                IconSource::Fluent(FluentIcon::Edit),
                "Edit",
                |_: &mut State| {},
            ),
            CommandBarItem::button(
                "ns-command-share",
                IconSource::Fluent(FluentIcon::Share),
                "Share",
                |_: &mut State| {},
            ),
        ])
        .secondary_commands(vec![CommandBarItem::button(
            "ns-command-settings",
            IconSource::Fluent(FluentIcon::Settings),
            "Settings",
            |s: &mut State| {
                s.command_overflow_open = false;
            },
        )])
        .overflow_open(state.command_overflow_open)
        .on_overflow_toggle(|s: &mut State| {
            s.command_overflow_open = !s.command_overflow_open;
        })
        .on_overflow_dismiss(|s: &mut State| {
            s.command_overflow_open = false;
        })
        .build(&mut overlays);

    let mut list = ListView::<State>::new("ns-list")
        .selection_mode(SelectionMode::Single)
        .selected(state.list_selected.clone())
        .on_select(|s: &mut State, id| {
            s.list_selected = id;
        });
    for (id, label) in [
        ("inbox", "Inbox"),
        ("selected", "Selected item"),
        ("archive", "Archive"),
        ("sent", "Sent items"),
        ("deleted", "Deleted items"),
    ] {
        list = list.item(ListViewItem::new(id, label));
    }
    let tree = TreeView::<State>::new("ns-tree")
        .nodes(state.tree_nodes.clone())
        .on_select(|s: &mut State, id| {
            select_tree_node(&mut s.tree_nodes, &id);
        })
        .on_toggle_expand(|s: &mut State, id| {
            toggle_tree_node(&mut s.tree_nodes, &id);
        })
        .build(&theme);

    let collections_card = sheet_card(
        &theme,
        "ns-collections-card",
        450.0,
        12.0,
        col()
            .w_full()
            .h_full()
            .child(command_strip)
            .child(el().h(8.0))
            .child(row().w_full().gap(24.0).children(vec![
                    col()
                        .w(258.0)
                        .gap(8.0)
                        .child(
                            text("ListView")
                                .font(typeface.body_strong)
                                .color(theme.colors.text_primary),
                        )
                        .child(list.build(&theme)),
                    flex(
                        col()
                            .gap(8.0)
                            .child(
                                text("TreeView")
                                    .font(typeface.body_strong)
                                    .color(theme.colors.text_primary),
                            )
                            .child(tree),
                        1.0,
                    ),
                ])),
    );

    let expander_card = sheet_card(
        &theme,
        "ns-expander-card",
        266.0,
        16.0,
        col()
            .w_full()
            .h_full()
            .gap(12.0)
            .child(
                text("Expander")
                    .font(typeface.body_strong)
                    .color(theme.colors.text_primary)
                    .mb(10.0),
            )
            .child(
                row().w_full().gap(16.0).items_start().children(vec![
                    flex(
                        Expander::<State>::new("ns-exp-collapsed", "Collapsed expander")
                            .expanded(state.collapsed_expander_open)
                            .content(
                                text("Hidden content")
                                    .font(typeface.body)
                                    .color(theme.colors.text_secondary),
                            )
                            .on_toggle(|s: &mut State, expanded| {
                                s.collapsed_expander_open = expanded;
                            })
                            .build(&theme),
                        1.0,
                    ),
                    flex(
                        Expander::<State>::new("ns-exp-expanded", "Expanded expander")
                            .expanded(state.expanded_expander_open)
                            .content(
                                text("Expanded content uses the native header chevron, spacing, card fill, and disclosure motion.")
                                    .font(typeface.body)
                                    .color(theme.colors.text_secondary)
                                    .wrap(),
                            )
                            .on_toggle(|s: &mut State, expanded| {
                                s.expanded_expander_open = expanded;
                            })
                            .build(&theme),
                        1.0,
                    ),
                ]),
            )
            .child(
                text("Collapsed and expanded states are represented side by side.")
                    .font(typeface.caption)
                    .color(theme.colors.text_secondary),
            ),
    );

    let sheet = col()
        .key("northstar-sheet")
        .w_full()
        .h_full()
        .padding(20.0)
        .child(title)
        .child(el().h(2.0))
        .child(subtitle)
        .child(el().h(14.0))
        .child(collections_card)
        .child(el().h(16.0))
        .child(expander_card);

    winui_root(&theme, sheet, overlays)
}

fn main() {
    let spec = AppSpec::<State> {
        min_size: Some((772.0, 860.0)),
        fonts: fonts::MEDEO_FONTS,
        families: (fonts::MEDEO_SANS_FAMILY, fonts::MEDEO_MONO_FAMILY),
        ..AppSpec::new("ctl-collections", (772.0, 860.0), initial_state, view)
    };
    rune::run(spec);
}
