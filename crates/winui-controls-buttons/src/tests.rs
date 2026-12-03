use rune::{Color, Cx, El, Env, Key, KeyEvent, Mods, Runtime, col};
use winui_controls_core::{ControlState, IconSource};
use winui_icons::FluentIcon;
use winui_tokens::{AccentPalette, HighContrastScheme, WinUiTheme};

use crate::{
    Button, ButtonVariant, DropDownButton, HyperlinkButton, RepeatButton, SplitButton,
    ToggleButton, ToggleSplitButton,
};

fn rect<S>(rt: &Runtime<S>, key: &str) -> [f32; 4] {
    rt.presented(key)
        .unwrap_or_else(|| panic!("missing {key}"))
        .0
}

fn assert_size(actual: [f32; 4], w: f32, h: f32) {
    assert!(
        (actual[2] - w).abs() < 0.01 && (actual[3] - h).abs() < 0.01,
        "size {actual:?} != {w}x{h}"
    );
}

fn click<S>(rt: &mut Runtime<S>, key: &str) {
    let r = rect(rt, key);
    let (x, y) = (r[0] + r[2] * 0.5, r[1] + r[3] * 0.5);
    rt.pointer_down(x, y);
    rt.pointer_up(x, y);
    rt.frame(1.0 / 60.0);
    rt.frame(1.0 / 60.0);
}

#[derive(Clone, Copy)]
struct ThemeCase {
    theme: WinUiTheme,
}

fn matrix_view(s: &ThemeCase, _: &mut Cx<ThemeCase>) -> El {
    let theme = s.theme;
    col()
        .padding(10.0)
        .gap(8.0)
        .child(
            Button::<ThemeCase>::new("button", "Button")
                .width(120.0)
                .build(&theme),
        )
        .child(
            ToggleButton::<ThemeCase>::new("toggle-button", "Toggle")
                .checked(true)
                .width(120.0)
                .build(&theme),
        )
        .child(
            RepeatButton::<ThemeCase>::new("repeat-button", "Repeat")
                .width(120.0)
                .build(&theme),
        )
        .child(HyperlinkButton::<ThemeCase>::new("hyperlink", "Link").build(&theme))
        .child(
            DropDownButton::<ThemeCase>::new("dropdown-button", "Drop down")
                .width(150.0)
                .build(&theme),
        )
        .child(
            SplitButton::<ThemeCase>::new("split-button", "Split")
                .width(180.0)
                .build(&theme),
        )
        .child(
            ToggleSplitButton::<ThemeCase>::new("toggle-split", "Split")
                .checked(true)
                .width(180.0)
                .build(&theme),
        )
}

#[test]
fn button_controls_have_winui_geometry_across_light_dark_custom_accent_and_high_contrast() {
    let custom =
        AccentPalette::from_base(rune::color::hex("#D13438").unwrap_or(Color::TRANSPARENT));
    let themes = [
        WinUiTheme::light(),
        WinUiTheme::dark(),
        WinUiTheme::dark().with_accent(custom),
        WinUiTheme::high_contrast(HighContrastScheme::Aquatic),
        WinUiTheme::high_contrast(HighContrastScheme::Desert),
        WinUiTheme::high_contrast(HighContrastScheme::Dusk),
        WinUiTheme::high_contrast(HighContrastScheme::NightSky),
    ];

    for theme in themes {
        let mut rt = Runtime::new(
            ThemeCase { theme },
            matrix_view,
            (420.0, 520.0),
            Env::new(theme.mode.is_dark(), 1.0),
        );
        rt.frame(0.0);
        assert_size(rect(&rt, "button"), 120.0, 32.0);
        assert_size(rect(&rt, "toggle-button"), 120.0, 32.0);
        assert_size(rect(&rt, "repeat-button"), 120.0, 32.0);
        assert_size(rect(&rt, "dropdown-button"), 150.0, 32.0);
        assert_size(rect(&rt, "split-button"), 180.0, 32.0);
        assert_size(rect(&rt, "split-button-divider"), 1.0, 32.0);
        assert_size(rect(&rt, "split-button-dropdown"), 35.0, 32.0);
    }
}

#[test]
fn hyperlink_button_fits_content_and_starts_in_vertical_columns() {
    fn view(_: &(), _: &mut Cx<()>) -> El {
        let theme = WinUiTheme::dark();
        col()
            .w(300.0)
            .padding(10.0)
            .child(HyperlinkButton::<()>::new("link", "Open documentation").build(&theme))
    }

    let mut rt = Runtime::new((), view, (320.0, 80.0), Env::new(true, 1.0));
    rt.frame(0.0);
    let link = rect(&rt, "link");
    assert_eq!(link[0], 10.0, "hyperlink stays left-aligned in the column");
    assert!(
        link[2] < 200.0,
        "hyperlink width {} should fit its label rather than stretching across the column",
        link[2]
    );
}

#[derive(Default)]
struct InteractionState {
    button: usize,
    toggled: Vec<bool>,
    split_primary: usize,
    split_dropdown: usize,
}

fn interaction_view(_: &InteractionState, _: &mut Cx<InteractionState>) -> El {
    let theme = WinUiTheme::dark();
    col()
        .padding(10.0)
        .gap(10.0)
        .child(
            Button::<InteractionState>::new("button", "Press")
                .width(100.0)
                .on_press(|s: &mut InteractionState| s.button += 1)
                .build(&theme),
        )
        .child(
            ToggleButton::<InteractionState>::new("toggle", "Toggle")
                .width(100.0)
                .on_toggle(|s: &mut InteractionState, v| s.toggled.push(v))
                .build(&theme),
        )
        .child(
            SplitButton::<InteractionState>::new("split", "Split")
                .width(160.0)
                .on_primary_press(|s: &mut InteractionState| s.split_primary += 1)
                .on_dropdown_press(|s: &mut InteractionState| s.split_dropdown += 1)
                .build(&theme),
        )
}

