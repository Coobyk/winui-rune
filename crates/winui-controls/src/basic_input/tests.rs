use rune::{Color, Cx, El, Env, Key, KeyEvent, Mods, Runtime, col, el};
use winui_icons::FluentIcon;
use winui_tokens::{AccentPalette, HighContrastScheme, WinUiTheme};

use super::*;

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

fn keypress<S>(rt: &mut Runtime<S>, key: Key) {
    rt.key(KeyEvent {
        key,
        mods: Mods::default(),
    });
    rt.frame(1.0 / 60.0);
    rt.frame(1.0 / 60.0);
}

#[derive(Clone, Copy)]
struct ThemeCase {
    theme: WinUiTheme,
}

fn matrix_view(s: &ThemeCase, _: &mut Cx<ThemeCase>) -> El {
    let theme = s.theme;
    let mut overlays = crate::OverlayLayer::new();
    let combo = ComboBox::<ThemeCase>::new("combo")
        .placeholder("Choose")
        .items([ComboBoxItem::new("One"), ComboBoxItem::new("Two")])
        .selected(Some(0))
        .width(180.0)
        .build(&theme, &mut overlays);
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
        .child(
            CheckBox::<ThemeCase>::new("check", "Check")
                .checked(true)
                .build(&theme),
        )
        .child(
            CheckBox::<ThemeCase>::new("mixed", "Mixed")
                .indeterminate()
                .build(&theme),
        )
        .child(
            RadioButton::<ThemeCase>::new("radio", "Radio")
                .checked(true)
                .build(&theme),
        )
        .child(
            RadioButtons::<ThemeCase>::new("radio-group")
                .header("Group")
                .max_columns(2)
                .item(RadioButton::new("radio-a", "A").checked(true))
                .item(RadioButton::new("radio-b", "B"))
                .item(RadioButton::new("radio-c", "C"))
                .build(&theme),
        )
        .child(
            ToggleSwitch::<ThemeCase>::new("switch")
                .header("Switch")
                .on(true)
                .build(&theme),
        )
        .child(
            Slider::<ThemeCase>::new("slider", 50.0)
                .header("Slider")
                .width(200.0)
                .tick_placement(TickPlacement::BottomRight)
                .tick_frequency(25.0)
                .build(&theme),
        )
        .child(combo)
        .child(
            RatingControl::<ThemeCase>::new("rating")
                .value(Some(3.5))
                .caption("312 ratings")
                .build(&theme),
        )
        .child(
            ColorPicker::<ThemeCase>::new("color", ColorPickerState::new(210.0, 0.8, 0.9, 0.75))
                .spectrum_size(160.0)
                .alpha_slider(true)
                .build(&theme),
        )
}

