//! WinUI 3 `IconElement` implementations: vector symbol icons, font glyphs, SVG path icons,
//! bitmap icons, and animated two-state icons.

use rune::tok::Family;
use rune::{Color, Curve, Easing, El, Image as RuneImage, Pixels, SurfaceFit, TextStyle, el, text};
use winui_icons::FluentIcon;
use winui_tokens::WinUiTheme;

use winui_controls_core::IconSource;

fn finite_or(value: f32, fallback: f32) -> f32 {
    if value.is_finite() { value } else { fallback }
}

fn positive_or(value: f32, fallback: f32) -> f32 {
    if value.is_finite() && value > 0.0 {
        value
    } else {
        fallback
    }
}

fn apply_key(mut element: El, key: &Option<String>) -> El {
    if let Some(key) = key {
        element = element.key(key.clone());
    }
    element
}

fn icon_fade() -> Curve {
    // WinUI's ControlFastAnimationDuration (167 ms) with fast-out/slow-in cubic-bezier(0,0,0,1).
    Curve::tween(0.167, Easing::cubic(0.0, 0.0, 0.0, 1.0))
}

/// WinUI `SymbolIcon`: a vector-backed Fluent symbol, normally 16 x 16 effective pixels.
///
/// The default foreground is the theme's primary text color. Use [`SymbolIcon::two_tone`] for
/// status-badge geometry whose catalog specification contains a separate opaque inner glyph.
pub struct SymbolIcon {
    icon: FluentIcon,
    size: f32,
    color: Option<Color>,
    two_tone: Option<(Color, Color)>,
    key: Option<String>,
}

impl SymbolIcon {
    pub fn new(icon: FluentIcon) -> Self {
        Self {
            icon,
            size: 16.0,
            color: None,
            two_tone: None,
            key: None,
        }
    }

    pub fn size(mut self, size: f32) -> Self {
        self.size = size;
        self
    }

    pub fn color(mut self, color: Color) -> Self {
        self.color = Some(color);
        self.two_tone = None;
        self
    }

    pub fn two_tone(mut self, primary: Color, inner: Color) -> Self {
        self.two_tone = Some((primary, inner));
        self.color = None;
        self
    }

    pub fn key(mut self, key: impl Into<String>) -> Self {
        self.key = Some(key.into());
        self
    }

    pub fn build(self, theme: &WinUiTheme) -> El {
        let size = finite_or(self.size, 16.0).max(0.0);
        let element = if let Some((primary, inner)) = self.two_tone {
            self.icon.el_two_tone(size, primary, inner)
        } else {
            self.icon
                .el(size, self.color.unwrap_or(theme.colors.text_primary))
        };
        apply_key(element, &self.key)
    }
}

/// WinUI `FontIcon`: a glyph or short string rendered at an explicit size, weight, family,
/// and color. This is the escape hatch for icon fonts, private-use-area glyphs, and product
/// glyphs that are not in the vector catalog.
pub struct FontIcon {
    glyph: String,
    size: f32,
    weight: f32,
    color: Option<Color>,
    family: Family,
    key: Option<String>,
    label: Option<String>,
}

impl FontIcon {
    pub fn new(glyph: impl Into<String>) -> Self {
        Self {
            glyph: glyph.into(),
            size: 16.0,
            weight: 400.0,
            color: None,
            family: Family::Sans,
            key: None,
            label: None,
        }
    }

    pub fn size(mut self, size: f32) -> Self {
        self.size = size;
        self
    }

    pub fn weight(mut self, weight: f32) -> Self {
        self.weight = weight;
        self
    }

    pub fn color(mut self, color: Color) -> Self {
        self.color = Some(color);
        self
    }

    pub fn family(mut self, family: Family) -> Self {
        self.family = family;
        self
    }

    pub fn key(mut self, key: impl Into<String>) -> Self {
        self.key = Some(key.into());
        self
    }

    /// Gives the glyph its own accessibility name. Without a label it is treated as decorative,
    /// matching how icon fonts are normally consumed inside labelled WinUI buttons.
    pub fn label(mut self, label: impl Into<String>) -> Self {
        self.label = Some(label.into());
        self
    }

    pub fn build(self, theme: &WinUiTheme) -> El {
        let size = positive_or(self.size, 16.0);
        let weight = positive_or(self.weight, 400.0);
        let mut element = text(self.glyph)
            .font(
                TextStyle::new(size, weight)
                    .family(self.family)
                    .lh(size * 1.25),
            )
            .color(self.color.unwrap_or(theme.colors.text_primary));
        element = if let Some(label) = self.label {
            element.role("image").label(label)
        } else {
            element.a11y_hidden()
        };
        apply_key(element, &self.key)
    }
}

/// WinUI `PathIcon`: vector content supplied as SVG path data in a square view box.
///
/// `filled = false` uses a round-capped one-view-box-unit stroke scaled by
/// [`winui_icons::path_icon`]; `filled = true` fills the contour.
pub struct PathIcon {
    d: String,
    view_box: f32,
    size: f32,
    color: Option<Color>,
    filled: bool,
    key: Option<String>,
}

