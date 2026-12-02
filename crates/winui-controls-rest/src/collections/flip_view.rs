use rune::{Cursor, El, Transition, el, row};
use winui_icons::FluentIcon;
use winui_tokens::{WinUiRadii, WinUiTheme};

use winui_controls_core::apply_focus_visual;
use winui_controls_core::primitives::control_micro_motion;

use super::{IndexCallback, PressCallback, key_suffix};

pub(crate) fn adjacent_index(
    selected: usize,
    count: usize,
    forward: bool,
    wrap: bool,
) -> Option<usize> {
    if count == 0 || selected >= count {
        return None;
    }
    if forward {
        if selected + 1 < count {
            Some(selected + 1)
        } else if wrap {
            Some(0)
        } else {
            None
        }
    } else if selected > 0 {
        Some(selected - 1)
    } else if wrap {
        Some(count - 1)
    } else {
        None
    }
}

fn nav_button<S: 'static>(
    key: String,
    label: &'static str,
    icon: FluentIcon,
    enabled: bool,
    theme: &WinUiTheme,
    target: Option<usize>,
    on_select: &Option<IndexCallback<S>>,
    pressed: &Option<PressCallback<S>>,
) -> El {
    let ink = if enabled {
        theme.colors.text_primary
    } else {
        theme.colors.text_disabled
    };
    let mut button = el()
        .key(key)
        .role("button")
        .label(label)
        .size(20.0, 36.0)
        .center()
        .radius(4.0)
        .fill(if enabled {
            theme.colors.control_on_image_fill_default
        } else {
            theme.colors.control_on_image_fill_disabled
        })
        .hit()
        .focusable(enabled)
        .press_on_return()
        .cursor(Cursor::Pointer)
        .child(icon.el(12.0, ink));
    if enabled {
        button = button
            .hover_fill(theme.colors.control_on_image_fill_secondary)
            .press_fill(theme.colors.control_on_image_fill_tertiary);
    }

    button = control_micro_motion(button);
    button = apply_focus_visual(button, theme, 4.0);
    if !enabled {
        return button.disabled(true);
    }
    if let Some(target) = target {
        let select = on_select.clone();
        let pressed = pressed.clone();
        button = button.on_press(move |s: &mut S| {
            if let Some(select) = &select {
                select(s, target);
            }
            if let Some(pressed) = &pressed {
                pressed(s);
            }
        });
    }
    button
}

fn pip(theme: &WinUiTheme, key: String, selected: bool) -> El {
    let size = if selected { 6.0 } else { 4.0 };
    el().key(key)
        .size(size, size)
        .radius(size * 0.5)
        .fill(if selected {
            theme.colors.accent_fill_default
        } else {
            theme.colors.text_secondary
        })
        .a11y_hidden()
}

/// A WinUI 3 `FlipView`: a clipped rounded paging surface with overlaid translucent
/// previous/next controls and optional bottom pip indicators.
///
/// The selected page is controlled. Navigation invokes `on_select` with the target index, and
/// the optional `on_previous`/`on_next` callbacks provide edge-independent bookkeeping.
pub struct FlipView<S> {
    key: String,
    slides: Vec<El>,
    selected: usize,
    wrap: bool,
    show_pips: bool,
    width: Option<f32>,
    height: Option<f32>,
    on_select: Option<IndexCallback<S>>,
    on_previous: Option<PressCallback<S>>,
    on_next: Option<PressCallback<S>>,
}

impl<S: 'static> FlipView<S> {
    pub fn new(key: impl Into<String>) -> Self {
        Self {
            key: key.into(),
            slides: Vec::new(),
            selected: 0,
            wrap: false,
            show_pips: true,
            width: None,
            height: None,
            on_select: None,
            on_previous: None,
            on_next: None,
        }
    }

    pub fn slides(mut self, slides: impl IntoIterator<Item = El>) -> Self {
        self.slides = slides.into_iter().collect();
        self
    }

    pub fn slide(mut self, slide: El) -> Self {
        self.slides.push(slide);
        self
    }

    pub fn selected(mut self, selected: usize) -> Self {
        self.selected = selected;
        self
    }

    pub fn wrap(mut self, wrap: bool) -> Self {
        self.wrap = wrap;
        self
    }

    pub fn show_pips(mut self, show: bool) -> Self {
        self.show_pips = show;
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

    pub fn on_select(mut self, f: impl Fn(&mut S, usize) + 'static) -> Self {
        self.on_select = Some(std::rc::Rc::new(f));
        self
    }

    pub fn on_previous(mut self, f: impl Fn(&mut S) + 'static) -> Self {
        self.on_previous = Some(std::rc::Rc::new(f));
        self
    }

    pub fn on_next(mut self, f: impl Fn(&mut S) + 'static) -> Self {
        self.on_next = Some(std::rc::Rc::new(f));
        self
    }

    pub fn build(self, theme: &WinUiTheme) -> El {
        let Self {
            key,
            slides,
            selected,
            wrap,
            show_pips,
            width,
            height,
            on_select,
            on_previous,
            on_next,
        } = self;
        let radii = WinUiRadii::default();
        let count = slides.len();
        let selected = if count == 0 {
            0
        } else {
            selected.min(count - 1)
        };
        let bounded_height = height.is_some();
        let mut root = el()
            .key(key.clone())
            .role("group")
            .label("FlipView")
            .w_full()
            .radius(radii.card)
            .fill(theme.colors.card_bg_default)
            .border(1.0, theme.colors.card_stroke_default)
            .clip_rounded(radii.card);
        if let Some(width) = width {
            root = root.w(width);
        }
        if let Some(height) = height {
            root = root.h(height);
        }

        if let Some(slide) = slides.into_iter().nth(selected) {
            let host = if bounded_height {
                el().w_full().h_full()
            } else {
                el().w_full()
            };
            root = root.child(
                host.key(key_suffix(&key, "slide"))
                    .transition(Transition::opacity().combined(Transition::offset(12.0, 0.0)))
                    .child(slide),
            );
        }

        let previous_target = adjacent_index(selected, count, false, wrap);
        let next_target = adjacent_index(selected, count, true, wrap);
        let previous_enabled = previous_target.is_some();
        let next_enabled = next_target.is_some();
        root = root
            .child(
                el().key(key_suffix(&key, "previous-host"))
                    .pin(Some(8.0), Some(0.0), None, Some(0.0))
                    .w(20.0)
                    .center_y()
                    .child(nav_button(
                        key_suffix(&key, "previous"),
                        "Previous",
                        FluentIcon::ChevronLeft,
                        previous_enabled,
                        theme,
                        previous_target,
                        &on_select,
                        &on_previous,
                    )),
            )
            .child(
                el().key(key_suffix(&key, "next-host"))
                    .pin(None, Some(0.0), Some(8.0), Some(0.0))
                    .w(20.0)
                    .center_y()
                    .child(nav_button(
                        key_suffix(&key, "next"),
                        "Next",
                        FluentIcon::ChevronRight,
                        next_enabled,
                        theme,
                        next_target,
                        &on_select,
                        &on_next,
                    )),
            );

        if show_pips && count > 1 {
            let mut pips = row()
                .key(key_suffix(&key, "pips"))
                .pin(Some(0.0), None, Some(0.0), Some(8.0))
                .h(12.0)
                .center()
                .gap(8.0)
                .a11y_hidden();
            for index in 0..count {
                pips = pips.child(pip(theme, format!("{key}-pip-{index}"), index == selected));
            }
            root = root.child(pips);
        }

        root
    }
}
