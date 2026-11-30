//! WinUI 3 image container with stretch modes, rounded clipping, placeholder fallback, and
//! optional caption overlay.

use rune::{Align, El, Image as RuneImage, ImageFilter, Pixels, SurfaceFit, el, text};
use winui_icons::FluentIcon;
use winui_tokens::{WinUiTheme, WinUiType};

fn finite_positive(value: f32) -> Option<f32> {
    (value.is_finite() && value > 0.0).then_some(value)
}

/// WinUI `ImageStretch` values.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum ImageStretch {
    /// Draw at one source texel per device pixel, centered, without scaling.
    None,
    /// Stretch both axes independently to exactly fill the frame.
    Fill,
    /// Scale uniformly until the whole image fits inside the frame (letterbox).
    #[default]
    Uniform,
    /// Scale uniformly until the frame is covered, cropping overflow.
    UniformToFill,
}

/// Image input accepted by the WinUI [`Image`] container.
///
/// `Image` is Rune's asynchronously decoded, content-addressed image handle. `Pixels` is a
/// directly replaceable streaming bitmap. `WebUrl` uses Rune's display-only web-image path in
/// browser builds; on native/headless targets no bitmap is ready, so the container stays
/// chromeless unless placeholder chrome or a frame is explicitly enabled.
#[derive(Clone)]
pub enum ImageSource {
    /// No image source. Like XAML `Image`, this is chromeless unless placeholder chrome is
    /// explicitly enabled.
    None,
    Image(RuneImage),
    Pixels(Pixels),
    WebUrl(String),
}

impl ImageSource {
    fn pixels(&self) -> Option<Pixels> {
        match self {
            Self::Image(image) => Some(image.pixels().clone()),
            Self::Pixels(pixels) => Some(pixels.clone()),
            Self::None | Self::WebUrl(_) => None,
        }
    }

    fn web_url(&self) -> Option<&str> {
        match self {
            Self::WebUrl(url) => Some(url),
            Self::None | Self::Image(_) | Self::Pixels(_) => None,
        }
    }

    fn ready_for_chrome(&self) -> bool {
        match self {
            Self::None => false,
            Self::Image(image) => image.is_ready() && image.error().is_none(),
            Self::Pixels(pixels) => {
                let (w, h) = pixels.size();
                w > 0 && h > 0
            }
            // The browser owns the network/decoding lifetime for display-only web images.
            Self::WebUrl(_) => cfg!(target_arch = "wasm32"),
        }
    }
}

impl From<RuneImage> for ImageSource {
    fn from(image: RuneImage) -> Self {
        Self::Image(image)
    }
}

impl From<Pixels> for ImageSource {
    fn from(pixels: Pixels) -> Self {
        Self::Pixels(pixels)
    }
}

/// WinUI 3 `Image` container.
///
/// The control itself is chromeless by default, like XAML `Image`. `show_placeholder(true)` (or
/// the backwards-compatible `placeholder(true)`) keeps a themed fallback visible while no bitmap
/// is ready; `frame(true)` opts into a persistent card frame. If neither dimension is supplied
/// the gallery-friendly default is 320 x 180 effective pixels; explicit `.width`, `.height`,
/// `.size`, and `.aspect_ratio` override that geometry.
pub struct Image {
    key: String,
    source: Option<ImageSource>,
    stretch: ImageStretch,
    width: Option<f32>,
    height: Option<f32>,
    aspect: Option<f32>,
    corner_radius: f32,
    placeholder: bool,
    frame: bool,
    caption: Option<String>,
    label: Option<String>,
    filter: ImageFilter,
    anchor: (Align, Align),
}

impl Image {
    pub fn new(key: impl Into<String>) -> Self {
        Self {
            key: key.into(),
            source: None,
            stretch: ImageStretch::Uniform,
            width: None,
            height: None,
            aspect: None,
            corner_radius: 0.0,
            placeholder: false,
            frame: false,
            caption: None,
            label: None,
            filter: ImageFilter::Linear,
            anchor: (Align::Center, Align::Center),
        }
    }

    pub fn source(mut self, source: impl Into<ImageSource>) -> Self {
        self.source = Some(source.into());
        self
    }

    pub fn pixels(self, pixels: Pixels) -> Self {
        self.source(ImageSource::Pixels(pixels))
    }

    pub fn image(self, image: RuneImage) -> Self {
        self.source(ImageSource::Image(image))
    }

    pub fn web_url(self, url: impl Into<String>) -> Self {
        self.source(ImageSource::WebUrl(url.into()))
    }

    pub fn stretch(mut self, stretch: ImageStretch) -> Self {
        self.stretch = stretch;
        self
    }

    pub fn width(mut self, width: f32) -> Self {
        self.width = Some(width);
        self
    }

    pub fn height(mut self, height: f32) -> Self {
        self.height = Some(height);
        self
    }

    pub fn size(mut self, width: f32, height: f32) -> Self {
        self.width = Some(width);
        self.height = Some(height);
        self
    }

    pub fn aspect_ratio(mut self, ratio: f32) -> Self {
        self.aspect = Some(ratio);
        self
    }

    pub fn corner_radius(mut self, radius: f32) -> Self {
        self.corner_radius = if radius.is_finite() {
            radius.max(0.0)
        } else {
            0.0
        };
        self
    }