#[test]
fn button_callbacks_fire_for_press_toggle_and_split_segments() {
    let mut rt = Runtime::new(
        InteractionState::default(),
        interaction_view,
        (260.0, 180.0),
        Env::new(true, 1.0),
    );
    rt.frame(0.0);

    click(&mut rt, "button");
    click(&mut rt, "toggle");
    click(&mut rt, "split-primary");
    click(&mut rt, "split-dropdown");

    assert_eq!(rt.state.button, 1);
    assert_eq!(rt.state.toggled, [true]);
    assert_eq!(rt.state.split_primary, 1);
    assert_eq!(rt.state.split_dropdown, 1);
}

#[test]
fn disabled_and_forced_button_variants_construct_without_interaction() {
    #[derive(Default)]
    struct S {
        presses: usize,
    }
    fn view(_: &S, _: &mut Cx<S>) -> El {
        let theme = WinUiTheme::high_contrast(HighContrastScheme::Dusk);
        col()
            .padding(10.0)
            .gap(8.0)
            .child(
                Button::<S>::new("disabled-button", "Disabled")
                    .width(140.0)
                    .disabled(true)
                    .on_press(|s: &mut S| s.presses += 1)
                    .build(&theme),
            )
            .child(
                Button::<S>::new("hover-button", "Hover")
                    .width(140.0)
                    .state(ControlState::Hover)
                    .variant(ButtonVariant::Accent)
                    .leading_icon(IconSource::Fluent(FluentIcon::Add))
                    .trailing_icon(IconSource::Fluent(FluentIcon::ChevronDown))
                    .default_button()
                    .build(&theme),
            )
            .child(
                Button::<S>::new("pressed-subtle", "Pressed")
                    .width(140.0)
                    .state(ControlState::Pressed)
                    .variant(ButtonVariant::Subtle)
                    .build(&theme),
            )
    }
    let mut rt = Runtime::new(S::default(), view, (220.0, 180.0), Env::new(true, 1.0));
    rt.frame(0.0);
    assert_size(rect(&rt, "disabled-button"), 140.0, 32.0);
    assert_size(rect(&rt, "hover-button"), 140.0, 32.0);
    assert_size(rect(&rt, "pressed-subtle"), 140.0, 32.0);
    click(&mut rt, "disabled-button");
    assert_eq!(rt.state.presses, 0);
}

fn keypress<S>(rt: &mut Runtime<S>, key: Key) {
    rt.key(KeyEvent {
        key,
        mods: Mods::default(),
    });
    rt.frame(1.0 / 60.0);
    rt.frame(1.0 / 60.0);
}

#[test]
fn split_button_segments_are_keyboard_focusable_in_order() {
    fn view(_: &(), _: &mut Cx<()>) -> El {
        let theme = WinUiTheme::dark();
        col().padding(10.0).child(
            SplitButton::<()>::new("split", "Split")
                .width(160.0)
                .build(&theme),
        )
    }
    let mut rt = Runtime::new((), view, (220.0, 80.0), Env::new(true, 1.0));
    rt.frame(0.0);
    // Keyboard focus is what paints the focus visual the unclipped root must not cut off:
    // Tab reaches the primary segment first, then the dropdown segment.
    keypress(&mut rt, Key::Tab);
    assert_eq!(rt.presented_focus_key(), Some("split-primary"));
    keypress(&mut rt, Key::Tab);
    assert_eq!(rt.presented_focus_key(), Some("split-dropdown"));
}

#[test]
fn split_button_segment_geometry_is_exact_at_fractional_scale() {
    fn view(_: &(), _: &mut Cx<()>) -> El {
        let theme = WinUiTheme::dark();
        col().padding(10.0).child(
            SplitButton::<()>::new("split", "Split")
                .width(180.0)
                .build(&theme),
        )
    }
    // Point geometry is scale-independent: at 150% the 35 px dropdown segment, the 1 px
    // divider and the growing primary segment must keep their exact dip boxes.
    let mut rt = Runtime::new((), view, (240.0, 80.0), Env::new(true, 1.5));
    rt.frame(0.0);
    let root = rect(&rt, "split");
    let primary = rect(&rt, "split-primary");
    let divider = rect(&rt, "split-divider");
    let dropdown = rect(&rt, "split-dropdown");
    assert_size(root, 180.0, 32.0);
    assert_size(dropdown, 35.0, 32.0);
    assert_size(divider, 1.0, 32.0);
    assert!(
        (primary[0] - root[0]).abs() < 0.01,
        "primary starts at the root origin"
    );
    assert!(
        (divider[0] - (primary[0] + primary[2])).abs() < 0.01,
        "divider abuts the primary segment: {} + {} != {}",
        primary[0],
        primary[2],
        divider[0]
    );
    assert!(
        (dropdown[0] - (divider[0] + 1.0)).abs() < 0.01,
        "dropdown abuts the divider"
    );
    assert!(
        (dropdown[0] + dropdown[2] - (root[0] + root[2])).abs() < 0.01,
        "dropdown ends at the root's trailing edge"
    );
}
