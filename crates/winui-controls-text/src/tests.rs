//! Tests for the WinUI 3 text control family.

use rune::{Cx, El, Env, Key, KeyEvent, Mods, Runtime, TextEdit, col};
use winui_tokens::{FontPreference, HighContrastScheme, WinUiTheme, WinUiType};

use super::*;
use winui_controls_core::{OverlayLayer, winui_root};

fn rect<S>(rt: &Runtime<S>, key: &str) -> [f32; 4] {
    rt.presented(key)
        .unwrap_or_else(|| panic!("missing {key}"))
        .0
}

fn opacity<S>(rt: &Runtime<S>, key: &str) -> f32 {
    rt.elements()
        .into_iter()
        .find(|element| element.key.as_deref() == Some(key))
        .unwrap_or_else(|| panic!("missing {key}"))
        .opacity
}

fn hover<S>(rt: &Runtime<S>, key: &str) -> f32 {
    rt.elements()
        .into_iter()
        .find(|element| element.key.as_deref() == Some(key))
        .unwrap_or_else(|| panic!("missing {key}"))
        .hover
}

fn click<S>(rt: &mut Runtime<S>, key: &str) {
    let r = rect(rt, key);
    let (x, y) = (r[0] + r[2] * 0.5, r[1] + r[3] * 0.5);
    rt.pointer_down(x, y);
    rt.pointer_up(x, y);
    rt.frame(1.0 / 60.0);
}

fn key_press<S>(rt: &mut Runtime<S>, key: Key) {
    rt.key(KeyEvent {
        key,
        mods: Mods::default(),
    });
    rt.frame(1.0 / 60.0);
}

/// Pumps enough frames for removed elements to finish their exit transition
/// (`presented` reports exiting elements until they unmount) and forces a
/// commit so direct `rt.state` mutations are reflected.
fn settle<S>(rt: &mut Runtime<S>) {
    for _ in 0..30 {
        rt.invalidate();
        rt.frame(1.0 / 60.0);
    }
}

fn pump<S>(rt: &mut Runtime<S>, frames: usize) {
    for _ in 0..frames {
        rt.frame(1.0 / 60.0);
    }
}

// ---------- TextBlock ----------

#[test]
fn textblock_covers_all_eleven_type_ramp_variants() {
    let variants = [
        TextStyleVariant::Caption,
        TextStyleVariant::Body,
        TextStyleVariant::BodyStrong,
        TextStyleVariant::BodyLarge,
        TextStyleVariant::BodyLargeStrong,
        TextStyleVariant::Subtitle,
        TextStyleVariant::Title,
        TextStyleVariant::TitleLarge,
        TextStyleVariant::Display,
        TextStyleVariant::Mono,
        TextStyleVariant::MonoCaption,
    ];
    assert_eq!(variants.len(), 11);
    for variant in variants {
        let style = variant.style(FontPreference::SegoeUi);
        assert!(style.size > 0.0, "{variant:?} needs a positive size");
        let theme = WinUiTheme::dark();
        let _ = TextBlock::new("Sample").variant(variant).build(&theme);
    }
    assert_eq!(TextStyleVariant::default(), TextStyleVariant::Body);
}

#[test]
fn text_family_defaults_to_theme_and_explicit_fonts_win() {
    let theme = WinUiTheme::dark().with_fonts(FontPreference::SegoeUi);
    assert_eq!(
        super::resolve_fonts(None, &theme),
        FontPreference::SegoeUi,
        "an unset font preference follows the theme"
    );
    assert_eq!(
        super::resolve_fonts(Some(FontPreference::Medeo), &theme),
        FontPreference::Medeo,
        "an explicit font preference still wins"
    );
    assert_eq!(
        super::resolve_typeface(None, &theme).body,
        WinUiType::new(FontPreference::SegoeUi).body
    );
}

#[test]
fn textblock_tones_resolve_theme_colors() {
    let theme = WinUiTheme::dark();
    assert_eq!(TextTone::Primary.color(&theme), theme.colors.text_primary);
    assert_eq!(
        TextTone::Secondary.color(&theme),
        theme.colors.text_secondary
    );
    assert_eq!(TextTone::Tertiary.color(&theme), theme.colors.text_tertiary);
    assert_eq!(TextTone::Disabled.color(&theme), theme.colors.text_disabled);
    assert_eq!(
        TextTone::Accent.color(&theme),
        theme.colors.accent_text_primary
    );
    assert_eq!(
        TextTone::OnAccent.color(&theme),
        theme.colors.text_on_accent_primary
    );
    let custom = rune::Color::WHITE;
    assert_eq!(TextTone::Custom(custom).color(&theme), custom);
}

#[test]
fn textblock_builds_in_light_dark_and_high_contrast() {
    fn view(_: &(), _: &mut Cx<()>) -> El {
        let theme = WinUiTheme::dark();
        col()
            .child(
                TextBlock::new("Wrapped body copy")
                    .key("tb-body")
                    .variant(TextStyleVariant::Body)
                    .wrap()
                    .max_lines(2)
                    .build(&theme),
            )
            .child(
                TextBlock::new("Truncated")
                    .key("tb-truncated")
                    .truncate()
                    .build(&theme),
            )
    }
    let mut rt = Runtime::new((), view, (300.0, 120.0), Env::new(true, 1.0));
    rt.frame(0.0);
    assert!(rt.presented("tb-body").is_some());
    assert!(rt.presented("tb-truncated").is_some());

    for theme in [
        WinUiTheme::light(),
        WinUiTheme::dark(),
        WinUiTheme::high_contrast(HighContrastScheme::Aquatic),
        WinUiTheme::high_contrast(HighContrastScheme::Desert),
        WinUiTheme::high_contrast(HighContrastScheme::Dusk),
        WinUiTheme::high_contrast(HighContrastScheme::NightSky),
    ] {
        let _ = TextBlock::new("x")
            .tone(TextTone::Secondary)
            .align(rune::Align::Center)
            .fonts(FontPreference::Medeo)
            .build(&theme);
    }
}

// ---------- TextBox ----------

#[derive(Default)]
struct TextBoxState {
    edit: TextEdit,
    focus_within: Option<bool>,
    clears: usize,
    submits: usize,
}

fn textbox_view(s: &TextBoxState, _: &mut Cx<TextBoxState>) -> El {
    let theme = WinUiTheme::dark();
    col().child(
        TextBox::new("tb", &s.edit)
            .header("Name")
            .description("Required")
            .placeholder("Enter your name")
            .clear_button(true)
            .always_show_clear_button(true)
            .width(280.0)
            .on_edit(|s: &mut TextBoxState| &mut s.edit)
            .on_clear(|s: &mut TextBoxState, _| s.clears += 1)
            .on_submit(|s: &mut TextBoxState, _| s.submits += 1)
            .on_focus_within_change(|s: &mut TextBoxState, within, _| s.focus_within = Some(within))
            .build(&theme),
    )
}

