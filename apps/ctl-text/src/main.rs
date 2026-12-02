#![forbid(unsafe_code)]

use rune::{AppSpec, Cx, El, TextEdit, col, el, row, text};
use winui_controls_core::{OverlayLayer, winui_root};
use winui_controls_text::{
    AutoSuggestBox, NumberBox, NumberBoxState, PasswordBox, PasswordRevealMode, TextBox,
    blinking_caret,
};
use winui_tokens::{AccentPalette, FontPreference, ThemeMode, WinUiTheme, WinUiType};

mod fonts {
    pub const MEDEO_SANS: &[u8] = include_bytes!("../../../assets/fonts/MedeoSans[opsz,wght].ttf");
    pub const MEDEO_MONO: &[u8] = include_bytes!("../../../assets/fonts/MedeoMono[wght].ttf");
    pub const MEDEO_FONTS: &[&[u8]] = &[MEDEO_SANS, MEDEO_MONO];
    pub const MEDEO_SANS_FAMILY: &str = "Medeo Sans";
    pub const MEDEO_MONO_FAMILY: &str = "Medeo Mono";
}

const CONTROL_SUGGESTIONS: &[&str] = &[
    "Button",
    "BreadcrumbBar",
    "CalendarView",
    "ToggleButton",
    "TextBox",
];

fn control_suggestions(query: &str) -> Vec<&'static str> {
    let query = query.to_ascii_lowercase();
    CONTROL_SUGGESTIONS
        .iter()
        .copied()
        .filter(|item| item.to_ascii_lowercase().contains(&query))
        .collect()
}

struct State {
    dark: bool,
    placeholder: TextEdit,
    filled: TextEdit,
    multiline: TextEdit,
    password: TextEdit,
    number: NumberBoxState,
    suggest: TextEdit,
    suggest_open: bool,
    suggest_highlight: Option<usize>,
    focus_target: TextEdit,
    described: TextEdit,
}

