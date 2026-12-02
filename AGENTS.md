# WinUI Rune workspace

WinUI 3-inspired controls built on [Rune](https://github.com/anomalyco/rune), pinned to `dev` revision `b21a08132521107137e3adfeb8d17886753c5d23`.

This file is source-verified against that pinned Rune revision. Treat API notes here as the local contract; do not rely on current upstream documentation when it disagrees.

## Non-negotiable workspace rules

- **Never edit anything under `reference/`.** It is reference material owned outside this workspace.
- Do not commit or push unless the user explicitly asks; the orchestrating thread normally handles git operations.
- Save throwaway renders only under `tmp_renders/` (gitignored). Do not commit generated PNGs there.
- Keep `assets/fonts/` limited to the font files actually embedded plus `OFL.txt`.
- Rust crates use `#![forbid(unsafe_code)]`, edition 2024, resolver 3.

## Workspace layout

```text
Cargo.toml                  workspace, pinned Rune dependency, patches, build profiles
assets/fonts/               bundled Medeo fonts and OFL 1.1 license
crates/winui-tokens/        WinUI design tokens: spacing, radii, type sizes, hex colors
crates/winui-icons/         icon catalog: Lucide-backed FluentIcon enum + LucideIcon API
crates/winui-controls-core/ shared control primitives, chrome, state helpers, and overlay plumbing
crates/winui-controls-buttons/
                            Button, HyperlinkButton, ToggleButton, DropDownButton, SplitButton
crates/winui-controls-selection/
                            CheckBox, RadioButton, ToggleSwitch
crates/winui-controls-sliders/
                            Slider and RatingControl
crates/winui-controls-combo/
                            ComboBox
crates/winui-controls-text/ TextBlock/RichTextBlock and textual input controls
crates/winui-controls-rest/ collections, datetime, dialogs, layout, media, menus, navigation,
                            status, and ColorPicker controls
crates/winui-controls/      thin compatibility facade re-exporting all component control crates
crates/winui-rune/          public facade: re-exports rune + tokens/icons/controls + embedded fonts
apps/winui-gallery/         smoke-test gallery app and headless-render target
apps/ctl-buttons/           minimal headless-capable Buttons control-card app
apps/ctl-selection/         minimal headless-capable CheckBox/RadioButton/ToggleSwitch app
apps/ctl-sliders/           minimal headless-capable Slider/RatingControl app
apps/ctl-combo/             minimal headless-capable ComboBox app
apps/ctl-text/              minimal headless-capable text-input control-card app
tmp_renders/                local-only verification renders (gitignored)
```

Crate dependency direction:

```text
winui-tokens -> rune
winui-icons  -> (no dependencies yet)
winui-controls-core -> rune + winui-tokens + winui-icons
winui-controls-{buttons,selection,sliders,combo,text,rest} -> winui-controls-core
winui-controls -> facade re-exporting all winui-controls-* component crates
winui-rune   -> rune + winui-tokens + winui-icons + winui-controls
winui-gallery -> winui-rune
ctl-* apps   -> rune + winui-tokens + winui-icons + only their relevant control component crates
```

Application code should normally import through `winui-rune`, not depend on `rune` directly:

```rust
use winui_rune::rune::{AppSpec, Cx, El, col, row, el, spacer, text};
use winui_rune::{controls, icons, tokens};
```

The `apps/ctl-*` binaries are the intentional exception: they exist to exercise the component crates with minimal dependency graphs.

## Build and verification commands

Use the MSVC toolchain on Windows.

```bash
cargo check --workspace
cargo build -p winui-gallery
```

Run the app in a real window:

```bash
cargo run -p winui-gallery
```

Headless deterministic PNG render (the command used for Wave 1 verification):

```bash
mkdir -p tmp_renders
./target/debug/winui-gallery.exe --snap tmp_renders/gallery.png --theme dark --scale 2
```

Equivalent through Cargo:

```bash
cargo run -p winui-gallery -- --snap tmp_renders/gallery.png --theme dark --scale 2
```

Useful variants:

```bash
# Light theme
./target/debug/winui-gallery.exe --snap tmp_renders/gallery-light.png --theme light --scale 2

# Crop to a keyed element
./target/debug/winui-gallery.exe --snap tmp_renders/hero.png --theme dark --scale 2 --crop hero-card

# Dump the animated element tree
./target/debug/winui-gallery.exe --tree tmp_renders/tree.json --theme dark --scale 2

# Settle layout callbacks before capture
./target/debug/winui-gallery.exe --snap tmp_renders/settled.png --settle
```

Wave 1 verified results on this machine:

- `cargo check --workspace`: passes.
- `cargo build -p winui-gallery`: passes.
- `--snap tmp_renders/gallery.png --theme dark --scale 2`: passes, GPU init succeeded, PNG visually confirmed crisp text, correct dark card, accent button, sans and mono text.
- `--snap tmp_renders/hero.png --theme dark --scale 2 --crop hero-card`: passes.
- `--tree tmp_renders/tree.json --theme dark --scale 2`: passes and emits keyed element/accessibility JSON.

## Medeo fonts

Bundled files:

- `assets/fonts/MedeoSans[opsz,wght].ttf` — variable sans, family name verified as **Medeo Sans**
- `assets/fonts/MedeoMono[wght].ttf` — variable mono, family name verified as **Medeo Mono**
- `assets/fonts/OFL.txt` — SIL Open Font License 1.1

They are embedded by `winui-rune` with `include_bytes!` and exposed as:

```rust
use winui_rune::fonts;

fonts::MEDEO_FONTS;          // &'static [&'static [u8]]
fonts::MEDEO_SANS_FAMILY;    // "Medeo Sans"
fonts::MEDEO_MONO_FAMILY;    // "Medeo Mono"
```

Use them in `AppSpec` exactly as the gallery does:

```rust
let spec = AppSpec::<State> {
    fonts: fonts::MEDEO_FONTS,
    families: (fonts::MEDEO_SANS_FAMILY, fonts::MEDEO_MONO_FAMILY),
    ..AppSpec::new("WinUI 3 in Rune", (840.0, 560.0), State::default, view)
};
winui_rune::rune::run(spec);
```

Variable fonts are supported. `TextStyle::new(size, weight)` takes an `f32` weight such as `430.0` or `650.0`. Optical sizing is automatic by default (`OpticalSize::Auto`).

## Rune pinning and patch gotchas

The root `Cargo.toml` must keep **all** of these `[patch.crates-io]` entries at the same git URL and revision as `rune` itself:

- `winit`
- `sctk-adwaita`
- `parley_engine`
- `wgpu-hal`
- `naga`
- `accesskit_windows`
- `accesskit_macos`
- `accesskit_atspi_common`

Current pinned revision:

```toml
rune = { git = "https://github.com/anomalyco/rune", rev = "b21a08132521107137e3adfeb8d17886753c5d23" }
```

If Rune is upgraded, inspect its root `Cargo.toml` at the new revision and update every patch entry in lockstep. Missing patches can produce subtly wrong platform/GPU behavior even when compilation succeeds.

Build profiles copied from Rune:

```toml
[profile.dev]
debug = "line-tables-only"

[profile.dev.package."*"]
debug = false

[profile.test]
opt-level = 2

[profile.test.package."*"]
opt-level = 2
```

## Source-verified Rune cheat sheet

### Core imports

```rust
use winui_rune::rune::{
    App, AppSpec, Cx, El, Env, Runtime,
    Color, TextStyle, TextEdit, Spring, Transition,
    Shape, Path, FillRule, LineCap, Side, Align,
    col, row, el, spacer, text, rich, text_input,
    canvas, canvas_with, edit_access,
};
use winui_rune::rune::tok::{self, type_, Family};
use winui_rune::rune::tok::motion;
```

`rune` re-exports the public APIs of `rune-core`, `rune-motion`, `rune-text`, `rune-edit`, `rune-image`, and related crates. Applications should depend only on `rune` (here, through `winui-rune`).

### Element constructors and tree structure

```rust
el()                         // plain box, row direction internally
row()                        // horizontal flex container
col()                        // vertical flex container
spacer()                     // grow(1.0) box
text("hello")                // text element
rich(content, spans)         // styled byte ranges
text_input(&edit, style)     // editable text field bound to TextEdit
canvas(shape)                // paint a Shape
canvas_with(|size, scale| ...) // build Shape from laid-out size and device scale
```

Important chaining gotcha: at this revision `El::child` is:

```rust
pub fn child(&mut self, child: El) -> &mut Self
```

It is not a by-value builder. Multiple `.child(...)` calls chain because each returns `&mut El`, but by-value style builders such as `.radius(...)` cannot continue that same chain:

```rust
col().fill(card_bg).child(title).radius(12.0); // does not compile: child returns &mut El
```

Preferred pattern — put all by-value styling before children:

```rust
col()
    .padding(28.0)
    .gap(16.0)
    .radius(12.0)
    .fill(card_bg)
    .child(title)
    .child(body)
```

### Layout sizing and arrangement

Verified methods include:

```rust
.w(px) .h(px) .size(w, h)
.w_full() .h_full() .w_frac(f) .h_frac(f)
.w_fit() .h_fit()
.min_w(px) .max_w(px) .min_h(px) .max_h(px)
.aspect_ratio(ratio) .aspect_fit(ratio)
.padding(px) .px(px)             // horizontal padding
.gap(px) .gaps(row, column)
.grow(weight) .shrink()
.center() .center_y()
.absolute(left, top)
```

Use `el().grow(1.0)` or `spacer()` to push trailing content in a row.

### Paint, borders, shadows, gradients

```rust
.fill(color)
.radius(radius)
.corners([top_left, top_right, bottom_right, bottom_left])
.continuous_corners()
.border(width, color)
.border_sides([top, right, bottom, left], color)
.border_gradient(width, top_color, bottom_color)
.border_dash(dash, gap)
.border_dash_phase(phase)
.border_layout()
.shadow(y, blur, color)       // CSS blur radius; blur = 2σ
.box_shadow(Shadow { .. })    // full offset/spread/inset control
.gradient(top, bottom)        // vertical gradient over fill
.linear_gradient(angle, stops)
.radial_gradient(center, radius, stops)
.opacity(value)
.blur(sigma)
.clip_rounded(radius)
.clip_corners(radii)
.clip_soft(fade)
.clip_fade(left, top, right, bottom)
.shape(shape)
.shape_with(build)
```

`Color::WHITE`, `Color::BLACK`, `Color::TRANSPARENT`, and `.alpha(a)` are available. Hex parsing used by `winui-tokens` is:

```rust
use winui_rune::rune::color;
let c = color::hex("#4cc2ff").unwrap_or(Color::TRANSPARENT);
```

### Hover and pressed states

There is no `.pressed(...)` builder at this revision. The verified press APIs are:

```rust
.hover(color)         // overlay over fill while hovered
.press(color)         // overlay over fill while pressed
.hover_fill(color)    // replacement fill, like CSS :hover background-color
.press_fill(color)    // replacement fill, like CSS :active background-color
.hover_border(color)
.press_border(color)
.press_scale(scale)   // e.g. 0.97
.press_offset(x, y)
.hover_group()
```

For tactile WinUI buttons, prefer `.hover_fill(...)`, `.press_fill(...)`, `.press_scale(0.98)`, or a subtle `.press(Color::BLACK.alpha(...))` overlay.

### Focus, keyboard, and accessibility

```rust
.key("stable-key")
.focusable(true)
.focus_ring(width, offset, color)
.focus_ring_radius(radius)
.press_on_return()
.role("button")              // takes &'static str
.label("Accessible name")
.description("Help text")
.checked(bool)
.checked_mixed()
.disabled(bool)
.required(bool)
.expanded(open)
.a11y_hidden()               // no boolean argument
.labelled_by("other-key")
.described_by("other-key")
.controls("other-key")
.owns("other-key")
.shortcut_hint("Ctrl+Enter")
.on_a11y_action(...)
```

Useful keyboard/modal methods:

```rust
.default_button()
.modal(click_outside, dismiss_fn)
.modal_tx(click_outside, dismiss_fn)
.window_drag()
```

`AppSpec::on_key` handles keys unhandled by the focused control:

```rust
AppSpec::<State> {
    on_key: Some(|s, ev, tx| {
        // inspect ev; return true when consumed
        false
    }),
    ..AppSpec::new(title, size, init, view)
}
```

### Hit handling and press callbacks

```rust
.hit()                       // make the element hit-testable
.on_press(|s: &mut State| { ... })
.on_press_tx(|s: &mut State, tx: &mut Tx| { ... })
.press_on_down()
.cursor(Cursor::Pointer)     // Cursor enum is re-exported
```

The closure passed to `.on_press` is `Fn`, not `FnMut`; store state in `S`.

### Text and typography

```rust
text("Hello")
    .font(TextStyle::new(14.0, 400.0))
    .color(color)
    .wrap()
    .align(Align::Center)
```

`TextStyle` fields and builders verified at this revision:

```rust
TextStyle::new(size, weight)   // size and weight are f32
    .mono()                    // Family::Mono
    .family(Family::Sans)      // Sans, Mono, SystemMono, Named("...")
    .lh(line_height)
    .tracking(points)
    .variations("'opsz' 14, 'wght' 500")
    .features("'tnum' 1, 'ss01' 1")
    .optical_size(points)
    .italic()
```

Token presets in `type_` (note that `TITLE` is small by design):

```rust
type_::BODY          // 13.0 / 400
type_::LABEL         // 12.0 / 500
type_::SECTION       // 11.5 / 600
type_::TITLE         // 13.0 / 600
type_::MONO_CAPTION  // 12.0 / 500, use .mono() for mono family
```

The gallery intentionally uses explicit `TextStyle::new(...)` values for larger WinUI display sizes rather than `type_::TITLE`.

### Text input and TextEdit

State:

```rust
struct State {
    field: TextEdit,
}

impl Default for State {
    fn default() -> Self {
        Self { field: TextEdit::new("") }
    }
}
```

View:

```rust
text_input(&s.field, TextStyle::new(14.0, 400.0))
    .single_line()
    .placeholder("Search", placeholder_color)
    .caret(caret_color, selection_color)
    .on_edit(edit_access(|s: &mut State| &mut s.field))
    .on_submit(|s: &mut State, tx: &mut Tx| { ... })
```

Verified input modifiers/callbacks:

```rust
.single_line()
.placeholder(text, color)
.placeholder_font(style)
.caret(caret_color, selection_color)
.selection_color(color)
.on_edit(edit_access(...))
.on_submit(...)
.on_input_change(...)
.on_input_selection(...)
.on_input_key(...)
.input_mode(InputMode::Text)  // Email, Url, Search, Numeric, Decimal, Tel, None
.autofill(Autofill::Username) // Email, CurrentPassword, NewPassword, OneTimeCode, etc.
.secure()
.revealed(bool)
.read_only(bool)
.spellcheck(bool)             // where platform support exists
```

`TextEdit::new(text)` starts with caret at the end. `TextEdit::default()` is empty. `TextEdit` owns undo/selection/IME state; views clone a snapshot each frame and edits are routed back through `.on_edit`.

### Motion and transitions

`Spring`:

```rust
Spring::new(duration_seconds, bounce) // bounce in (-1, 1); 0 is critically damped
Spring::SMOOTH
Spring::SNAPPY
Spring::BOUNCY
motion::SNAPPY
```

Element motion:

```rust
.motion(Spring::SNAPPY)
.lead(lead_spring, trail_spring)
.animate_layout()
.instant_changes()
.animated_changes()
.matched("shared-id")
.matched_motion(anim)
.offset(x, y)
.scale(k)
.rotate(radians)
.opacity_motion(anim)
.offset_motion(anim)
.scale_motion(anim)
```

`Transition` constructors/builders verified:

```rust
Transition::opacity()
Transition::scale(0.96)
Transition::scale_anchor(0.96, anchor)
Transition::offset(x, y)
Transition::move_edge(edge)
    .combined(other)
    .fade_last(fraction)
    .allow_small_scale()
```

Attach with:

```rust
.transition(Transition::opacity().combined(Transition::scale(0.98)))
.child_exit(Transition::opacity())
```

### Anchored/popup positioning

```rust
.anchored("anchor-key", Side::Bottom, Align::Start, gap)
.anchored_fit("anchor-key", Side::Bottom, Align::Start, gap)
.anchored_unscaled()
.anchored_round()
.anchored_in("boundary-key")
.above("anchor-key", gutter)
```

`Side` variants are `Top`, `Bottom`, `Left`, `Right`. `Align` variants are `Start`, `Center`, `End`.

### Backdrop blur and system materials

```rust
.backdrop_blur(sigma)
.system_material(SystemMaterial::Glass)
.system_material(SystemMaterial::Popover)
.system_material(SystemMaterial::Sidebar)
.system_material_with(material, MaterialParams::new().saturation(1.6))
```

`.backdrop_blur` blurs Rune content already drawn behind the element in the same window and works cross-platform. `.system_material` is behind-window/platform material. At this pinned revision the WinRT Acrylic implementation is behind Rune's non-default `windows-system-material` cargo feature; without that feature Windows elements fall back to their fill. A translucent `.fill(...)` acts as the material tint; an opaque fill wins and can suppress the material request. Do not treat system material itself as a substitute for a fallback fill.

### Vector drawing, paths, and SVG path data

Use `Shape` with `canvas(shape)` or `.shape(shape)`:

```rust
use winui_rune::rune::{canvas, Shape, Path, FillRule, LineCap, Color};

let check = Shape::new()
    .stroke_svg("M4 12 L10 18 L20 6", 2.0, LineCap::Round, Color::WHITE);

let element = canvas(check).size(24.0, 24.0);
```

Verified `Shape` methods:

```rust
Shape::new()
.stroke(points, width, color)
.stroke_with(points, closed, width, cap, color)
.line(a, b, width, cap, color)
.fill(points, color)
.triangles(points, colors)
.rect([x, y, w, h], color)
.rounded_rect([x, y, w, h], radius, color)
.rounded_rect_corners([x, y, w, h], radii, color)
.stroke_path(&path, width, cap, color)
.fill_path(&path, color)
.fill_path_with(&path, FillRule::EvenOdd, color)
.fill_area(&area, color)
.fill_svg("M0 0 H40 V40 H0 Z", color)
.fill_svg_with(d, FillRule::NonZero, color)
.stroke_svg(d, width, cap, color)
.view_box(width, height)
```

`view_box` treats shape coordinates as spanning the given width/height and stretches them to the element's laid-out size; stroke widths remain in points.

For size-dependent drawing use:

```rust
canvas_with(|size, scale| {
    Shape::new().rect([0.0, 0.0, size[0], 1.0], color)
})
```

### Colors and themes

Rune's semantic theme helper:

```rust
let dark = cx.system_dark();
let t = tok::theme(dark);

t.bg t.card t.card_border t.text t.text_secondary t.separator
t.control_track t.control_off t.indicator t.knob
t.hover t.press t.shadow t.shadow_soft t.edge t.knob_shadow
```

These are generic Rune tokens, not final WinUI tokens. Prefer `winui-tokens` for WinUI-specific accent, control strokes, radii, spacing, and typography. The two systems can be combined while the control library matures.

### AppSpec, scenes, fonts, and app startup

`AppSpec` fields verified at this revision:

```rust
pub struct AppSpec<S> {
    pub title: &'static str,
    pub size: (f32, f32),
    pub min_size: Option<(f32, f32)>,
    pub init: fn() -> S,
    pub view: fn(&S, &mut Cx<S>) -> El,
    pub scenes: &'static [(&'static str, fn(&mut S))],
    pub fonts: &'static [&'static [u8]],
    pub families: (&'static str, &'static str),
    pub setup: Option<fn(&mut S, Waker)>,
    pub poll: Option<fn(&mut S, f64, &mut Tx) -> bool>,
    pub on_key: Option<fn(&mut S, &KeyEvent, &mut Tx) -> bool>,
}
```

Construct with `..AppSpec::new(...)`, because adding fields to public literals is a breaking change upstream warns about:

```rust
let spec = AppSpec::<State> {
    min_size: Some((560.0, 400.0)),
    scenes: &[("populated", |s| s.activations = 3)],
    fonts: fonts::MEDEO_FONTS,
    families: (fonts::MEDEO_SANS_FAMILY, fonts::MEDEO_MONO_FAMILY),
    ..AppSpec::new("WinUI 3 in Rune", (840.0, 560.0), State::default, view)
};
winui_rune::rune::run(spec);
```

Snapshot a scene headlessly:

```bash
./target/debug/winui-gallery.exe --snap tmp_renders/scene.png --scene populated
```

### Chrome and window customization

`Chrome` controls the native frame, primarily on macOS:

```rust
Chrome {
    full_size_content: true,
    traffic_lights: Some((20.0, 20.0)),
    drag_regions: true,
}
```

`winui_rune::rune::run(spec)` is the simple entry point. To customize chrome use `App::new(spec)`:

```rust
use winui_rune::rune::{App, Chrome, Titlebar};

App::new(spec)
    .titlebar(Titlebar::new(36.0))
    .chrome(Chrome { full_size_content: true, traffic_lights: None, drag_regions: true })
    .run();
```

Mark the custom titlebar band `.window_drag()` in the view. `Chrome::DEFAULT` is `full_size_content: true`, `traffic_lights: None`, `drag_regions: false`.

### Headless CLI tooling

Verified flags at this revision include:

```text
--snap out.png        render offscreen (no window)
--scene NAME          start from named scene
--crop KEY            crop --snap to keyed element
--at SECONDS          virtual capture time
--settle              settle layout callbacks before capture
--size WxH            viewport in points
--scale N             device scale, default 2
--theme dark|light    system appearance
--font-smoothing MODE font rasterization/placement mode
--script FILE.json    timestamped input script
--frames N --fps 60 --start S --out DIR
                      dump frame sequence
--video out.mp4       stream frames through ffmpeg
--tree out.json       element tree with animated values
--tree-at T1,T2       extra tree snapshots in one run
--trace out.jsonl     per-frame rect/opacity trace
--chrome              model/check macOS traffic-light overlap
--list-windows        list windows in multi-window apps
```

Debug builds always include this tooling. Release builds include process-command-line tooling only when Rune's non-default `tooling` cargo feature is enabled; otherwise every flag is passed through as an app argument.

Basic script file shape:

```json
[
  { "t": 0.0, "type": "mark", "name": "start" },
  { "t": 0.2, "type": "tap", "x": 320.0, "y": 420.0 },
  { "t": 0.5, "type": "mark", "name": "after-tap" }
]
```

Scripts support move/down/up/tap/drag, keys, paste, IME events, focus changes, marks, and other host events. Capture at a mark with `--at mark:after-tap` (or `mark:name+0.5`).

### Programmatic headless Runtime tests

For logic/layout tests without opening a window:

```rust
use winui_rune::rune::{Env, Runtime};

let mut rt = Runtime::new(
    State::default(),
    view,
    (840.0, 560.0),
    Env::new(true, 2.0), // system_dark, scale
);

rt.frame(0.0);
let origin = rt.find("activate");                  // Option<(x, y)>
let presented = rt.presented("hero-card");          // Option<([x, y, w, h], opacity)>
rt.pointer_down(420.0, 500.0);
rt.pointer_up(420.0, 500.0);
rt.frame(1.0 / 60.0);
```

Useful verified methods:

```rust
rt.frame(dt)
rt.find(key)
rt.presented(key)
rt.presented_pose(key)
rt.presented_focus_key()
rt.pointer_down(x, y)
rt.pointer_up(x, y)
rt.key(key_event)
rt.key_up(key_event)
rt.invalidate()
rt.settle_all()
rt.wake_deadline()
```

`Runtime::new` uses Rune's default embedded fonts, not `AppSpec::fonts`. For custom-font programmatic text tests use `Runtime::with_text` with a caller-built `TextSystem`; for normal visual verification prefer the app binary's `--snap` path because it exercises `AppSpec` font loading, GPU setup, text shaping, and the real compositor together.

## Current implementation notes

- `winui-icons` embeds ISC-licensed Lucide path data (`src/lucide.rs`, generated from `lucide-static` 1.79.0; license in `LUCIDE-LICENSE.txt`). `FluentIcon` keeps WinUI naming: ~136 variants delegate to `LucideIcon` via `FluentIcon::lucide()`/`spec()`; 17 stay bespoke (filled carets, solid status badges, `Pinned`, `StarHalf`, `HeartFill`, `StarFill`). `IconSpec` exposes `shape`/`el`/`shape_two_tone`/`el_two_tone` builders; `LucideIcon` exposes `spec`/`shape`/`el`/`path_data`. Lucide strokes are nominal width 2 on a 24x24 view box, `LineCap::Round` (rounds joints too).
- `winui-controls` currently provides `icon_glyph`, `primary_button`, and `subtle_badge` as smoke-test-quality building blocks.
- `winui-gallery` proves workspace compilation, Medeo font loading, variable-weight sans rendering, mono rendering, acrylic-like dark card styling, accent button rendering, and headless GPU snapshot output.
- The first binary build takes longer because Rune/wgpu/naga compile from source; incremental checks afterwards are fast in this workspace.