impl PathIcon {
    pub fn new(d: impl Into<String>, view_box: f32) -> Self {
        Self {
            d: d.into(),
            view_box,
            size: 16.0,
            color: None,
            filled: true,
            key: None,
        }
    }

    pub fn size(mut self, size: f32) -> Self {
        self.size = size;
        self
    }

    pub fn color(mut self, color: Color) -> Self {
        self.color = Some(color);
        self
    }

    pub fn filled(mut self, filled: bool) -> Self {
        self.filled = filled;
        self
    }

    pub fn stroked(self) -> Self {
        self.filled(false)
    }

    pub fn key(mut self, key: impl Into<String>) -> Self {
        self.key = Some(key.into());
        self
    }

    pub fn build(self, theme: &WinUiTheme) -> El {
        let element = winui_icons::path_icon(
            &self.d,
            self.view_box,
            finite_or(self.size, 16.0).max(0.0),
            self.color.unwrap_or(theme.colors.text_primary),
            self.filled,
        );
        apply_key(element, &self.key)
    }
}

/// Bitmap input accepted by [`BitmapIcon`].
///
/// [`RuneImage`] handles decode asynchronously in Rune's image cache; [`Pixels`] can also be
/// updated directly by a streaming producer. Handles are cloned cheaply.
#[derive(Clone)]
pub enum BitmapIconSource {
    Image(RuneImage),
    Pixels(Pixels),
}

impl BitmapIconSource {
    fn pixels(&self) -> Pixels {
        match self {
            Self::Image(image) => image.pixels().clone(),
            Self::Pixels(pixels) => pixels.clone(),
        }
    }

    fn is_ready(&self) -> bool {
        match self {
            Self::Image(image) => image.is_ready() && image.error().is_none(),
            Self::Pixels(pixels) => {
                let (w, h) = pixels.size();
                w > 0 && h > 0
            }
        }
    }
}

impl From<RuneImage> for BitmapIconSource {
    fn from(image: RuneImage) -> Self {
        Self::Image(image)
    }
}

impl From<Pixels> for BitmapIconSource {
    fn from(pixels: Pixels) -> Self {
        Self::Pixels(pixels)
    }
}

/// WinUI `BitmapIcon`: a rounded image-icon slot with optional badge fill and template tint.
///
/// The bitmap keeps its aspect ratio with uniform fit. `monochrome`/`tint` uses Rune's alpha-mask
/// tinting so monochrome source assets can participate in WinUI light, dark, accent, and
/// high-contrast palettes.
pub struct BitmapIcon {
    source: Option<BitmapIconSource>,
    size: f32,
    corner_radius: Option<f32>,
    tint: Option<Color>,
    badge_fill: Option<Color>,
    padding: f32,
    placeholder: bool,
    key: Option<String>,
    label: Option<String>,
}

impl BitmapIcon {
    pub fn new(source: impl Into<BitmapIconSource>) -> Self {
        Self {
            source: Some(source.into()),
            size: 16.0,
            corner_radius: None,
            tint: None,
            badge_fill: None,
            padding: 0.0,
            placeholder: true,
            key: None,
            label: None,
        }
    }

    /// Creates an empty image-icon slot. This is useful while a bitmap is selected or decoded.
    pub fn empty() -> Self {
        Self {
            source: None,
            size: 16.0,
            corner_radius: None,
            tint: None,
            badge_fill: None,
            padding: 0.0,
            placeholder: true,
            key: None,
            label: None,
        }
    }

    pub fn size(mut self, size: f32) -> Self {
        self.size = size;
        self
    }

    pub fn corner_radius(mut self, radius: f32) -> Self {
        self.corner_radius = Some(radius);
        self
    }

    pub fn monochrome(mut self, color: Color) -> Self {
        self.tint = Some(color);
        self
    }

    pub fn tint(self, color: Color) -> Self {
        self.monochrome(color)
    }

    /// Paints a circular badge behind the bitmap unless an explicit corner radius overrides it.
    pub fn badge(mut self, fill: Color) -> Self {
        self.badge_fill = Some(fill);
        self
    }

    pub fn padding(mut self, padding: f32) -> Self {
        self.padding = padding.max(0.0);
        self
    }

    pub fn placeholder(mut self, placeholder: bool) -> Self {
        self.placeholder = placeholder;
        self
    }

    pub fn key(mut self, key: impl Into<String>) -> Self {
        self.key = Some(key.into());
        self
    }

    pub fn label(mut self, label: impl Into<String>) -> Self {
        self.label = Some(label.into());
        self
    }

