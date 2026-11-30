# winui-rune

`winui-rune` is a cross-platform Windows 11 / WinUI 3 UI toolkit implemented in safe Rust on top of Anomaly's GPU-rendered [Rune](https://github.com/anomalyco/rune) framework. It recreates the Windows App SDK 1.8 design language with source-verified design tokens, crisp vector icons, accessible control builders, and Windows 11-style window chrome for Windows, macOS, and Linux applications.

Every crate in the workspace uses Rust edition 2024 and `#![forbid(unsafe_code)]`. Rune is pinned to revision `b21a08132521107137e3adfeb8d17886753c5d23` so rendering, platform, text, and accessibility behavior remain reproducible.

## Overview

- **WinUI 3 design system**: semantic colors, spacing, radii, metrics, typography, elevation, motion, and backdrop specifications derived from the Windows App SDK 1.8 contract.
- **Theme support**: Light, Dark, dynamic accent color, and all four Windows 11 High Contrast schemes: Aquatic, Desert, Dusk, and Night Sky.
- **Dynamic seven-shade accents**: base, three light, and three dark shades, with the measured Windows blue ramp, additional presets, and OKLab-based generation for custom accent colors.
- **Typography**: the complete WinUI type ramp with bundled OFL 1.1 variable fonts, Medeo Sans and Medeo Mono, plus an optional Segoe UI Variable font preference.
- **Icons**: 153 procedural vector Fluent icons using SVG-style view boxes, scaled strokes, fills, compound paths, and two-tone status badge geometry.
- **Controls and chrome**: a broad catalog of controlled-component builders spanning input, text, navigation, dialogs, collections, menus, layout, media, status, date/time, and window chrome.
- **Cross-platform materials**: deterministic Mica, Mica Alt, Acrylic, Acrylic Thin, and Solid backdrop treatments without depending on Windows App SDK binaries.
- **Verification tooling**: a gallery application with named scenes, deterministic headless PNG snapshots, element-tree dumps, and a workspace-wide unit test suite.

## Workspace architecture

| Path | Role |
| --- | --- |
| `crates/winui-tokens` | WinUI design tokens: 116 semantic color roles, High Contrast system palettes, seven-shade accent ramps, type ramp, spacing, radii, metrics, elevation, motion, and backdrop material specifications. |
| `crates/winui-icons` | Procedural vector icon catalog exposing `FluentIcon`, `IconSpec`, monochrome and two-tone shape builders, `badge_icon`, and `path_icon`. |
| `crates/winui-controls` | WinUI-style controlled-component builders, window chrome, overlay hosting, shared primitives, and the ten control-category modules. |
| `crates/winui-rune` | Public facade crate. Re-exports `rune`, `tokens`, `icons`, and `controls`; embeds Medeo Sans and Medeo Mono; provides the ergonomic `prelude` import surface. |
| `apps/winui-gallery` | Interactive gallery, settings host, visual smoke-test target, named snapshot scenes, and headless-render executable. |
| `reference/winui3-northstar` | Read-only native WinUI 3 reference application, XAML, specification notes, captures, and extracted token data. It is reference material, not a Cargo workspace member. |

Bundled font binaries and their license live in `assets/fonts/`:

- `MedeoSans[opsz,wght].ttf`
- `MedeoMono[wght].ttf`
- `OFL.txt`

Dependency direction inside the workspace:

```text
winui-tokens   -> rune
winui-icons    -> rune
winui-controls -> rune + winui-tokens + winui-icons
winui-rune     -> rune + winui-tokens + winui-icons + winui-controls
winui-gallery  -> winui-rune
```

Application code should normally depend on the `winui-rune` facade rather than depending on Rune directly. Inside this workspace, members can use the shared `winui-rune.workspace = true` dependency as the gallery does. When consuming these crates as path or git dependencies from another Cargo root, copy the root `Cargo.toml`'s `[patch.crates-io]` entries into that consumer root: Rune's pinned transitive forks are selected through workspace-level patches.

## Control catalog

Controls are owned, chainable builders. Application state owns values, selection, expansion, and open/closed state; callbacks report requested changes back to that state. Supporting item, configuration, state, and enum types are exported beside the controls in the same modules.