fn initial_state() -> State {
    let args: Vec<String> = std::env::args().collect();
    let light = args
        .windows(2)
        .any(|pair| pair[0] == "--theme" && pair[1] == "light");
    State {
        dark: !light,
        placeholder: TextEdit::new(""),
        filled: TextEdit::new("WinUI 3 text input"),
        multiline: TextEdit::new("First line\nSecond line"),
        password: TextEdit::new("correct horse battery staple"),
        number: NumberBoxState::new(42.0),
        suggest: TextEdit::new("But"),
        suggest_open: false,
        suggest_highlight: None,
        focus_target: TextEdit::new(""),
        described: TextEdit::new(""),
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
        .h(height)
        .padding(16.0)
        .radius(8.0)
        .fill(theme.colors.card_bg_default)
        .border(1.0, theme.colors.card_stroke_default)
        .child(content.w_full().min_w(0.0))
}

fn view(state: &State, cx: &mut Cx<State>) -> El {
    let theme = theme(state);
    let typeface = theme.typeface();
    let font_preference = FontPreference::Medeo;
    let mut overlays = OverlayLayer::new();
    let disabled_text = TextEdit::new("Disabled text");

    let boxes = col()
        .grow(1.0)
        .shrink()
        .min_w(0.0)
        .gap(14.0)
        .items_start()
        .child(section_header(&theme, typeface, "TextBox").w_full())
        .child(
            TextBox::<State>::new("ns-tb-placeholder", &state.placeholder)
                .fonts(font_preference)
                .header("Placeholder")
                .placeholder("Enter text here")
                .width(330.0)
                .on_edit(|s: &mut State| &mut s.placeholder)
                .external_caret(true)
                .build(&theme),
        )
        .child(
            TextBox::<State>::new("ns-tb-filled", &state.filled)
                .fonts(font_preference)
                .header("Filled")
                .width(330.0)
                .on_edit(|s: &mut State| &mut s.filled)
                .external_caret(true)
                .build(&theme),
        )
        .child(
            TextBox::<State>::new("ns-tb-disabled", &disabled_text)
                .fonts(font_preference)
                .header("Disabled")
                .disabled(true)
                .width(330.0)
                .build(&theme),
        )
        .child(
            TextBox::<State>::new("ns-tb-multiline", &state.multiline)
                .fonts(font_preference)
                .header("Multiline")
                .multiline(true)
                .width(330.0)
                .min_height(78.0)
                .on_edit(|s: &mut State| &mut s.multiline)
                .external_caret(true)
                .build(&theme),
        );

    let suggestions = control_suggestions(&state.suggest.text);
    let specialized = col()
        .grow(1.0)
        .shrink()
        .min_w(0.0)
        .gap(14.0)
        .items_start()
        .ml(20.0)
        .child(section_header(&theme, typeface, "Specialized input").w_full())
        .child(
            PasswordBox::<State>::new("ns-password", &state.password)
                .fonts(font_preference)
                .header("PasswordBox")
                .reveal_mode(PasswordRevealMode::Hidden)
                .width(330.0)
                .on_edit(|s: &mut State| &mut s.password)
                .external_caret(true)
                .build(&theme),
        )
        .child(
            NumberBox::<State>::new("ns-number", &state.number)
                .fonts(font_preference)
                .header("NumberBox with inline spin buttons")
                .width(330.0)
                .state_access(|s: &mut State| &mut s.number)
                .external_caret(true)
                .build(&theme),
        )
        .child(
            AutoSuggestBox::<State>::new("ns-suggest", &state.suggest)
                .fonts(font_preference)
                .header("AutoSuggestBox")
                .placeholder("Search controls")
                .suggestions(suggestions)
                .open(state.suggest_open)
                .highlighted_index(state.suggest_highlight)
                .width(330.0)
                .on_edit(|s: &mut State| &mut s.suggest)
                .on_input_change(|s: &mut State, _| {
                    s.suggest_open = true;
                    s.suggest_highlight =
                        (!control_suggestions(&s.suggest.text).is_empty()).then_some(0);
                })
                .on_focus_within_change(|s: &mut State, within, _| {
                    if !within {
                        s.suggest_open = false;
                        s.suggest_highlight = None;
                    }
                })
                .on_suggestion_chosen(|s: &mut State, _, _| {
                    s.suggest_open = false;
                    s.suggest_highlight = None;
                })
                .on_highlight_change(|s: &mut State, index, _| {
                    s.suggest_highlight = index;
                })
                .on_popup_dismiss(|s: &mut State, _| {
                    s.suggest_open = false;
                    s.suggest_highlight = None;
                })
                .external_caret(true)
                .build_with_overlay(&theme, &mut overlays),
        );

    let inputs = row().w_full().children(vec![boxes, specialized]);
    let inputs_card = sheet_card(&theme, "ns-inputs-card", 760.0, 404.0, inputs);

    let anatomy_note = text("The input surfaces use the native control fill, stroke, elevation border, corner radius, caret, selection, placeholder, header, and disabled treatments supplied by WinUI.")
        .font(typeface.body)
        .color(theme.colors.text_secondary)
        .wrap()
        .w_full();
    let anatomy_left = col()
        .grow(1.0)
        .shrink()
        .min_w(0.0)
        .gap(10.0)
        .items_start()
        .child(section_header(&theme, typeface, "Input anatomy").w_full())
        .child(anatomy_note);
    let anatomy_right = col()
        .grow(1.0)
        .shrink()
        .min_w(0.0)
        .gap(10.0)
        .items_start()
        .ml(20.0)
        .child(
            TextBox::<State>::new("ns-tb-focus-target", &state.focus_target)
                .fonts(font_preference)
                .header("Focus visual target")
                .placeholder("Click or tab into this field")
                .width(330.0)
                .on_edit(|s: &mut State| &mut s.focus_target)
                .external_caret(true)
                .build(&theme),
        )
        .child(
            TextBox::<State>::new("ns-tb-described", &state.described)
                .fonts(font_preference)
                .header("With description")
                .placeholder("Additional input")
                .width(330.0)
                .on_edit(|s: &mut State| &mut s.described)
                .external_caret(true)
                .build(&theme),
        )
        .child(
            text("Placeholder, filled, disabled, and multiline states are all represented above.")
                .font(typeface.caption)
                .color(theme.colors.text_secondary),
        );
    let anatomy_inputs = row().w_full().children(vec![anatomy_left, anatomy_right]);
    let anatomy_card = sheet_card(&theme, "ns-anatomy-card", 760.0, 215.0, anatomy_inputs);

    let page = col()
        .w_full()
        .h_full()
        .gap(8.0)
        .child(inputs_card)
        .child(anatomy_card);
    // WinUI's caret blinks (~530 ms on, ~530 ms off); Rune's built-in caret is
    // steady, so each enabled input hides it (`.external_caret`) and this overlay
    // redraws it at `Cx::caret`'s position on a `Cycle` opacity loop. Only the
    // focused field returns a rect, and a non-empty selection suppresses it.
    for (key, edit) in [
        ("ns-tb-placeholder", &state.placeholder),
        ("ns-tb-filled", &state.filled),
        ("ns-tb-multiline", &state.multiline),
        ("ns-password", &state.password),
        ("ns-number", &state.number.edit),
        ("ns-suggest", &state.suggest),
        ("ns-tb-focus-target", &state.focus_target),
        ("ns-tb-described", &state.described),
    ] {
        if let Some(caret) = blinking_caret(cx, key, edit, &theme) {
            overlays.push(caret);
        }
    }
    winui_root(
        &theme,
        el().w_full().h_full().padding(20.0).child(page),
        overlays,
    )
}

fn main() {
    let spec = AppSpec::<State> {
        min_size: Some((800.0, 680.0)),
        fonts: fonts::MEDEO_FONTS,
        families: (fonts::MEDEO_SANS_FAMILY, fonts::MEDEO_MONO_FAMILY),
        ..AppSpec::new("ctl-text", (800.0, 680.0), initial_state, view)
    };
    rune::run(spec);
}
