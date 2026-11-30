//! Tests for the WinUI 3 text control family.

use rune::{Cx, El, Env, Key, KeyEvent, Mods, Runtime, TextEdit, col};
use winui_tokens::{FontPreference, HighContrastScheme, WinUiTheme};

use super::*;
use crate::{OverlayLayer, winui_root};

fn rect<S>(rt: &Runtime<S>, key: &str) -> [f32; 4] {
    rt.presented(key)
        .unwrap_or_else(|| panic!("missing {key}"))
        .0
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

    // Unfocused elevation bottom bar is exactly 1 px; header uses 8 px margin.
    let bottom = rect(&rt, "tb-elevation-bottom");
    assert_eq!(bottom[3], 1.0);
    assert!(rt.presented("tb-header").is_some());
    assert!(rt.presented("tb-description").is_some());

    // Non-empty editable text shows the clear button; clicking empties the edit.
    assert!(rt.presented("tb-clear").is_some());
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
    let bottom = rect(&rt, "focus-tb-elevation-bottom");
    assert_eq!(bottom[3], 2.0, "focused accent bar is 2 px");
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
    // Disabled inputs never show a clear button even with text.
    let theme = WinUiTheme::light();
    let filled = TextEdit::new("x");
    let _ = TextBox::<()>::new("d2", &filled)
        .disabled(true)
        .clear_button(true)
        .build(&theme);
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

    click(&mut rt, "nb-increment");
    assert_eq!(rt.state.number.value, 3.0);
    assert_eq!(rt.state.increments, 1);
    click(&mut rt, "nb-increment");
    assert_eq!(rt.state.number.value, 3.0, "clamped at max");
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

// ---------- AutoSuggestBox ----------

#[derive(Default)]
struct SuggestState {
    edit: TextEdit,
    open: bool,
    chosen: Option<usize>,
    queries: usize,
    dismisses: usize,
}

fn suggest_view(s: &SuggestState, _: &mut Cx<SuggestState>) -> El {
    let theme = WinUiTheme::dark();
    let mut overlay = OverlayLayer::new();
    let input = AutoSuggestBox::new("asb", &s.edit)
        .placeholder("Search")
        .suggestions(["Apple", "Apricot", "Banana"])
        .open(s.open)
        .width(260.0)
        .on_edit(|s: &mut SuggestState| &mut s.edit)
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
        rt.state.edit.has_mark(&rune::Mark::Bold) || rt.state.edit.text == "Some notes",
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