| Category | Implemented controls and chrome |
| --- | --- |
| Window Chrome | `TitleBar`, `WindowShell`, `window_backdrop`, `OverlayLayer`, `winui_root` |
| Basic Input | `Button`, `ToggleButton`, `RepeatButton`, `HyperlinkButton`, `SplitButton`, `ToggleSplitButton`, `DropDownButton`, `CheckBox`, `RadioButton`, `RadioButtons`, `ToggleSwitch`, `Slider`, `ComboBox`, `RatingControl`, `ColorPicker` |
| Text | `TextBlock`, `TextBox`, `PasswordBox`, `NumberBox`, `AutoSuggestBox`, `RichEditBox`, `RichTextBlock` |
| Navigation | `NavigationView`, `TabView`, `BreadcrumbBar`, `SelectorBar`, `Pivot`, `PipsPager` |
| Dialogs & Flyouts | `ContentDialog`, `Flyout`, `MenuFlyout`, `TeachingTip`, `Tooltip`, `Popup` |
| Status & Info | `InfoBar`, `InfoBadge`, `ProgressBar`, `ProgressRing`, `PersonPicture` |
| Collections | `ListView`, `ListBox`, `GridView`, `TreeView`, `FlipView`, `ItemsRepeater`, `ItemsView`, `DataGrid` |
| Date & Time | `CalendarView`, `CalendarDatePicker`, `DatePicker`, `TimePicker` |
| Menus & Toolbars | `MenuBar`, `CommandBar`, `CommandBarFlyout`, `AppBarButton`, `AppBarToggleButton`, `AppBarSeparator`, `SwipeControl` |
| Layout & Scrolling | `Expander`, `SettingsCard`, `SettingsExpander`, `SplitView`, `ScrollViewer`, `ScrollBar`, `Card`, `Border`, `StackPanel`, `RelativePanel`, `UniformGrid`, `VariableSizedWrapGrid`, `Viewbox` |
| Media & Icons | `AnimatedIcon`, `BitmapIcon`, `FontIcon`, `PathIcon`, `SymbolIcon`, `Image`, `MediaTransportControls`, `WebViewHost` |

The modules are available through `winui_rune::controls` and their category namespaces, for example `winui_rune::controls::basic_input::Button` or `winui_rune::controls::navigation::NavigationView`. The prelude exports those category namespaces directly as `basic_input`, `navigation`, and so on.

## Quick start

This minimal application uses the public facade, embeds the Medeo variable fonts, creates a dark Windows blue theme, and renders an accent `Button`:

```rust
use winui_rune::fonts::{MEDEO_FONTS, MEDEO_MONO_FAMILY, MEDEO_SANS_FAMILY};
use winui_rune::prelude::*;
use winui_rune::rune::{AppSpec, Cx, El, col, text};

#[derive(Default)]
struct State {
    clicks: usize,
}

fn view(state: &State, _cx: &mut Cx<State>) -> El {
    let theme = WinUiTheme::new(ThemeMode::Dark, AccentPalette::WINDOWS_BLUE);
    let typeface = WinUiType::medeo();

    let button = basic_input::Button::<State>::new("hello-button", "Click me")
        .variant(basic_input::ButtonVariant::Accent)
        .on_press(|s: &mut State| s.clicks += 1)
        .build(&theme);

    let content = col()
        .padding(24.0)
        .gap(12.0)
        .child(
            text(format!("Clicks: {}", state.clicks))
                .font(typeface.body)
                .color(theme.colors.text_primary),
        )
        .child(button);

    winui_root(&theme, content, OverlayLayer::new())
}

fn main() {
    let spec = AppSpec::<State> {
        fonts: MEDEO_FONTS,
        families: (MEDEO_SANS_FAMILY, MEDEO_MONO_FAMILY),
        ..AppSpec::new(
            "winui-rune quick start",
            (560.0, 360.0),
            State::default,
            view,
        )
    };
    winui_rune::rune::run(spec);
}
```

For a complete application shell, compose `TitleBar` and `WindowShell` from `winui_rune::prelude`, then place category controls in the shell body and transient surfaces in its `OverlayLayer`. The gallery in `apps/winui-gallery/src/shell.rs` is the canonical in-repository example.

## Running the gallery, tests, and headless snapshots

Build and launch the interactive gallery:

```bash
cargo run -p winui-gallery
```

Run the workspace test suite:

```bash
cargo test --workspace
```

The suite covers token extraction values, high-contrast behavior, dynamic accents, icon geometry, control geometry, callbacks, keyboard interaction, overlays, collection layout, date/time behavior, menus, media chrome, and window composition.

### Headless rendering

Create `tmp_renders/` first if it does not exist. Debug builds include Rune's headless tooling, so the gallery can render deterministic PNGs without opening a window:

```bash
cargo run -p winui-gallery -- --snap tmp_renders/gallery-dark.png --scene gallery --theme dark --scale 2
cargo run -p winui-gallery -- --snap tmp_renders/gallery-light.png --scene gallery --theme light --scale 2
```

Capture a named control-matrix scene:

```bash
cargo run -p winui-gallery -- --snap tmp_renders/basic-input.png --scene northstar-basic-input --theme dark --scale 2
cargo run -p winui-gallery -- --snap tmp_renders/text-inputs.png --scene northstar-text-inputs --theme light --scale 2
cargo run -p winui-gallery -- --snap tmp_renders/navigation-status.png --scene northstar-navigation-status --theme dark --scale 2
cargo run -p winui-gallery -- --snap tmp_renders/collections-layout.png --scene northstar-collections-layout --theme light --scale 2
```

Capture application scenes, including the two dedicated High Contrast gallery scenes:

```bash
cargo run -p winui-gallery -- --snap tmp_renders/high-contrast-aquatic.png --scene high-contrast-aquatic --theme dark --scale 2
cargo run -p winui-gallery -- --snap tmp_renders/high-contrast-night-sky.png --scene high-contrast-night-sky --theme dark --scale 2
cargo run -p winui-gallery -- --snap tmp_renders/settings.png --scene settings-page --theme dark --scale 2
cargo run -p winui-gallery -- --snap tmp_renders/icons.png --scene icons-catalog --theme light --scale 2
```

Dump the animated element and accessibility tree as JSON:

```bash
cargo run -p winui-gallery -- --tree tmp_renders/tree.json --scene gallery --theme dark --scale 2
```

Useful additional headless flags include `--crop KEY`, `--settle`, `--at SECONDS`, and `--size WxH`. The `--theme` flag selects Rune's system `dark` or `light` appearance; High Contrast is application theme state. Use the dedicated High Contrast scenes above or the gallery Settings page for those modes.

Available gallery scenes:

| Scene | Content |
| --- | --- |
| `gallery` | Default gallery home shell |
| `northstar-basic-input` | Basic input reference matrix |
| `northstar-text-inputs` | Text input reference matrix |
| `northstar-navigation-status` | Navigation and status reference matrix |
| `northstar-collections-layout` | Collections and layout reference matrix |
| `high-contrast-aquatic` | Basic input page in High Contrast Aquatic |
| `high-contrast-night-sky` | Status page in High Contrast Night Sky |
| `settings-page` | Theme, accent, backdrop, chrome, and font settings |
| `icons-catalog` | Fluent vector icon catalog and live design tokens |

## Third-party licenses and attribution

| Component | License | Attribution |
| --- | --- | --- |
| `winui-rune` workspace | MIT | Copyright (c) 2026 Coobyk. See [`LICENSE`](LICENSE). |
| [Rune](https://github.com/anomalyco/rune) | MIT | Copyright (c) 2026 Anomaly. Pinned here to `b21a08132521107137e3adfeb8d17886753c5d23`. |
| Microsoft [Fluent UI System Icons](https://github.com/microsoft/fluentui-system-icons) geometry | MIT | Copyright (c) 2020 Microsoft Corporation. The required notice is preserved in [`crates/winui-icons/NOTICE`](crates/winui-icons/NOTICE). |
| [Medeo Sans and Medeo Mono](https://github.com/DNFDEVS/medeo-font) | SIL Open Font License 1.1 | Medeo font software and upstream font notices. The complete license and copyright lines are bundled in [`assets/fonts/OFL.txt`](assets/fonts/OFL.txt). |

Windows, WinUI, Fluent, and Segoe are trademarks of Microsoft. This project is an independent Rust implementation of the WinUI visual language and does not include or redistribute Windows App SDK binaries.