#[test]
fn textbox_anatomy_geometry_and_clear_button() {
    let mut rt = Runtime::new(
        TextBoxState {
            edit: TextEdit::new("Ada"),
            ..TextBoxState::default()
        },
        textbox_view,
        (320.0, 120.0),
        Env::new(true, 1.0),
    );
    rt.frame(0.0);

    // Frame: 280 wide (explicit), 32 minimum height single-line.
    let frame = rect(&rt, "tb");
    assert_eq!(frame[2], 280.0);
    assert!(frame[3] >= 32.0, "frame height {} >= 32", frame[3]);
    assert_eq!(
        super::input_chrome::text_control_border_widths(false),
        [4.0 / 3.0, 4.0 / 3.0, 0.0, 4.0 / 3.0],
        "unfocused chrome leaves the bottom edge to the single strong-stroke bar"
    );

    // Unfocused elevation bottom bar uses the XAML pixel-rounded one-dip width. It is
    // painted as the bottom side of a pinned full-frame rounded border so the stroke
    // follows the control corners rather than stopping at a rectangular strip.
    let bottom = rt
        .elements()
        .into_iter()
        .find(|element| element.key.as_deref() == Some("tb-elevation-bottom"))
        .expect("missing tb-elevation-bottom");
    assert_eq!(
        bottom.border_color,
        Some(WinUiTheme::dark().colors.control_strong_stroke_default),
        "unfocused elevation bottom border brush"
    );
    assert_eq!(rect(&rt, "tb-elevation-bottom"), frame);
    assert!(rt.presented("tb-header").is_some());
    assert!(rt.presented("tb-description").is_some());

    // Non-empty editable text shows the clear button; clicking empties the edit.
    assert!(rt.presented("tb-clear").is_some());
    let clear = rect(&rt, "tb-clear");
    assert_eq!(clear[2], 30.0, "WinUI clear button width");
    assert_eq!(
        clear[3],
        frame[3] - 8.0,
        "clear button stretches vertically inside 4 px margins"
    );
    rt.pointer_move(clear[0] + clear[2] * 0.5, clear[1] + clear[3] * 0.5);
    settle(&mut rt);
    assert!(
        hover(&rt, "tb-clear") > 0.9,
        "clear button owns its independent hover state"
    );
    assert!(
        hover(&rt, "tb-fill") <= 0.01,
        "clear button hover does not also light the whole input: {}",
        hover(&rt, "tb-fill")
    );
    click(&mut rt, "tb-clear");
    assert_eq!(rt.state.edit.text, "");
    assert_eq!(rt.state.clears, 1);
    settle(&mut rt);
    assert!(rt.presented("tb-clear").is_none());
}

#[test]
fn textbox_focused_state_has_two_px_accent_bar() {
    fn view(_: &(), _: &mut Cx<()>) -> El {
        let theme = WinUiTheme::dark();
        let edit = TextEdit::new("x");
        col().child(
            TextBox::<()>::new("focus-tb", &edit)
                .focused(true)
                .width(200.0)
                .build(&theme),
        )
    }
    let mut rt = Runtime::new((), view, (240.0, 60.0), Env::new(true, 1.0));
    rt.frame(0.0);
    // The accent band is the 2 px bottom side of a pinned full-frame rounded
    // border, so its layout box hugs the frame while only the bottom stroke
    // of `text_control_focused_bottom_border_thickness` is visible.
    let bar = rect(&rt, "focus-tb-focus-bar");
    let frame = rect(&rt, "focus-tb");
    assert_eq!(
        bar, frame,
        "the focus border element is pinned over the whole frame"
    );
    assert_eq!(
        winui_tokens::WinUiMetrics::default().text_control_focused_bottom_border_thickness,
        2.0,
        "focused accent border thickness is 2 px"
    );
    assert_eq!(
        opacity(&rt, "focus-tb-focus-bar"),
        1.0,
        "forced focus renders the accent bar immediately"
    );
}

#[derive(Default)]
struct FocusChromeState {
    edit: TextEdit,
}

fn focus_chrome_view(s: &FocusChromeState, _: &mut Cx<FocusChromeState>) -> El {
    let theme = WinUiTheme::dark();
    col().child(
        TextBox::new("intrinsic", &s.edit)
            .header("Name")
            .width(240.0)
            .on_edit(|s: &mut FocusChromeState| &mut s.edit)
            .build(&theme),
    )
}

#[test]
fn textbox_focus_chrome_is_intrinsic_and_hover_alone_does_not_reveal_it() {
    let mut rt = Runtime::new(
        FocusChromeState::default(),
        focus_chrome_view,
        (400.0, 100.0),
        Env::new(true, 1.0),
    );
    rt.frame(0.0);
    assert_eq!(opacity(&rt, "intrinsic-focus-bar"), 0.0);
    assert_eq!(opacity(&rt, "intrinsic-focus-fill"), 0.0);
    assert_eq!(
        rect(&rt, "intrinsic-focus-bar"),
        rect(&rt, "intrinsic"),
        "the rounded focus border hugs the frame"
    );

    let input = rect(&rt, "intrinsic-input");
    let (ix, iy) = (input[0] + input[2] * 0.5, input[1] + input[3] * 0.5);
    rt.pointer_move(ix, iy);
    pump(&mut rt, 30);
    assert!(
        hover(&rt, "intrinsic-fill") > 0.9,
        "the input hover fill still animates while focus chrome stays hidden"
    );
    assert!(
        opacity(&rt, "intrinsic-focus-bar") <= 0.01,
        "hover alone revealed the accent bar: {}",
        opacity(&rt, "intrinsic-focus-bar")
    );
    assert!(
        opacity(&rt, "intrinsic-focus-fill") <= 0.01,
        "hover alone revealed the active input fill"
    );

    click(&mut rt, "intrinsic-input");
    assert!(rt.state.edit.focused, "click focused the bound text edit");
    pump(&mut rt, 30);
    assert!(
        opacity(&rt, "intrinsic-focus-bar") > 0.9,
        "click did not reveal the accent bar: {}",
        opacity(&rt, "intrinsic-focus-bar")
    );
    assert!(
        opacity(&rt, "intrinsic-focus-fill") > 0.9,
        "click did not reveal the active input fill"
    );

    rt.pointer_move(390.0, 90.0);
    rt.pointer_down(390.0, 90.0);
    rt.pointer_up(390.0, 90.0);
    rt.frame(1.0 / 60.0);
    assert!(
        !rt.state.edit.focused,
        "outside click blurred the text edit"
    );
    pump(&mut rt, 30);
    assert!(
        opacity(&rt, "intrinsic-focus-bar") <= 0.05,
        "accent bar did not hide on blur: {}",
        opacity(&rt, "intrinsic-focus-bar")
    );

    key_press(&mut rt, Key::Tab);
    assert!(rt.state.edit.focused, "Tab focused the bound text edit");
    rt.pointer_move(ix, iy);
    pump(&mut rt, 30);
    assert!(
        opacity(&rt, "intrinsic-focus-bar") > 0.9,
        "Tab did not reveal the accent bar: {}",
        opacity(&rt, "intrinsic-focus-bar")
    );
    assert!(
        opacity(&rt, "intrinsic-focus-fill") > 0.9,
        "Tab did not reveal the active input fill"
    );
}

