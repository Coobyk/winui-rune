#![forbid(unsafe_code)]

use rune::{AppSpec, Cx, El, col, el, row, text};
use winui_controls_buttons::{
    Button, ButtonVariant, DropDownButton, HyperlinkButton, SplitButton, ToggleButton,
};
use winui_controls_core::{OverlayLayer, primitives::surface_flyout, winui_root};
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
    toggle_checked: bool,
    dropdown_open: bool,
    split_dropdown_open: bool,
}

fn initial_state() -> State {
    let args: Vec<String> = std::env::args().collect();
    let light = args
        .windows(2)
        .any(|pair| pair[0] == "--theme" && pair[1] == "light");
    State {
        dark: !light,
        toggle_checked: true,
        dropdown_open: false,
        split_dropdown_open: false,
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

fn sheet_card(theme: &WinUiTheme, key: &'static str, width: f32, height: f32, content: El) -> El {
    col()
        .key(key)
        .w(width)
        .min_h(height)
        .grow(1.0)
        .padding(16.0)
        .radius(8.0)
        .fill(theme.colors.card_bg_default)
        .border(1.0, theme.colors.card_stroke_default)
        .child(content.w_full().min_w(0.0))
}

/// WinUI `MenuFlyoutItem`: 11,9,11,10 padding, subtle hover/press fills, 32 px min height.
fn menu_item(theme: &WinUiTheme, typeface: WinUiType, label: &str, enabled: bool) -> El {
    let mut item = el()
        .role("menuitem")
        .label(label.to_string())
        .min_h(32.0)
        .w_full()
        .hit()
        .px(11.0)
        .pt(9.0)
        .pb(10.0)
        .center_y()
        .child(
            text(label)
                .font(typeface.body)
                .color(if enabled {
                    theme.colors.text_primary
                } else {
                    theme.colors.text_disabled
                })
                .a11y_hidden(),
        );
    if enabled {
        item = item
            .hover_fill(theme.colors.subtle_fill_secondary)
            .press_fill(theme.colors.subtle_fill_tertiary)
            .radius(4.0);
    } else {
        item = item.disabled(true);
    }
    item
}

/// WinUI `MenuFlyout` surface anchored below `anchor`, plus the light-dismiss scrim.
fn menu_flyout<S: 'static>(
    theme: &WinUiTheme,
    typeface: WinUiType,
    key: &str,
    anchor: &str,
    items: Vec<(&str, bool)>,
    side: rune::Side,
    align: rune::Align,
    on_pick: impl Fn(&mut S) + 'static,
    on_dismiss: impl Fn(&mut S) + 'static,
) -> Vec<El> {
    let pick = std::rc::Rc::new(on_pick);
    let mut list = col().w_fit().min_w(96.0);
    for (i, (label, enabled)) in items.iter().enumerate() {
        if i > 0 && *label == "-" {
            list = list.child(
                el().h(1.0)
                    .w_full()
                    .mx(12.0)
                    .my(4.0)
                    .fill(theme.colors.divider_stroke_default)
                    .a11y_hidden(),
            );
            continue;
        }
        let mut item = menu_item(theme, typeface, label, *enabled);
        if *enabled {
            let pick = pick.clone();
            item = item.on_press(move |s: &mut S| pick(s));
        }
        list = list.child(item);
    }
    let flyout = surface_flyout(theme)
        .key(format!("{key}-flyout"))
        .hit()
        .on_press(|_: &mut S| {})
        .padding(1.0)
        .anchored_fit(anchor, side, align, 4.0)
        .anchored_round()
        .child(list);
    // WinUI MenuFlyout light-dismiss does not dim the background; the layer only
    // catches clicks outside the flyout.
    let scrim = el()
        .key(format!("{key}-scrim"))
        .absolute(0.0, 0.0)
        .w_full()
        .h_full()
        .fill(rune::Color::TRANSPARENT)
        .hit()
        .a11y_hidden()
        .on_press(on_dismiss);
    vec![scrim, flyout]
}

fn view(state: &State, _: &mut Cx<State>) -> El {
    let theme = theme(state);
    let typeface = theme.typeface();
    let buttons = col()
        .gap(12.0)
        .child(section_header(&theme, typeface, "Buttons"))
        .child(row().gap(10.0).children(vec![
            Button::<State>::new("ns-standard", "Standard")
                .width(112.0)
                .build(&theme),
            Button::<State>::new("ns-accent", "Accent")
                .variant(ButtonVariant::Accent)
                .width(112.0)
                .build(&theme),
            Button::<State>::new("ns-disabled", "Disabled")
                .disabled(true)
                .width(112.0)
                .build(&theme),
        ]))
        .child(HyperlinkButton::<State>::new("ns-link", "HyperlinkButton").build(&theme))
        .child(
            ToggleButton::<State>::new("ns-toggle", "ToggleButton")
                .checked(state.toggle_checked)
                .width(170.0)
                .on_toggle(|s: &mut State, checked| {
                    s.toggle_checked = checked;
                })
                .build(&theme),
        )
        .child(
            DropDownButton::<State>::new("ns-drop", "DropDownButton")
                .width(190.0)
                .expanded(state.dropdown_open)
                .on_press(|s: &mut State| {
                    s.dropdown_open = !s.dropdown_open;
                    if s.dropdown_open {
                        s.split_dropdown_open = false;
                    }
                })
                .build(&theme),
        )
        .child(
            SplitButton::<State>::new("ns-split", "SplitButton")
                .width(190.0)
                .expanded(state.split_dropdown_open)
                .on_primary_press(|_: &mut State| {})
                .on_dropdown_press(|s: &mut State| {
                    s.split_dropdown_open = !s.split_dropdown_open;
                    if s.split_dropdown_open {
                        s.dropdown_open = false;
                    }
                })
                .build(&theme),
        )
        .child(
            caption(
                &theme,
                typeface,
                "Standard, accent, disabled, hyperlink, toggle, dropdown, and split variants.",
            )
            .wrap(),
        );

    let card = sheet_card(&theme, "ns-buttons-card", 560.0, 311.0, buttons);
    let mut overlays = OverlayLayer::new();
    if state.dropdown_open {
        for el in menu_flyout(
            &theme,
            typeface,
            "ns-drop",
            "ns-drop",
            vec![
                ("First action", true),
                ("Second action", true),
                ("-", true),
                ("Disabled action", false),
            ],
            // Native auto-placement opens this taller menu above the button, centered.
            rune::Side::Top,
            rune::Align::Center,
            |s: &mut State| s.dropdown_open = false,
            |s: &mut State| s.dropdown_open = false,
        ) {
            overlays.push(el);
        }
    }
    if state.split_dropdown_open {
        for el in menu_flyout(
            &theme,
            typeface,
            "ns-split",
            "ns-split",
            vec![("Save copy", true), ("Save as template", true)],
            rune::Side::Bottom,
            rune::Align::Start,
            |s: &mut State| s.split_dropdown_open = false,
            |s: &mut State| s.split_dropdown_open = false,
        ) {
            overlays.push(el);
        }
    }
    winui_root(
        &theme,
        col().w_full().h_full().padding(20.0).child(card),
        overlays,
    )
}

fn main() {
    let spec = AppSpec::<State> {
        // Taller than the card so DropDownButton/SplitButton flyouts stay inside the window.
        min_size: Some((600.0, 580.0)),
        fonts: fonts::MEDEO_FONTS,
        families: (fonts::MEDEO_SANS_FAMILY, fonts::MEDEO_MONO_FAMILY),
        ..AppSpec::new("ctl-buttons", (600.0, 580.0), initial_state, view)
    };
    rune::run(spec);
}