#[test]
fn controls_have_winui_geometry_across_light_dark_custom_accent_and_high_contrast() {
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
            (420.0, 1180.0),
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
        assert_size(rect(&rt, "check-box"), 20.0, 20.0);
        assert_size(rect(&rt, "mixed-box"), 20.0, 20.0);
        assert_size(rect(&rt, "radio-circle"), 20.0, 20.0);
        assert_size(rect(&rt, "radio-dot"), 12.0, 12.0);
        assert_size(rect(&rt, "switch-track"), 40.0, 20.0);
        assert_size(rect(&rt, "switch-knob"), 12.0, 12.0);
        assert_size(rect(&rt, "slider-visual"), 200.0, 32.0);
        assert_size(rect(&rt, "combo-trigger"), 180.0, 32.0);
        assert_size(rect(&rt, "rating-star-0"), 20.0, 20.0);
        assert_size(rect(&rt, "color-spectrum"), 160.0, 160.0);
        assert_size(rect(&rt, "color-preview"), 44.0, 160.0);
        assert_size(rect(&rt, "color-value-slider"), 216.0, 12.0);
        assert_size(rect(&rt, "color-alpha-slider"), 216.0, 12.0);
        assert_size(rect(&rt, "color-hex"), 128.0, 32.0);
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

#[test]
fn slider_high_contrast_uses_system_highlight_button_text_and_gray_text() {
    for scheme in [
        HighContrastScheme::Aquatic,
        HighContrastScheme::Desert,
        HighContrastScheme::Dusk,
        HighContrastScheme::NightSky,
    ] {
        let theme = WinUiTheme::high_contrast(scheme);
        let colors = scheme.colors();
        assert_eq!(
            super::slider::slider_track_active_colors(&theme, ControlState::Rest),
            (colors.button_text, colors.highlight),
            "{scheme:?} rest"
        );
        assert_eq!(
            super::slider::slider_track_active_colors(&theme, ControlState::Hover),
            (colors.button_text, colors.highlight),
            "{scheme:?} hover"
        );
        assert_eq!(
            super::slider::slider_track_active_colors(&theme, ControlState::Disabled),
            (colors.gray_text, colors.gray_text),
            "{scheme:?} disabled"
        );
    }
}

#[derive(Default)]
struct InteractionState {
    button: usize,
    toggled: Vec<bool>,
    check: Option<CheckState>,
    radio: usize,
    switch: Option<bool>,
    slider: Vec<f32>,
    rating: Vec<Option<f32>>,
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
            CheckBox::<InteractionState>::new("check", "Check")
                .on_change(|s: &mut InteractionState, v| s.check = Some(v))
                .build(&theme),
        )
        .child(
            RadioButton::<InteractionState>::new("radio", "Radio")
                .on_change(|s: &mut InteractionState, v| {
                    if v {
                        s.radio += 1;
                    }
                })
                .build(&theme),
        )
        .child(
            ToggleSwitch::<InteractionState>::new("switch")
                .on_change(|s: &mut InteractionState, v| s.switch = Some(v))
                .build(&theme),
        )
        .child(
            Slider::<InteractionState>::new("slider", 50.0)
                .width(200.0)
                .step(1.0)
                .on_change(|s: &mut InteractionState, v| s.slider.push(v))
                .build(&theme),
        )
        .child(
            RatingControl::<InteractionState>::new("rating")
                .on_change(|s: &mut InteractionState, v| s.rating.push(v))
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
fn callbacks_fire_for_buttons_selection_switch_rating_and_split_segments() {
    let mut rt = Runtime::new(
        InteractionState::default(),
        interaction_view,
        (360.0, 520.0),
        Env::new(true, 1.0),
    );
    rt.frame(0.0);

    click(&mut rt, "button");
    click(&mut rt, "toggle");
    click(&mut rt, "check");
    click(&mut rt, "radio");
    click(&mut rt, "switch");
    click(&mut rt, "rating-star-2");
    click(&mut rt, "split-primary");
    click(&mut rt, "split-dropdown");

    assert_eq!(rt.state.button, 1);
    assert_eq!(rt.state.toggled, [true]);
    assert_eq!(rt.state.check, Some(CheckState::Checked));
    assert_eq!(rt.state.radio, 1);
    assert_eq!(rt.state.switch, Some(true));
    assert_eq!(rt.state.rating, [Some(3.0)]);
    assert_eq!(rt.state.split_primary, 1);
    assert_eq!(rt.state.split_dropdown, 1);
}

#[test]
fn slider_drag_snaps_and_keyboard_steps_home_end() {
    #[derive(Default)]
    struct S {
        value: f32,
    }
    fn view(s: &S, _: &mut Cx<S>) -> El {
        let theme = WinUiTheme::dark();
        col().padding(10.0).child(
            Slider::<S>::new("slider", s.value)
                .width(200.0)
                .step(5.0)
                .on_change(|s: &mut S, v| s.value = v)
                .build(&theme),
        )
    }
    let mut rt = Runtime::new(S { value: 50.0 }, view, (240.0, 100.0), Env::new(true, 1.0));
    rt.frame(0.0);
    let track = rect(&rt, "slider-visual");
    rt.pointer_down(track[0] + 20.0, track[1] + 16.0);
    rt.pointer_move(track[0] + 128.0, track[1] + 16.0);
    rt.frame(1.0 / 60.0);
    rt.pointer_up(track[0] + 128.0, track[1] + 16.0);
    rt.frame(1.0 / 60.0);
    assert!(
        (rt.state.value - 65.0).abs() < 0.51,
        "value={}",
        rt.state.value
    );

    let before = rt.state.value;
    keypress(&mut rt, Key::Right);
    assert!((rt.state.value - (before + 5.0)).abs() < 0.01);
    keypress(&mut rt, Key::Home);
    assert_eq!(rt.state.value, 0.0);
    keypress(&mut rt, Key::End);
    assert_eq!(rt.state.value, 100.0);
}

#[derive(Default)]
struct ComboState {
    open: bool,
    selected: Option<usize>,
    closes: usize,
    toggles: usize,
}

fn combo_view(s: &ComboState, _: &mut Cx<ComboState>) -> El {
    let theme = WinUiTheme::dark();
    let mut overlays = crate::OverlayLayer::new();
    let control = ComboBox::<ComboState>::new("combo")
        .placeholder("Pick")
        .items([
            ComboBoxItem::new("Alpha"),
            ComboBoxItem::new("Beta"),
            ComboBoxItem::new("Gamma").disabled(true),
        ])
        .selected(s.selected)
        .open(s.open)
        .width(180.0)
        .on_toggle(|s: &mut ComboState| {
            s.toggles += 1;
            s.open = !s.open;
        })
        .on_close(|s: &mut ComboState| {
            s.closes += 1;
            s.open = false;
        })
        .on_select(|s: &mut ComboState, index| s.selected = Some(index))
        .build(&theme, &mut overlays);
    crate::winui_root(
        &theme,
        el().w_full().h_full().padding(20.0).child(control),
        overlays,
    )
}

#[test]
fn combobox_mounts_anchored_overlay_and_select_close_light_dismiss() {
    let mut rt = Runtime::new(
        ComboState {
            open: true,
            selected: Some(1),
            closes: 0,
            toggles: 0,
        },
        combo_view,
        (360.0, 320.0),
        Env::new(true, 1.0),
    );
    rt.frame(0.0);
    rt.frame(1.0 / 60.0);

    assert_size(rect(&rt, "combo-trigger"), 180.0, 32.0);
    assert!(rt.presented("combo-scrim").is_some());
    assert!(rt.presented("combo-popup").is_some());
    assert!(rt.presented("combo-item-0").is_some());
    assert_size(rect(&rt, "combo-item-1-pill"), 3.0, 16.0);

    click(&mut rt, "combo-item-0");
    assert_eq!(rt.state.selected, Some(0));
    assert_eq!(rt.state.closes, 1);
    assert!(!rt.state.open);
    for frame in 1..32 {
        rt.frame(frame as f64 / 60.0);
    }
    assert!(rt.presented("combo-popup").is_none());

    click(&mut rt, "combo-trigger");
    assert_eq!(rt.state.toggles, 1);
    assert!(rt.state.open);
    rt.frame(1.0 / 60.0);
    assert!(rt.presented("combo-popup").is_some());

    rt.pointer_down(340.0, 300.0);
    rt.pointer_up(340.0, 300.0);
    rt.frame(2.0 / 60.0);
    rt.frame(3.0 / 60.0);
    assert_eq!(rt.state.closes, 2);
    assert!(!rt.state.open);
}

#[test]
fn combobox_chevron_stays_inset_and_label_truncates_across_themes_and_disabled() {
    #[derive(Clone, Copy)]
    struct Case {
        theme: WinUiTheme,
        disabled: bool,
    }

    fn view(s: &Case, _: &mut Cx<Case>) -> El {
        let theme = s.theme;
        let mut overlays = crate::OverlayLayer::new();
        let control = ComboBox::<Case>::new("combo")
            .items([ComboBoxItem::new(
                "A very long selection that must truncate before the chevron",
            )])
            .selected(Some(0))
            .disabled(s.disabled)
            .width(96.0)
            .build(&theme, &mut overlays);
        col().w(140.0).padding(10.0).child(control)
    }

    let themes = [
        WinUiTheme::light(),
        WinUiTheme::dark(),
        WinUiTheme::high_contrast(HighContrastScheme::Aquatic),
        WinUiTheme::high_contrast(HighContrastScheme::Desert),
        WinUiTheme::high_contrast(HighContrastScheme::Dusk),
        WinUiTheme::high_contrast(HighContrastScheme::NightSky),
    ];
    for theme in themes {
        for disabled in [false, true] {
            let mut rt = Runtime::new(
                Case { theme, disabled },
                view,
                (140.0, 70.0),
                Env::new(theme.mode.is_dark(), 1.0),
            );
            rt.frame(0.0);
            let trigger = rect(&rt, "combo-trigger");
            let slot = rect(&rt, "combo-chevron-slot");
            let chevron = rect(&rt, "combo-chevron");
            assert_eq!(slot[2], 32.0, "combo reserves a 32 px trailing glyph slot");
            assert_size(chevron, 12.0, 12.0);
            let trigger_right = trigger[0] + trigger[2];
            let chevron_right = chevron[0] + chevron[2];
            assert!(
                trigger_right - chevron_right >= 8.0,
                "chevron is flush with the trigger edge: trigger={trigger:?}, chevron={chevron:?}"
            );
            assert!(
                chevron_right <= trigger_right - 1.0,
                "chevron must remain inside the trigger border"
            );

            let label_rect = rect(&rt, "combo-text");
            let label_right = label_rect[0] + label_rect[2];
            assert!(
                label_right + 8.0 <= slot[0] + 0.01,
                "label rect {label_rect:?} must leave the 8 px gap before slot {slot:?}"
            );
            let label = rt
                .elements()
                .into_iter()
                .find(|element| element.key.as_deref() == Some("combo-text"))
                .expect("combo label");
            assert!(
                label.truncate,
                "combo label must truncate before the chevron"
            );
        }
    }
}

#[test]
fn color_picker_state_hsv_rgb_color_and_hex_roundtrip() {
    let red = ColorPickerState::new(0.0, 1.0, 1.0, 1.0);
    assert_eq!(red.to_srgb(), [1.0, 0.0, 0.0]);
    assert_eq!(red.to_rgb8(), [255, 0, 0]);
    assert_eq!(red.hex(), "#FF0000");

    for hex in ["#0078D4", "#4CC2FF", "#D13438", "#107C10"] {
        let state = ColorPickerState::from_hex(hex).expect(hex);
        assert_eq!(state.hex(), hex);
        let rgb = state.to_srgb();
        let roundtrip = ColorPickerState::from_srgb(rgb, state.alpha);
        assert!((roundtrip.hue - state.hue).abs() < 0.02, "{hex}");
        assert!((roundtrip.sat - state.sat).abs() < 0.002, "{hex}");
        assert!((roundtrip.val - state.val).abs() < 0.002, "{hex}");
        assert_eq!(roundtrip.to_rgb8(), state.to_rgb8(), "{hex}");
    }

    let alpha = ColorPickerState::from_hex("#11223380").unwrap();
    assert_eq!(alpha.hex_alpha(), "#11223380");
    let color = alpha.to_color();
    let roundtrip = ColorPickerState::from_color(color);
    assert!((roundtrip.hue - alpha.hue).abs() < 0.1);
    assert!((roundtrip.sat - alpha.sat).abs() < 0.005);
    assert!((roundtrip.val - alpha.val).abs() < 0.005);
    assert!((roundtrip.alpha - alpha.alpha).abs() < 0.005);
    assert_eq!(
        ColorPickerState::new(-30.0, 2.0, -1.0, 2.0),
        ColorPickerState::new(330.0, 1.0, 0.0, 1.0)
    );
}

#[test]
fn color_picker_drag_updates_hue_saturation_value_and_alpha() {
    #[derive(Clone, Copy)]
    struct S {
        color: ColorPickerState,
    }
    fn view(s: &S, _: &mut Cx<S>) -> El {
        let theme = WinUiTheme::dark();
        col().padding(10.0).child(
            ColorPicker::<S>::new("color", s.color)
                .spectrum_size(100.0)
                .alpha_slider(true)
                .on_change(|s: &mut S, next| s.color = next)
                .build(&theme),
        )
    }
    let mut rt = Runtime::new(
        S {
            color: ColorPickerState::new(0.0, 0.0, 1.0, 1.0),
        },
        view,
        (200.0, 300.0),
        Env::new(true, 1.0),
    );
    rt.frame(0.0);
    let spectrum = rect(&rt, "color-spectrum");
    rt.pointer_down(spectrum[0] + 50.0, spectrum[1] + 25.0);
    rt.pointer_up(spectrum[0] + 50.0, spectrum[1] + 25.0);
    rt.frame(1.0 / 60.0);
    assert!((rt.state.color.hue - 180.0).abs() < 4.0);
    assert!((rt.state.color.sat - 0.75).abs() < 0.03);

    let value = rect(&rt, "color-value-slider");
    rt.pointer_down(value[0] + 78.0, value[1] + 9.0);
    rt.pointer_up(value[0] + 78.0, value[1] + 9.0);
    rt.frame(1.0 / 60.0);
    assert!((rt.state.color.val - 0.5).abs() < 0.03);

    let alpha = rect(&rt, "color-alpha-slider");
    rt.pointer_down(alpha[0] + 39.0, alpha[1] + 9.0);
    rt.pointer_up(alpha[0] + 39.0, alpha[1] + 9.0);
    rt.frame(1.0 / 60.0);
    assert!((rt.state.color.alpha - 0.25).abs() < 0.03);
}

#[test]
fn disabled_and_forced_state_variants_construct_without_interaction() {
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
            .child(
                CheckBox::<S>::new("disabled-check", "Disabled")
                    .disabled(true)
                    .checked(true)
                    .build(&theme),
            )
            .child(
                ToggleSwitch::<S>::new("disabled-switch")
                    .disabled(true)
                    .on(true)
                    .build(&theme),
            )
            .child(
                Slider::<S>::new("disabled-slider", 50.0)
                    .disabled(true)
                    .width(160.0)
                    .build(&theme),
            )
    }
    let mut rt = Runtime::new(S::default(), view, (260.0, 360.0), Env::new(true, 1.0));
    rt.frame(0.0);
    assert_size(rect(&rt, "disabled-button"), 140.0, 32.0);
    assert_size(rect(&rt, "hover-button"), 140.0, 32.0);
    assert_size(rect(&rt, "pressed-subtle"), 140.0, 32.0);
    click(&mut rt, "disabled-button");
    assert_eq!(rt.state.presses, 0);
}

#[test]
fn rating_readonly_clear_and_half_value_behave() {
    #[derive(Default)]
    struct S {
        events: Vec<Option<f32>>,
    }
    fn view(_s: &S, _: &mut Cx<S>) -> El {
        let theme = WinUiTheme::dark();
        col()
            .padding(10.0)
            .gap(8.0)
            .child(
                RatingControl::<S>::new("ro")
                    .value(Some(2.5))
                    .read_only(true)
                    .on_change(|s: &mut S, v| s.events.push(v))
                    .build(&theme),
            )
            .child(
                RatingControl::<S>::new("clear")
                    .value(Some(3.0))
                    .clear_enabled(true)
                    .on_change(|s: &mut S, v| s.events.push(v))
                    .build(&theme),
            )
    }
    let mut rt = Runtime::new(S::default(), view, (260.0, 130.0), Env::new(true, 1.0));
    rt.frame(0.0);
    click(&mut rt, "ro-star-3");
    assert!(rt.state.events.is_empty());
    click(&mut rt, "clear-star-2");
    assert_eq!(rt.state.events, [None]);
}

#[test]
fn slider_large_change_and_off_center_thumb_drag() {
    #[derive(Default)]
    struct S {
        value: f32,
    }
    fn view(s: &S, _: &mut Cx<S>) -> El {
        let theme = WinUiTheme::dark();
        col().padding(10.0).child(
            Slider::<S>::new("slider", s.value)
                .width(200.0)
                .step(1.0)
                .large_change(25.0)
                .on_change(|s: &mut S, v| s.value = v)
                .build(&theme),
        )
    }
    let mut rt = Runtime::new(S { value: 50.0 }, view, (240.0, 100.0), Env::new(true, 1.0));
    rt.frame(0.0);
    let track0 = rect(&rt, "slider-visual");
    let initial_center = track0[0] + 9.0 + 0.5 * (200.0 - 18.0);
    rt.pointer_down(initial_center, track0[1] + 16.0);
    rt.pointer_up(initial_center, track0[1] + 16.0);
    rt.frame(1.0 / 60.0);
    keypress(&mut rt, Key::PageUp);
    assert!((rt.state.value - 75.0).abs() < 0.01, "{}", rt.state.value);
    keypress(&mut rt, Key::Right);
    assert!((rt.state.value - 76.0).abs() < 0.01, "{}", rt.state.value);

    rt.frame(0.0);
    let expected = rt.state.value;
    let track = rect(&rt, "slider-visual");
    let center = track[0] + 9.0 + expected / 100.0 * (200.0 - 18.0);
    rt.pointer_down(center + 4.0, track[1] + 16.0);
    rt.pointer_move(center + 4.0, track[1] + 16.0);
    rt.frame(1.0 / 60.0);
    rt.pointer_up(center + 4.0, track[1] + 16.0);
    rt.frame(1.0 / 60.0);
    assert!(
        (rt.state.value - expected).abs() < 0.01,
        "{}",
        rt.state.value
    );
}

#[test]
fn color_picker_hex_parsing_and_default_geometry() {
    assert_eq!(
        ColorPickerState::from_hex("#F00").unwrap().to_rgb8(),
        [255, 0, 0]
    );
    {
        let c = ColorPickerState::from_hex("33669980").unwrap();
        assert_eq!(c.to_rgb8(), [51, 102, 153]);
        assert!((c.alpha - 128.0 / 255.0).abs() < 0.005);
    }
    assert!(ColorPickerState::from_hex("#GG0000").is_none());
    fn view(_: &(), _: &mut Cx<()>) -> El {
        ColorPicker::<()>::new("color", ColorPickerState::default())
            .alpha_slider(true)
            .build(&WinUiTheme::dark())
    }
    let mut rt = Runtime::new((), view, (420.0, 420.0), Env::new(true, 1.0));
    rt.frame(0.0);
    assert_size(rect(&rt, "color-spectrum"), 256.0, 256.0);
    assert_size(rect(&rt, "color-preview"), 44.0, 256.0);
    assert_size(rect(&rt, "color-value-slider"), 312.0, 12.0);
    assert_size(rect(&rt, "color-alpha-slider"), 312.0, 12.0);
}

use crate::{ControlState, IconSource};