    pub fn build(self, theme: &WinUiTheme) -> El {
        let size = finite_or(self.size, 16.0).max(0.0);
        let radius = self
            .corner_radius
            .unwrap_or(if self.badge_fill.is_some() {
                size * 0.5
            } else {
                4.0
            })
            .clamp(0.0, size * 0.5);
        let mut root = el()
            .size(size, size)
            .radius(radius)
            .clip_rounded(radius)
            .role("image")
            .label(self.label.clone().unwrap_or_else(|| "Bitmap icon".into()));
        if let Some(fill) = self.badge_fill {
            root = root.fill(fill);
        }

        let padding = self.padding.clamp(0.0, size * 0.5);
        let content = size - padding * 2.0;
        let ready = self.source.as_ref().is_some_and(BitmapIconSource::is_ready);
        if ready && content > 0.0 {
            let source = self.source.expect("ready implies a source");
            let mut bitmap = el()
                .pin(Some(padding), Some(padding), Some(padding), Some(padding))
                .pixels_fit(&source.pixels(), SurfaceFit::Fit);
            if let Some(tint) = self.tint {
                bitmap = bitmap.pixels_tint(tint);
            }
            root = root.child(bitmap.a11y_hidden());
        } else if self.placeholder && content > 0.0 {
            root = root
                .fill(self.badge_fill.unwrap_or(theme.colors.card_bg_secondary))
                .child(
                    el().pin(Some(padding), Some(padding), Some(padding), Some(padding))
                        .center()
                        .child(FluentIcon::Photo.el(
                            (content * 0.58).clamp(8.0, content),
                            self.tint.unwrap_or(theme.colors.text_tertiary),
                        )),
                );
        }

        apply_key(root, &self.key)
    }
}

/// Binary visual state for [`AnimatedIcon`].
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum AnimatedIconState {
    #[default]
    Normal,
    Active,
}

/// WinUI `AnimatedIcon`-style two-state icon.
///
/// Rune does not ship Windows' proprietary Lottie/animated-VisualState assets, so this control
/// implements the same visual contract with the primitives available cross-platform: both icon
/// states stay in the tree and retargetable 167 ms opacity, scale, and rotation animations carry
/// one into the other. Typical pairs are Search/Back, ChevronDown/ChevronUp, and Play/Pause.
pub struct AnimatedIcon {
    normal: IconSource,
    active: IconSource,
    state: AnimatedIconState,
    size: f32,
    color: Option<Color>,
    active_color: Option<Color>,
    rotation: f32,
    outgoing_scale: f32,
    crossfade: bool,
    key: Option<String>,
}

impl AnimatedIcon {
    pub fn new(normal: IconSource, active: IconSource) -> Self {
        Self {
            normal,
            active,
            state: AnimatedIconState::Normal,
            size: 16.0,
            color: None,
            active_color: None,
            rotation: 0.0,
            outgoing_scale: 0.82,
            crossfade: true,
            key: None,
        }
    }

    pub fn state(mut self, state: AnimatedIconState) -> Self {
        self.state = state;
        self
    }

    pub fn active(mut self, active: bool) -> Self {
        self.state = if active {
            AnimatedIconState::Active
        } else {
            AnimatedIconState::Normal
        };
        self
    }

    pub fn size(mut self, size: f32) -> Self {
        self.size = size;
        self
    }

    pub fn color(mut self, color: Color) -> Self {
        self.color = Some(color);
        self
    }

    pub fn active_color(mut self, color: Color) -> Self {
        self.active_color = Some(color);
        self
    }

    /// Rotation applied to the active icon while it enters, in radians.
    pub fn rotation(mut self, radians: f32) -> Self {
        self.rotation = if radians.is_finite() { radians } else { 0.0 };
        self
    }

    pub fn rotation_degrees(self, degrees: f32) -> Self {
        self.rotation(degrees.to_radians())
    }

    pub fn outgoing_scale(mut self, scale: f32) -> Self {
        self.outgoing_scale = if scale.is_finite() && scale >= 0.0 {
            scale
        } else {
            1.0
        };
        self
    }

    pub fn crossfade(mut self, crossfade: bool) -> Self {
        self.crossfade = crossfade;
        self
    }

    pub fn key(mut self, key: impl Into<String>) -> Self {
        self.key = Some(key.into());
        self
    }

    pub fn build(self, theme: &WinUiTheme) -> El {
        let size = finite_or(self.size, 16.0).max(0.0);
        let active = self.state == AnimatedIconState::Active;
        let normal_color = self.color.unwrap_or(theme.colors.text_primary);
        let active_color = self.active_color.unwrap_or(normal_color);
        let motion = if self.crossfade {
            icon_fade()
        } else {
            Curve::tween(0.0, Easing::Linear)
        };

        let normal_layer = el()
            .pin(Some(0.0), Some(0.0), Some(0.0), Some(0.0))
            .center()
            .opacity(if active { 0.0 } else { 1.0 })
            .opacity_motion(motion)
            .scale(if active { self.outgoing_scale } else { 1.0 })
            .scale_motion(motion)
            .child(self.normal.el(size, normal_color).a11y_hidden());
        let active_layer = el()
            .pin(Some(0.0), Some(0.0), Some(0.0), Some(0.0))
            .center()
            .opacity(if active { 1.0 } else { 0.0 })
            .opacity_motion(motion)
            .scale(if active { 1.0 } else { self.outgoing_scale })
            .scale_motion(motion)
            .rotate(if active { self.rotation } else { 0.0 })
            .rotate_motion(motion)
            .child(self.active.el(size, active_color).a11y_hidden());

        let root = el()
            .size(size, size)
            .role("image")
            .children([normal_layer, active_layer])
            .a11y_hidden();
        apply_key(root, &self.key)
    }
}