#[test]
fn textbox_keyboard_focus_visual_wraps_the_frame() {
    let mut rt = Runtime::new(
        FocusChromeState::default(),
        focus_chrome_view,
        (400.0, 100.0),
        Env::new(true, 1.0),
    );
    rt.frame(0.0);
    key_press(&mut rt, Key::Tab);
    assert!(rt.state.edit.focused, "Tab focused the bound text edit");
    pump(&mut rt, 5);

    // The secondary stroke is a pinned sibling of the frame, one point outside
    // its border box on every side; the primary stroke is the chrome wrapper's
    // own ring, three points out.
    let frame = rect(&rt, "intrinsic");
    let chrome = rect(&rt, "intrinsic-chrome");
    assert_eq!(chrome, frame, "the unclipped chrome wrapper hugs the frame");
    let inner = rect(&rt, "intrinsic-focus-inner");
    for axis in 0..2 {
        assert!(
            (inner[axis] - (frame[axis] - 1.0)).abs() < 0.01,
            "secondary stroke sits 1 pt outside the frame"
        );
        assert!(
            (inner[axis + 2] - (frame[axis + 2] + 2.0)).abs() < 0.01,
            "secondary stroke is 1 pt wider than the frame plus its inset"
        );
    }
}

#[test]
fn caret_ink_inverts_the_focused_input_fill() {
    let dark = winui_tokens::color::channels8(caret_ink(&WinUiTheme::dark()));
    assert!(
        (190..=230).contains(&dark[0]) && dark[0] == dark[1] && dark[1] == dark[2],
        "dark caret ink is a dimmed grey near #CECECE, got {dark:?}"
    );
    let light = winui_tokens::color::channels8(caret_ink(&WinUiTheme::light()));
    assert!(
        light[0] < 30 && light[1] < 30 && light[2] < 30,
        "light caret ink inverts the white focused fill to near-black, got {light:?}"
    );
}

#[test]
fn textbox_high_contrast_uses_border_not_elevation_bar() {
    fn view(_: &(), _: &mut Cx<()>) -> El {
        let theme = WinUiTheme::high_contrast(HighContrastScheme::Aquatic);
        let edit = TextEdit::new("x");
        col().child(
            TextBox::<()>::new("hc-tb", &edit)
                .focused(true)
                .width(200.0)
                .build(&theme),
        )
    }
    let mut rt = Runtime::new((), view, (240.0, 60.0), Env::new(true, 1.0));
    rt.frame(0.0);
    assert!(
        rt.presented("hc-tb-elevation-bottom").is_none(),
        "high contrast uses a uniform border instead of the bottom bar"
    );
    assert!(rt.presented("hc-tb").is_some());
}

#[test]
fn textbox_multiline_placeholder_disabled_and_states_build() {
    fn view(_: &(), _: &mut Cx<()>) -> El {
        let theme = WinUiTheme::dark();
        let empty = TextEdit::new("");
        col()
            .child(
                TextBox::<()>::new("multi", &empty)
                    .multiline(true)
                    .placeholder("Compose")
                    .width(240.0)
                    .build(&theme),
            )
            .child(
                TextBox::<()>::new("disabled-tb", &empty)
                    .header("Disabled")
                    .disabled(true)
                    .width(240.0)
                    .build(&theme),
            )
    }
    let mut rt = Runtime::new((), view, (280.0, 200.0), Env::new(true, 1.0));
    rt.frame(0.0);
    assert!(rect(&rt, "multi")[3] >= 64.0, "multiline grows past 32 px");
    assert!(rt.presented("disabled-tb").is_some());
    assert!(
        rt.presented("disabled-tb-elevation-bottom").is_none(),
        "disabled inputs use the uniform faint border without the strong bottom bar"
    );
    assert_eq!(
        super::input_chrome::text_control_border_widths(true),
        [4.0 / 3.0, 4.0 / 3.0, 4.0 / 3.0, 4.0 / 3.0],
        "disabled inputs keep their uniform bottom border"
    );
    // Disabled inputs never show a clear button even with text.
    let theme = WinUiTheme::light();
    let filled = TextEdit::new("x");
    let _ = TextBox::<()>::new("d2", &filled)
        .disabled(true)
        .clear_button(true)
        .build(&theme);
}

#[derive(Default)]
struct ClearVisibilityState {
    edit: TextEdit,
    focused: bool,
    force: bool,
}

fn clear_visibility_view(s: &ClearVisibilityState, _: &mut Cx<ClearVisibilityState>) -> El {
    let theme = WinUiTheme::dark();
    col().child(
        TextBox::new("clear-vis", &s.edit)
            .clear_button(true)
            .focused(s.focused)
            .always_show_clear_button(s.force)
            .on_edit(|s: &mut ClearVisibilityState| &mut s.edit)
            .build(&theme),
    )
}

#[test]
fn textbox_clear_button_requires_focus_unless_forced() {
    let mut rt = Runtime::new(
        ClearVisibilityState {
            edit: TextEdit::new("text"),
            ..ClearVisibilityState::default()
        },
        clear_visibility_view,
        (280.0, 80.0),
        Env::new(true, 1.0),
    );
    rt.frame(0.0);
    assert!(rt.presented("clear-vis-clear").is_none());

    rt.state.focused = true;
    settle(&mut rt);
    assert!(rt.presented("clear-vis-clear").is_some());

    rt.state.focused = false;
    settle(&mut rt);
    assert!(rt.presented("clear-vis-clear").is_none());

    rt.state.force = true;
    settle(&mut rt);
    assert!(rt.presented("clear-vis-clear").is_some());
}

#[derive(Default)]
struct ClearPressState {
    edit: TextEdit,
    clears: usize,
}

fn clear_press_view(s: &ClearPressState, _: &mut Cx<ClearPressState>) -> El {
    let theme = WinUiTheme::dark();
    col().child(
        TextBox::new("clear-press", &s.edit)
            .clear_button(true)
            .width(240.0)
            .on_edit(|s: &mut ClearPressState| &mut s.edit)
            .on_clear(|s: &mut ClearPressState, _| s.clears += 1)
            .build(&theme),
    )
}

#[test]
fn textbox_clear_button_stays_pressed_when_it_is_clicked() {
    let mut rt = Runtime::new(
        ClearPressState {
            edit: TextEdit::new("text"),
            ..ClearPressState::default()
        },
        clear_press_view,
        (280.0, 80.0),
        Env::new(true, 1.0),
    );
    rt.frame(0.0);
    assert!(rt.presented("clear-press-clear").is_none());
    click(&mut rt, "clear-press-input");
    settle(&mut rt);
    assert!(rt.presented("clear-press-clear").is_some());
    click(&mut rt, "clear-press-clear");
    assert_eq!(rt.state.clears, 1, "clear press fired");
    assert_eq!(rt.state.edit.text, "");
    assert!(
        rt.state.edit.focused,
        "pressing an inner action preserves focus in the input"
    );
}

#[derive(Default)]
struct MultilineEnterState {
    edit: TextEdit,
    submits: usize,
    changes: usize,
}