    pub fn placeholder(mut self, placeholder: bool) -> Self {
        self.placeholder = placeholder;
        self
    }

    /// Explicitly opts into (or out of) the themed placeholder fallback while no bitmap is ready.
    pub fn show_placeholder(self, show: bool) -> Self {
        self.placeholder(show)
    }

    pub fn frame(mut self, frame: bool) -> Self {
        self.frame = frame;
        self
    }

    pub fn caption(mut self, caption: impl Into<String>) -> Self {
        self.caption = Some(caption.into());
        self
    }

    pub fn label(mut self, label: impl Into<String>) -> Self {
        self.label = Some(label.into());
        self
    }

    pub fn image_filter(mut self, filter: ImageFilter) -> Self {
        self.filter = filter;
        self
    }

    /// Chooses where spare or cropped space is shared for `Uniform`, `UniformToFill`, and `None`.
    pub fn anchor(mut self, horizontal: Align, vertical: Align) -> Self {
        self.anchor = (horizontal, vertical);
        self
    }

    fn apply_size(&self, mut element: El) -> El {
        match (
            self.width.and_then(finite_positive),
            self.height.and_then(finite_positive),
        ) {
            (Some(width), Some(height)) => element = element.size(width, height),
            (Some(width), None) => {
                element = element.w(width);
                if self.aspect.and_then(finite_positive).is_none() {
                    element = element.h(180.0);
                }
            }
            (None, Some(height)) => {
                element = element.h(height);
                if self.aspect.and_then(finite_positive).is_none() {
                    element = element.w(320.0);
                }
            }
            (None, None) => {
                if self.aspect.and_then(finite_positive).is_some() {
                    element = element.w(320.0);
                } else {
                    element = element.size(320.0, 180.0);
                }
            }
        }
        if let Some(ratio) = self.aspect.and_then(finite_positive) {
            element = element.aspect_ratio(ratio);
        }
        element
    }

    fn bitmap_layer(&self, source: &ImageSource) -> El {
        let mut layer = el()
            .pin(Some(0.0), Some(0.0), Some(0.0), Some(0.0))
            .a11y_hidden()
            .image_filter(self.filter)
            .surface_anchor(self.anchor.0, self.anchor.1);

        if let Some(url) = source.web_url() {
            layer = match self.stretch {
                ImageStretch::Fill => layer.web_image(url),
                ImageStretch::Uniform => layer.web_image_fit(url, SurfaceFit::Fit),
                ImageStretch::UniformToFill => layer.web_image_fit(url, SurfaceFit::Fill),
                ImageStretch::None => layer
                    .web_image_fit(url, SurfaceFit::Fit)
                    .surface_unscaled(true),
            };
        } else if let Some(pixels) = source.pixels() {
            layer = match self.stretch {
                ImageStretch::Fill => layer.pixels(&pixels),
                ImageStretch::Uniform => layer.pixels_fit(&pixels, SurfaceFit::Fit),
                ImageStretch::UniformToFill => layer.pixels_fit(&pixels, SurfaceFit::Fill),
                ImageStretch::None => layer
                    .pixels_fit(&pixels, SurfaceFit::Fit)
                    .surface_unscaled(true),
            };
        }
        layer
    }
    fn placeholder_layer(&self, theme: &WinUiTheme) -> El {
        el().pin(Some(0.0), Some(0.0), Some(0.0), Some(0.0))
            .center()
            .a11y_hidden()
            .child(FluentIcon::Photo.el(
                32.0,
                if theme.mode.is_high_contrast() {
                    theme.colors.text_primary
                } else {
                    theme.colors.text_tertiary
                },
            ))
    }

    fn caption_layer(&self, theme: &WinUiTheme, caption: &str) -> El {
        el().pin(Some(0.0), None, Some(0.0), Some(0.0))
            .h(32.0)
            .px(12.0)
            .center_y()
            .fill(theme.colors.control_on_image_fill_default)
            .a11y_hidden()
            .child(
                text(caption.to_string())
                    .font(WinUiType::medeo().caption)
                    .color(theme.colors.text_primary),
            )
    }

    pub fn build(self, theme: &WinUiTheme) -> El {
        let ready = self
            .source
            .as_ref()
            .is_some_and(ImageSource::ready_for_chrome);
        let show_placeholder = self.placeholder && !ready;
        let show_frame = self.frame || show_placeholder;
        let radius = self.corner_radius;

        let mut root = el()
            .key(self.key.clone())
            .role("image")
            .label(
                self.label
                    .clone()
                    .or_else(|| self.caption.clone())
                    .unwrap_or_else(|| "Image".into()),
            )
            .radius(radius)
            .clip_rounded(radius);
        root = self.apply_size(root);
        if show_frame {
            root = root
                .fill(theme.colors.card_bg_secondary)
                .border(1.0, theme.colors.card_stroke_default);
        }

        let mut layers = Vec::new();
        if show_placeholder {
            layers.push(self.placeholder_layer(theme));
        }
        if let Some(source) = &self.source {
            layers.push(self.bitmap_layer(source));
        }
        if let Some(caption) = &self.caption {
            layers.push(self.caption_layer(theme, caption));
        }
        root.children(layers)
    }
}
