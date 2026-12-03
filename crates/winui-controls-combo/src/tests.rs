use rune::{Color, Cx, El, Env, Runtime, col, el};
use winui_controls_core::{OverlayLayer, winui_root};
use winui_tokens::{AccentPalette, HighContrastScheme, WinUiTheme};

use crate::{ComboBox, ComboBoxItem};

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
    let mut overlays = OverlayLayer::new();
    let combo = ComboBox::<ThemeCase>::new("combo")
        .placeholder("Choose")
        .items([ComboBoxItem::new("One"), ComboBoxItem::new("Two")])
        .selected(Some(0))
        .width(180.0)
        .build(&theme, &mut overlays);
    col().padding(10.0).gap(8.0).child(combo)
}

#[test]
fn combobox_has_winui_geometry_across_light_dark_custom_accent_and_high_contrast() {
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
            (260.0, 100.0),
            Env::new(theme.mode.is_dark(), 1.0),
        );
        rt.frame(0.0);
        assert_size(rect(&rt, "combo-trigger"), 180.0, 32.0);
    }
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
    let mut overlays = OverlayLayer::new();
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
    winui_root(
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
fn combobox_header_uses_four_dip_bottom_margin() {
    fn view(_: &(), _: &mut Cx<()>) -> El {
        let theme = WinUiTheme::dark();
        let mut overlays = OverlayLayer::new();
        let control = ComboBox::<()>::new("combo")
            .header("Font")
            .items([ComboBoxItem::new("One")])
            .width(180.0)
            .build(&theme, &mut overlays);
        col().padding(10.0).child(control)
    }
    let mut rt = Runtime::new((), view, (240.0, 90.0), Env::new(true, 1.0));
    rt.frame(0.0);
    // `ComboBoxHeaderThemeMargin` is `0,0,0,4`: the header's own bottom
    // margin, so the trigger starts exactly 4 dips below the header text.
    let header = rect(&rt, "combo-header");
    let trigger = rect(&rt, "combo-trigger");
    let gap = trigger[1] - (header[1] + header[3]);
    assert!(
        (gap - 4.0).abs() < 0.01,
        "header bottom margin is exactly 4 dips, got {gap}"
    );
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
        let mut overlays = OverlayLayer::new();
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
            assert_eq!(slot[2], 38.0, "combo reserves a 38 px trailing glyph slot");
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