fn multiline_enter_view(s: &MultilineEnterState, _: &mut Cx<MultilineEnterState>) -> El {
    let theme = WinUiTheme::dark();
    col().child(
        TextBox::new("multi-enter", &s.edit)
            .multiline(true)
            .width(260.0)
            .on_edit(|s: &mut MultilineEnterState| &mut s.edit)
            .on_input_change(|s: &mut MultilineEnterState, _| s.changes += 1)
            .on_submit(|s: &mut MultilineEnterState, _| s.submits += 1)
            .build(&theme),
    )
}

#[test]
fn textbox_multiline_plain_enter_inserts_newline_in_runtime() {
    let mut rt = Runtime::new(
        MultilineEnterState {
            edit: TextEdit::new("First"),
            ..MultilineEnterState::default()
        },
        multiline_enter_view,
        (300.0, 130.0),
        Env::new(true, 1.0),
    );
    rt.frame(0.0);
    click(&mut rt, "multi-enter-input");
    key_press(&mut rt, Key::Enter);
    assert_eq!(rt.state.edit.text, "First\n");
    assert_eq!(rt.state.submits, 0, "plain Enter is accepted as a newline");
    assert_eq!(
        rt.state.changes, 1,
        "the inserted newline notifies input change"
    );
}

// ---------- PasswordBox ----------

#[derive(Default)]
struct PasswordState {
    edit: TextEdit,
    toggles: usize,
}

fn password_view(s: &PasswordState, _: &mut Cx<PasswordState>) -> El {
    let theme = WinUiTheme::dark();
    col().child(
        PasswordBox::new("pw", &s.edit)
            .header("Password")
            .reveal_button_always_visible(true)
            .on_edit(|s: &mut PasswordState| &mut s.edit)
            .on_toggle_reveal(|s: &mut PasswordState, _| s.toggles += 1)
            .width(260.0)
            .build(&theme),
    )
}

#[test]
fn passwordbox_reveal_button_follows_content_and_mode() {
    let mut rt = Runtime::new(
        PasswordState {
            edit: TextEdit::new("hunter2"),
            ..PasswordState::default()
        },
        password_view,
        (300.0, 100.0),
        Env::new(true, 1.0),
    );
    rt.frame(0.0);
    assert!(
        rt.presented("pw-reveal").is_some(),
        "non-empty peek shows the eye"
    );
    click(&mut rt, "pw-reveal");
    assert_eq!(rt.state.toggles, 1);

    // Empty input hides the affordance.
    rt.state.edit.clear();
    settle(&mut rt);
    assert!(rt.presented("pw-reveal").is_none());

    // Hidden mode never shows it; Visible mode never needs it.
    let theme = WinUiTheme::dark();
    let filled = TextEdit::new("secret");
    let _ = PasswordBox::<()>::new("p1", &filled)
        .reveal_mode(PasswordRevealMode::Hidden)
        .build(&theme);
    let _ = PasswordBox::<()>::new("p2", &filled)
        .reveal_mode(PasswordRevealMode::Visible)
        .revealed(true)
        .build(&theme);
    assert_eq!(PasswordRevealMode::default(), PasswordRevealMode::Peek);
}

#[derive(Default)]
struct PasswordVisibilityState {
    edit: TextEdit,
    focused: bool,
    force: bool,
    read_only: bool,
}

fn password_visibility_view(
    s: &PasswordVisibilityState,
    _: &mut Cx<PasswordVisibilityState>,
) -> El {
    let theme = WinUiTheme::dark();
    col().child(
        PasswordBox::<PasswordVisibilityState>::new("pw-vis", &s.edit)
            .focused(s.focused)
            .read_only(s.read_only)
            .reveal_button_always_visible(s.force)
            .build(&theme),
    )
}

#[test]
fn passwordbox_peek_button_requires_focus_and_editable_unless_forced() {
    let mut rt = Runtime::new(
        PasswordVisibilityState {
            edit: TextEdit::new("secret"),
            ..PasswordVisibilityState::default()
        },
        password_visibility_view,
        (280.0, 80.0),
        Env::new(true, 1.0),
    );
    rt.frame(0.0);
    assert!(rt.presented("pw-vis-reveal").is_none());

    rt.state.focused = true;
    settle(&mut rt);
    assert!(rt.presented("pw-vis-reveal").is_some());

    rt.state.read_only = true;
    settle(&mut rt);
    assert!(rt.presented("pw-vis-reveal").is_none());

    rt.state.read_only = false;
    rt.state.focused = false;
    rt.state.force = true;
    settle(&mut rt);
    assert!(rt.presented("pw-vis-reveal").is_some());
}

#[derive(Default)]
struct PeekState {
    edit: TextEdit,
    revealed: bool,
    changes: Vec<bool>,
}

fn peek_view(s: &PeekState, _: &mut Cx<PeekState>) -> El {
    let theme = WinUiTheme::dark();
    col().child(
        PasswordBox::new("peek", &s.edit)
            .revealed(s.revealed)
            .on_edit(|s: &mut PeekState| &mut s.edit)
            .on_reveal_change(|s: &mut PeekState, revealed, _| {
                s.revealed = revealed;
                s.changes.push(revealed);
            })
            .width(260.0)
            .build(&theme),
    )
}

#[test]
fn passwordbox_peek_reveals_on_pointer_down_and_masks_on_pointer_up() {
    let mut rt = Runtime::new(
        PeekState {
            edit: TextEdit::new("secret"),
            ..PeekState::default()
        },
        peek_view,
        (300.0, 90.0),
        Env::new(true, 1.0),
    );
    rt.frame(0.0);
    assert!(rt.presented("peek-reveal").is_none());
    click(&mut rt, "peek-input");
    settle(&mut rt);
    let r = rect(&rt, "peek-reveal");
    let (x, y) = (r[0] + r[2] * 0.5, r[1] + r[3] * 0.5);

    rt.pointer_down(x, y);
    rt.frame(1.0 / 60.0);
    assert!(rt.state.revealed, "press-and-hold reveals immediately");
    assert!(
        rt.state.edit.focused,
        "peek press preserves focus in the password input"
    );

    rt.pointer_up(x, y);
    rt.frame(1.0 / 60.0);
    assert!(!rt.state.revealed, "pointer release masks again");
    assert_eq!(rt.state.changes, [true, false]);
}

// ---------- NumberBox ----------

#[test]
fn numberbox_state_arithmetic_clamping_and_sync() {
    let mut state = NumberBoxState::new(5.0);
    assert_eq!(state.value, 5.0);
    assert_eq!(state.min, 0.0);
    assert_eq!(state.max, 100.0);
    assert_eq!(state.small_change, 1.0);
    assert_eq!(state.large_change, 10.0);

    state.increment();
    assert_eq!(state.value, 6.0);
    assert_eq!(state.edit.text, "6");
    state.decrement();
    state.decrement();
    assert_eq!(state.value, 4.0);

    let mut ranged = NumberBoxState::new(0.0).with_range(0.0, 10.0);
    ranged.set_value(42.0);
    assert_eq!(ranged.value, 10.0, "clamped to max");
    ranged.set_value(-3.0);
    assert_eq!(ranged.value, 0.0, "clamped to min");
    assert_eq!(ranged.edit.text, "0");

    ranged.edit.replace_text("7.5");
    assert_eq!(ranged.sync_from_edit(), Some(7.5));
    assert_eq!(ranged.value, 7.5);

    ranged.edit.replace_text("not-a-number");
    assert_eq!(ranged.sync_from_edit(), None);
    assert_eq!(ranged.value, 7.5, "invalid input leaves the value");

    ranged.edit.replace_text("999");
    assert_eq!(ranged.sync_from_edit(), Some(10.0), "typed input clamps");

    // Fractional steps format compactly.
    let mut frac = NumberBoxState::new(0.0).with_small_change(0.25);
    frac.increment();
    assert_eq!(frac.value, 0.25);
    assert_eq!(frac.edit.text, "0.25");

    // NaN is rejected, infinity is clamped away.
    let mut finite = NumberBoxState::new(1.0).with_range(0.0, 100.0);
    let before = finite.value;
    finite.set_value(f64::NAN);
    assert_eq!(finite.value, before);

    let nan_constructed = NumberBoxState::new(f64::NAN);
    assert!(nan_constructed.value.is_finite());
    assert!(!nan_constructed.edit.text.is_empty());

    let mut unbounded = NumberBoxState::new(5.0).with_range(f64::NAN, f64::INFINITY);
    unbounded.set_value(12.5);
    assert_eq!(unbounded.value, 12.5);
    unbounded.set_value(f64::NAN);
    assert_eq!(unbounded.value, 12.5);
    assert!(unbounded.value.is_finite());

    let mut upper_bounded = NumberBoxState::new(5.0).with_range(f64::NAN, 10.0);
    upper_bounded.set_value(f64::INFINITY);
    assert_eq!(upper_bounded.value, 10.0);

    let mut reversed = NumberBoxState::new(5.0).with_range(10.0, 0.0);
    reversed.set_value(-2.0);
    assert_eq!(reversed.value, 0.0);
}

#[derive(Default)]
struct NumberState {
    number: NumberBoxState,
    increments: usize,
    decrements: usize,
}

fn number_view(s: &NumberState, _: &mut Cx<NumberState>) -> El {
    let theme = WinUiTheme::dark();
    col().child(
        NumberBox::new("nb", &s.number)
            .header("Quantity")
            .state_access(|s: &mut NumberState| &mut s.number)
            .on_increment(|s: &mut NumberState, _| s.increments += 1)
            .on_decrement(|s: &mut NumberState, _| s.decrements += 1)
            .build(&theme),
    )
}

#[test]
fn numberbox_inline_spinner_clicks_and_keyboard_step() {
    let mut rt = Runtime::new(
        NumberState {
            number: NumberBoxState::new(2.0).with_range(0.0, 3.0),
            ..NumberState::default()
        },
        number_view,
        (300.0, 100.0),
        Env::new(true, 1.0),
    );
    rt.frame(0.0);

    // Inline mode: adjacent up/down buttons with separators.
    assert!(rt.presented("nb-inline-spin").is_some());
    assert!(rt.presented("nb-increment").is_some());
    assert!(rt.presented("nb-decrement").is_some());
    assert!(
        rect(&rt, "nb-increment")[2] >= 32.0,
        "inline spin buttons are at least 32 px wide"
    );
    assert!(
        rect(&rt, "nb-increment")[3] >= 24.0,
        "inline spin buttons are vertically inset by 4 px"
    );

    click(&mut rt, "nb-increment");
    assert_eq!(rt.state.number.value, 3.0);
    assert_eq!(rt.state.increments, 1);
    click(&mut rt, "nb-increment");
    assert_eq!(rt.state.number.value, 3.0, "clamped at max");
    assert_eq!(
        rt.state.increments, 1,
        "the max-bound up button is disabled"
    );
    click(&mut rt, "nb-decrement");
    assert_eq!(rt.state.number.value, 2.0);
    assert_eq!(rt.state.decrements, 1);

    // Keyboard stepping once the field has focus.
    click(&mut rt, "nb-input");
    key_press(&mut rt, Key::Up);
    assert_eq!(rt.state.number.value, 3.0, "ArrowUp increments");
    key_press(&mut rt, Key::Down);
    assert_eq!(rt.state.number.value, 2.0, "ArrowDown decrements");
}

#[test]
fn numberbox_spin_buttons_disable_at_min_and_max() {
    let mut rt = Runtime::new(
        NumberState {
            number: NumberBoxState::new(0.0).with_range(0.0, 1.0),
            ..NumberState::default()
        },
        number_view,
        (300.0, 100.0),
        Env::new(true, 1.0),
    );
    rt.frame(0.0);

    click(&mut rt, "nb-decrement");
    assert_eq!(rt.state.number.value, 0.0);
    assert_eq!(
        rt.state.decrements, 0,
        "the min-bound down button is disabled"
    );

    click(&mut rt, "nb-increment");
    assert_eq!(rt.state.number.value, 1.0);
    assert_eq!(rt.state.increments, 1);
    settle(&mut rt);
    click(&mut rt, "nb-increment");
    assert_eq!(rt.state.number.value, 1.0);
    assert_eq!(
        rt.state.increments, 1,
        "the max-bound up button is disabled"
    );
}

#[test]
fn numberbox_spin_button_placement_modes() {
    let theme = WinUiTheme::dark();
    let state = NumberBoxState::new(1.0);

    // Hidden: no spinner affordances at all.
    fn hidden_view(_: &(), _: &mut Cx<()>) -> El {
        let theme = WinUiTheme::dark();
        let state = NumberBoxState::new(1.0);
        col().child(
            NumberBox::<()>::new("nbh", &state)
                .spin_button_placement(SpinButtonPlacementMode::Hidden)
                .build(&theme),
        )
    }
    let mut rt = Runtime::new((), hidden_view, (300.0, 80.0), Env::new(true, 1.0));
    rt.frame(0.0);
    assert!(rt.presented("nbh-increment").is_none());
    assert!(rt.presented("nbh-compact-spin").is_none());
    assert!(rt.presented("nbh").is_some());

    // Compact: single affordance button, no inline pair.
    fn compact_view(_: &(), _: &mut Cx<()>) -> El {
        let theme = WinUiTheme::dark();
        let state = NumberBoxState::new(1.0);
        col().child(
            NumberBox::<()>::new("nbc", &state)
                .spin_button_placement(SpinButtonPlacementMode::Compact)
                .build(&theme),
        )
    }
    let mut rt = Runtime::new((), compact_view, (300.0, 80.0), Env::new(true, 1.0));
    rt.frame(0.0);
    assert!(rt.presented("nbc-compact-spin").is_some());
    assert!(rt.presented("nbc-increment").is_none());

    assert_eq!(
        SpinButtonPlacementMode::default(),
        SpinButtonPlacementMode::Inline
    );
    let _ = NumberBox::<()>::new("nbd", &state).build(&theme);
}

#[test]
fn numberbox_compact_popup_mounts_into_overlay() {
    let state = NumberBoxState::new(1.0);
    let theme = WinUiTheme::dark();
    let mut overlay = OverlayLayer::new();

    // Closed: nothing mounts.
    let _ = NumberBox::<()>::new("nbp", &state)
        .spin_button_placement(SpinButtonPlacementMode::Compact)
        .build_with_overlay(&theme, &mut overlay);
    assert_eq!(overlay.len(), 0);

    // Open: light-dismiss scrim + popup mount.
    let _ = NumberBox::<()>::new("nbp", &state)
        .spin_button_placement(SpinButtonPlacementMode::Compact)
        .spin_popup_open(true)
        .build_with_overlay(&theme, &mut overlay);
    assert_eq!(overlay.len(), 2, "scrim + popup");
}

#[test]
fn numberbox_compact_popup_uses_winui_geometry() {
    fn view(_: &(), _: &mut Cx<()>) -> El {
        let theme = WinUiTheme::dark();
        let state = NumberBoxState::new(1.0);
        let mut overlay = OverlayLayer::new();
        let input = NumberBox::<()>::new("nbgeom", &state)
            .spin_button_placement(SpinButtonPlacementMode::Compact)
            .spin_popup_open(true)
            .width(220.0)
            .build_with_overlay(&theme, &mut overlay);
        winui_root(&theme, col().child(input), overlay)
    }

    let mut rt = Runtime::new((), view, (300.0, 220.0), Env::new(true, 1.0));
    rt.frame(0.0);
    for _ in 0..30 {
        rt.frame(1.0 / 60.0);
    }

    assert_eq!(rect(&rt, "nbgeom-popup-increment")[2], 36.0);
    assert_eq!(rect(&rt, "nbgeom-popup-increment")[3], 36.0);
    assert_eq!(rect(&rt, "nbgeom-popup-decrement")[2], 36.0);
    assert_eq!(rect(&rt, "nbgeom-popup-decrement")[3], 36.0);
    assert_eq!(rect(&rt, "nbgeom-spin-popup")[3], 88.0);
}

#[test]
fn numberbox_compact_popup_placement_matches_native_offsets() {
    fn view(_: &(), _: &mut Cx<()>) -> El {
        let theme = WinUiTheme::dark();
        let state = NumberBoxState::new(1.0);
        let mut overlay = OverlayLayer::new();
        let input = NumberBox::<()>::new("nbpos", &state)
            .spin_button_placement(SpinButtonPlacementMode::Compact)
            .spin_popup_open(true)
            .width(220.0)
            .build_with_overlay(&theme, &mut overlay);
        winui_root(&theme, col().padding(40.0).child(input), overlay)
    }

    let mut rt = Runtime::new((), view, (340.0, 260.0), Env::new(true, 1.0));
    rt.frame(0.0);
    for _ in 0..30 {
        rt.frame(1.0 / 60.0);
    }

    let spin = rect(&rt, "nbpos-compact-spin");
    let popup = rect(&rt, "nbpos-spin-popup");
    // `NumberBoxPopupHorizonalOffset=-21` measured from the indicator cell's
    // left edge: the popup's left edge sits 21 px left of the indicator's.
    assert!(
        (popup[0] - (spin[0] - 21.0)).abs() < 0.75,
        "popup left {} vs indicator left {} - 21",
        popup[0],
        spin[0]
    );
    // `NumberBoxPopupVerticalOffset=-27` is the centering of the native popup
    // on the input; the popup is vertically centered on the indicator, which
    // is itself centered in the input.
    let spin_center = spin[1] + spin[3] * 0.5;
    let popup_center = popup[1] + popup[3] * 0.5;
    assert!(
        (popup_center - spin_center).abs() < 1.0,
        "popup center {popup_center} vs indicator center {spin_center}"
    );
    // The popup overlaps the input interior: its right edge lands inside the
    // indicator's right edge rather than hanging outside the control.
    assert!(
        popup[0] + popup[2] < spin[0] + spin[2],
        "popup right edge {} inside indicator right edge {}",
        popup[0] + popup[2],
        spin[0] + spin[2]
    );
    // Horizontally the popup overlaps the indicator band.
    assert!(popup[0] < spin[0], "popup starts left of the indicator");
}

#[test]
fn numberbox_geometry_holds_at_fractional_scale() {
    fn view(_: &(), _: &mut Cx<()>) -> El {
        let theme = WinUiTheme::dark();
        let state = NumberBoxState::new(1.0);
        col().child(
            NumberBox::<()>::new("nbfrac", &state)
                .spin_button_placement(SpinButtonPlacementMode::Inline)
                .width(220.0)
                .build(&theme),
        )
    }

    for scale in [1.25, 1.5, 1.75] {
        let mut rt = Runtime::new((), view, (300.0, 100.0), Env::new(true, scale));
        rt.frame(0.0);
        let up = rect(&rt, "nbfrac-increment");
        let down = rect(&rt, "nbfrac-decrement");
        assert!(
            (up[2] - 32.0).abs() < 0.01,
            "scale {scale}: spin button width {} stays 32 dips",
            up[2]
        );
        assert!(
            (down[0] - (up[0] + up[2])).abs() < 0.01,
            "scale {scale}: inline buttons are flush so the 0,1,1,1 borders form 1 px seams"
        );
        let frame = rect(&rt, "nbfrac");
        assert!(
            up[3] > 24.0 && (up[1] - frame[1]).abs() < 2.0,
            "scale {scale}: spin buttons stretch the input interior height"
        );
    }
}

// ---------- AutoSuggestBox ----------

#[derive(Default)]
struct SuggestState {
    edit: TextEdit,
    open: bool,
    highlighted: Option<usize>,
    chosen: Option<usize>,
    queries: usize,
    dismisses: usize,
}

fn suggest_view(s: &SuggestState, _: &mut Cx<SuggestState>) -> El {
    let theme = WinUiTheme::dark();
    let mut overlay = OverlayLayer::new();
    let input = AutoSuggestBox::new("asb", &s.edit)
        .placeholder("Search")
        .label("Search")
        .suggestions(["Apple", "Apricot", "Banana"])
        .open(s.open)
        .highlighted_index(s.highlighted)
        .width(260.0)
        .on_edit(|s: &mut SuggestState| &mut s.edit)
        .on_highlight_change(|s: &mut SuggestState, index, _| s.highlighted = index)
        .on_query_submitted(|s: &mut SuggestState, _| s.queries += 1)
        .on_suggestion_chosen(|s: &mut SuggestState, index, _| {
            s.chosen = Some(index);
            s.open = false;
        })
        .on_popup_dismiss(|s: &mut SuggestState, _| {
            s.open = false;
            s.dismisses += 1;
        })
        .build_with_overlay(&theme, &mut overlay);
    winui_root(&theme, col().child(input), overlay)
}

#[test]
fn autosuggestbox_popup_mounts_rows_and_choosing_writes_text() {
    let mut rt = Runtime::new(
        SuggestState {
            edit: TextEdit::new("Ap"),
            open: true,
            ..SuggestState::default()
        },
        suggest_view,
        (320.0, 300.0),
        Env::new(true, 1.0),
    );
    rt.frame(0.0);
    for _ in 0..30 {
        rt.frame(1.0 / 60.0);
    }

    assert!(
        rt.presented("asb-query").is_some(),
        "trailing search button"
    );
    let query_icon = rect(&rt, "asb-query-icon");
    assert_eq!(query_icon[2], 12.0, "WinUI search glyph width");
    assert_eq!(query_icon[3], 12.0, "WinUI search glyph height");
    assert!(
        rt.presented("asb-suggestions").is_some(),
        "anchored popup mounted"
    );
    assert!(
        rt.presented("asb-suggestions-scrim").is_some(),
        "light-dismiss scrim"
    );
    assert!(rt.presented("asb-suggestion-0").is_some());
    assert!(rt.presented("asb-suggestion-2").is_some());

    click(&mut rt, "asb-suggestion-1");
    assert_eq!(rt.state.chosen, Some(1));
    assert_eq!(
        rt.state.edit.text, "Apricot",
        "choice writes back into the edit"
    );

    // Query button notifies once the popup closed with the choice.
    settle(&mut rt);
    assert!(rt.presented("asb-suggestions").is_none());
    click(&mut rt, "asb-query");
    assert_eq!(rt.state.queries, 1);
}

#[test]
fn autosuggestbox_overlay_mounting_rules() {
    let theme = WinUiTheme::dark();
    let edit = TextEdit::new("ap");

    // Closed: nothing mounts.
    let mut overlay = OverlayLayer::new();
    let _ = AutoSuggestBox::<()>::new("a1", &edit)
        .suggestions(["Apple"])
        .open(false)
        .build_with_overlay(&theme, &mut overlay);
    assert_eq!(overlay.len(), 0);

    // Open but no suggestions: nothing mounts.
    let _ = AutoSuggestBox::<()>::new("a1", &edit)
        .open(true)
        .build_with_overlay(&theme, &mut overlay);
    assert_eq!(overlay.len(), 0);

    // Open with suggestions: scrim + popup.
    let _ = AutoSuggestBox::<()>::new("a1", &edit)
        .suggestions(["Apple", "Apricot"])
        .open(true)
        .build_with_overlay(&theme, &mut overlay);
    assert_eq!(overlay.len(), 2, "scrim + popup");
}

#[test]
fn autosuggestbox_keyboard_navigation_choice_escape_and_query_submit() {
    let mut rt = Runtime::new(
        SuggestState {
            edit: TextEdit::new("Ap"),
            ..SuggestState::default()
        },
        suggest_view,
        (320.0, 300.0),
        Env::new(true, 1.0),
    );
    rt.frame(0.0);
    click(&mut rt, "asb-input");
    assert_eq!(rt.presented_focus_key(), Some("asb-input"));
    rt.state.open = true;
    settle(&mut rt);

    key_press(&mut rt, Key::Enter);
    assert_eq!(
        rt.state.queries, 1,
        "Enter submits the query with no highlight"
    );

    key_press(&mut rt, Key::Down);
    assert_eq!(rt.state.highlighted, Some(0));
    key_press(&mut rt, Key::Down);
    assert_eq!(rt.state.highlighted, Some(1));
    key_press(&mut rt, Key::Enter);
    assert_eq!(rt.state.chosen, Some(1));
    assert_eq!(rt.state.edit.text, "Apricot");
    assert!(!rt.state.open);

    rt.state.open = true;
    rt.state.highlighted = Some(0);
    settle(&mut rt);
    key_press(&mut rt, Key::Escape);
    assert!(!rt.state.open, "Escape closes the popup");
    assert_eq!(rt.state.dismisses, 1);
}

#[test]
fn autosuggestbox_popup_height_is_capped_and_rows_scroll() {
    fn view(_: &(), _: &mut Cx<()>) -> El {
        let theme = WinUiTheme::dark();
        let edit = TextEdit::new("x");
        let suggestions = (0..20)
            .map(|i| format!("Suggestion {i}"))
            .collect::<Vec<_>>();
        let mut overlay = OverlayLayer::new();
        let input = AutoSuggestBox::<()>::new("long-asb", &edit)
            .suggestions(suggestions)
            .open(true)
            .width(260.0)
            .build_with_overlay(&theme, &mut overlay);
        winui_root(&theme, col().child(input), overlay)
    }

    let mut rt = Runtime::new((), view, (320.0, 500.0), Env::new(true, 1.0));
    rt.frame(0.0);
    for _ in 0..30 {
        rt.frame(1.0 / 60.0);
    }

    assert!(
        rect(&rt, "long-asb-suggestions")[3] <= 374.0,
        "popup height {} exceeds WinUI's 374 px cap",
        rect(&rt, "long-asb-suggestions")[3]
    );
    assert!(
        rect(&rt, "long-asb-suggestion-items")[3] <= 374.0,
        "scroll viewport height {} exceeds the cap",
        rect(&rt, "long-asb-suggestion-items")[3]
    );
    assert!(rect(&rt, "long-asb-suggestion-0")[3] >= 36.0);
}

#[test]
fn autosuggestbox_unicode_match_ranges_preserve_original_utf8_offsets() {
    let cases = [
        ("İstanbul", "i", 0, 2),
        ("ẞtraße", "ß", 0, 3),
        ("Café crème", "fé", 2, 5),
        ("Москва", "ОС", 2, 6),
    ];
    for (suggestion, query, start, end) in cases {
        let range = super::auto_suggest_box::highlight_match_range(suggestion, query);
        assert_eq!(range, Some((start, end)), "{suggestion} / {query}");
        let (start, end) = range.expect("matched range");
        assert!(suggestion.is_char_boundary(start));
        assert!(suggestion.is_char_boundary(end));
        assert!(start < end && end <= suggestion.len());
    }
    assert_eq!(
        super::auto_suggest_box::highlight_match_range("İstanbul", "İ"),
        Some((0, 2)),
        "expanding lowercase output maps back to the whole original char"
    );
}

// ---------- RichTextBlock ----------

#[test]
fn richtextblock_runs_compose_styled_content() {
    let theme = WinUiTheme::dark();
    let block = RichTextBlock::new()
        .run(RichRun::plain("Plain "))
        .run(RichRun::strong("bold "))
        .run(RichRun::italic("italic "))
        .run(RichRun::accent("accent "))
        .run(RichRun::code("code "))
        .run(RichRun::muted("muted "))
        .run(RichRun::underline("underline"))
        .key("rtb");
    let _ = block.build(&theme);

    fn view(_: &(), _: &mut Cx<()>) -> El {
        let theme = WinUiTheme::dark();
        col().child(
            RichTextBlock::new()
                .plain("Hello ")
                .strong("world")
                .key("rtb")
                .wrap()
                .max_lines(3)
                .build(&theme),
        )
    }
    let mut rt = Runtime::new((), view, (300.0, 100.0), Env::new(true, 1.0));
    rt.frame(0.0);
    assert!(rt.presented("rtb").is_some());

    // Helper constructors carry their semantic flags.
    assert_eq!(RichRun::strong("x").weight, Some(600.0));
    assert!(RichRun::italic("x").italic);
    assert!(RichRun::accent("x").accent);
    assert!(RichRun::code("x").mono);
    assert!(RichRun::muted("x").muted);
    assert!(RichRun::underline("x").underline);
    assert!(!RichRun::plain("x").italic);

    // Refinement builders chain.
    let run = RichRun::plain("x")
        .weight(700.0)
        .color(rune::Color::WHITE)
        .background(rune::Color::BLACK, 2.0);
    assert_eq!(run.weight, Some(700.0));

    let _ = RichTextBlock::from_runs([RichRun::plain("a"), RichRun::code("b")])
        .truncate()
        .align(rune::Align::Center)
        .tone(TextTone::Secondary)
        .variant(TextStyleVariant::Subtitle)
        .build(&theme);
    let _ = rich_text_block().plain("convenience").build(&theme);

    let wrapped = RichTextBlock::new().plain("wraps").wrap().build(&theme);
    assert!(
        wrapped.wraps(),
        "RichTextBlock::wrap reaches the text element"
    );
    let truncated = RichTextBlock::new()
        .plain("one line")
        .truncate()
        .build(&theme);
    assert!(!truncated.wraps(), "truncation remains single-line");
}

#[test]
fn richtextblock_wrap_changes_laid_out_height() {
    struct WrapLayoutState(bool);

    fn view(s: &WrapLayoutState, _: &mut Cx<WrapLayoutState>) -> El {
        let theme = WinUiTheme::dark();
        let long = "WinUI rich text wrapping wraps words at the available width instead of clipping them onto one line. "
            .repeat(3);
        let block = RichTextBlock::new().plain(long).key("wrap-layout");
        let block = if s.0 {
            block.wrap().build(&theme)
        } else {
            block.truncate().build(&theme)
        };
        col().child(block.w(96.0))
    }

    fn wrap_flag(rt: &Runtime<WrapLayoutState>) -> bool {
        rt.elements()
            .into_iter()
            .find(|element| element.key.as_deref() == Some("wrap-layout"))
            .expect("wrap-layout element")
            .wrap
    }

    let mut rt = Runtime::new(
        WrapLayoutState(true),
        view,
        (180.0, 260.0),
        Env::new(true, 1.0),
    );
    rt.frame(0.0);
    let wrapped_height = rect(&rt, "wrap-layout")[3];
    assert!(wrap_flag(&rt), "wrap is present in the laid-out tree");

    rt.state.0 = false;
    settle(&mut rt);
    let truncated_height = rect(&rt, "wrap-layout")[3];
    assert!(!wrap_flag(&rt), "truncate remains unwrapped");
    assert!(
        wrapped_height > truncated_height * 1.5,
        "wrapped height {wrapped_height} should exceed single-line truncated height {truncated_height}"
    );
}

// ---------- RichEditBox ----------

#[derive(Default)]
struct RichEditState {
    edit: TextEdit,
}

fn rich_edit_view(s: &RichEditState, _: &mut Cx<RichEditState>) -> El {
    let theme = WinUiTheme::dark();
    col().child(
        RichEditBox::new("reb", &s.edit)
            .header("Notes")
            .formatting_bar(true)
            .width(300.0)
            .on_edit(|s: &mut RichEditState| &mut s.edit)
            .build(&theme),
    )
}

#[test]
fn richeditbox_multiline_chrome_and_formatting_bar() {
    let mut rt = Runtime::new(
        RichEditState {
            edit: TextEdit::new("Some notes"),
        },
        rich_edit_view,
        (340.0, 220.0),
        Env::new(true, 1.0),
    );
    rt.frame(0.0);

    // TextBox chrome keys are shared, the frame is tall, and the bar has four toggles.
    assert!(rt.presented("reb").is_some());
    assert!(
        rect(&rt, "reb")[3] >= 96.0,
        "rich edit is a tall multiline surface"
    );
    assert!(rt.presented("reb-format-bar").is_some());
    assert!(rt.presented("reb-format-bold").is_some());
    assert!(rt.presented("reb-format-italic").is_some());
    assert!(rt.presented("reb-format-underline").is_some());
    assert!(rt.presented("reb-format-code").is_some());

    // Toggling bold through the bar mutates the bound edit model.
    click(&mut rt, "reb-format-bold");
    assert!(
        rt.state.edit.has_mark(&rune::Mark::Bold),
        "bold toggle routes through the edit model"
    );

    // Without the bar the control is plain multiline chrome.
    let theme = WinUiTheme::dark();
    let edit = TextEdit::new("x");
    let _ = RichEditBox::<()>::new("plain-reb", &edit)
        .placeholder("Write")
        .spellcheck(true)
        .min_height(120.0)
        .build(&theme);
    let _ = rich_edit_box::<()>("conv", &edit).build(&theme);
}

fn rich_multiline_enter_view(s: &MultilineEnterState, _: &mut Cx<MultilineEnterState>) -> El {
    let theme = WinUiTheme::dark();
    col().child(
        RichEditBox::new("rich-enter", &s.edit)
            .width(260.0)
            .on_edit(|s: &mut MultilineEnterState| &mut s.edit)
            .build(&theme),
    )
}

#[test]
fn richeditbox_plain_enter_inserts_newline_in_runtime() {
    let mut rt = Runtime::new(
        MultilineEnterState {
            edit: TextEdit::new("First"),
            ..MultilineEnterState::default()
        },
        rich_multiline_enter_view,
        (300.0, 150.0),
        Env::new(true, 1.0),
    );
    rt.frame(0.0);
    click(&mut rt, "rich-enter-input");
    key_press(&mut rt, Key::Enter);
    assert_eq!(rt.state.edit.text, "First\n");
}

// ---------- Cross-cutting ----------

#[test]
fn all_text_controls_build_across_themes_and_modes() {
    let themes = [
        WinUiTheme::light(),
        WinUiTheme::dark(),
        WinUiTheme::high_contrast(HighContrastScheme::Aquatic),
        WinUiTheme::high_contrast(HighContrastScheme::Desert),
        WinUiTheme::high_contrast(HighContrastScheme::Dusk),
        WinUiTheme::high_contrast(HighContrastScheme::NightSky),
    ];
    let edit = TextEdit::new("text");
    let number = NumberBoxState::new(3.0);
    for theme in &themes {
        let _ = TextBlock::new("display").build(theme);
        let _ = TextBox::<()>::new("x-tb", &edit).build(theme);
        let _ = PasswordBox::<()>::new("x-pw", &edit).build(theme);
        let _ = NumberBox::<()>::new("x-nb", &number).build(theme);
        let _ = AutoSuggestBox::<()>::new("x-asb", &edit)
            .suggestions(["a", "b"])
            .build(theme);
        let _ = RichTextBlock::new().plain("rich").build(theme);
        let _ = RichEditBox::<()>::new("x-reb", &edit).build(theme);
    }
}
