//! WinUI 3 `PipsPager`: page dots with optional previous/next chevron buttons.

use rune::{Color, Cursor, El, col, el, row};
use winui_icons::FluentIcon;
use winui_tokens::{WinUiMetrics, WinUiTheme};

use winui_controls_core::Orientation;

use super::{IndexCallback, interactive_fill, small_subtle_button};

/// Computes the visible pip window for a stateless pager.
///
/// The selected pip is centered whenever the page count exceeds the visible window, with the
/// window clamped to both ends of the range. This mirrors the stable viewport behavior of
/// WinUI's `PipsPager` while keeping the control itself free of hidden scroll state.
pub fn visible_pip_range(
    number_of_pages: usize,
    max_visible_pips: usize,
    selected_page: usize,
) -> std::ops::Range<usize> {
    if number_of_pages == 0 || max_visible_pips == 0 {
        return 0..0;
    }
    let visible = max_visible_pips.min(number_of_pages);
    if number_of_pages <= visible {
        return 0..number_of_pages;
    }
    let before = visible / 2;
    let selected = selected_page.min(number_of_pages - 1);
    let start = selected
        .saturating_sub(before)
        .min(number_of_pages - visible);
    start..start + visible
}

/// WinUI 3 `PipsPager` builder.
pub struct PipsPager<S: 'static> {
    theme: WinUiTheme,
    key: String,
    number_of_pages: usize,
    selected_page: usize,
    max_visible_pips: usize,
    orientation: Orientation,
    navigation_buttons: bool,
    on_page_changed: Option<IndexCallback<S>>,
}

impl<S: 'static> PipsPager<S> {
    pub fn new(theme: WinUiTheme) -> Self {
        Self {
            theme,
            key: "winui-pips-pager".into(),
            number_of_pages: 0,
            selected_page: 0,
            max_visible_pips: 5,
            orientation: Orientation::Horizontal,
            navigation_buttons: false,
            on_page_changed: None,
        }
    }

    pub fn key(mut self, key: impl Into<String>) -> Self {
        self.key = key.into();
        self
    }

    pub fn number_of_pages(mut self, pages: usize) -> Self {
        self.number_of_pages = pages;
        self
    }

    pub fn selected_page(mut self, page: usize) -> Self {
        self.selected_page = page;
        self
    }

    pub fn max_visible_pips(mut self, max_visible: usize) -> Self {
        self.max_visible_pips = max_visible;
        self
    }

    pub fn orientation(mut self, orientation: Orientation) -> Self {
        self.orientation = orientation;
        self
    }

    pub fn navigation_buttons(mut self, visible: bool) -> Self {
        self.navigation_buttons = visible;
        self
    }

    pub fn on_page_changed(mut self, callback: impl Fn(&mut S, usize) + 'static) -> Self {
        self.on_page_changed = Some(std::rc::Rc::new(callback));
        self
    }

    fn clamped_selected_page(&self) -> usize {
        self.selected_page
            .min(self.number_of_pages.saturating_sub(1))
    }

    pub fn build(self) -> El {
        let horizontal = self.orientation == Orientation::Horizontal;
        let mut pager = if horizontal {
            row().key(self.key.clone()).center_y()
        } else {
            col().key(self.key.clone()).items_center()
        };
        pager = pager.role("navigation");

        if self.navigation_buttons {
            pager.push_child(self.navigation_button(true));
        }

        let range = visible_pip_range(
            self.number_of_pages,
            self.max_visible_pips,
            self.clamped_selected_page(),
        );
        for page in range {
            pager.push_child(self.pip(page));
        }

        if self.navigation_buttons {
            pager.push_child(self.navigation_button(false));
        }
        pager
    }

    pub fn el(self) -> El {
        self.build()
    }

    fn navigation_button(&self, previous: bool) -> El {
        let horizontal = self.orientation == Orientation::Horizontal;
        let metrics = WinUiMetrics::default();
        let selected_page = self.clamped_selected_page();
        let at_edge = if previous {
            selected_page == 0 || self.number_of_pages == 0
        } else {
            selected_page + 1 >= self.number_of_pages
        };
        let icon = match (horizontal, previous) {
            (true, true) => FluentIcon::ChevronLeft,
            (true, false) => FluentIcon::ChevronRight,
            (false, true) => FluentIcon::ChevronUp,
            (false, false) => FluentIcon::ChevronDown,
        };
        let direction = if previous { "previous" } else { "next" };
        let ink = if at_edge {
            self.theme.colors.text_disabled
        } else {
            self.theme.colors.text_primary
        };
        let button = small_subtle_button(
            format!("{}-{direction}", self.key),
            format!("{direction} page"),
            metrics.pips_navigation_button_width,
            metrics.pips_navigation_button_height,
            &self.theme,
            !at_edge,
        )
        .child(icon.el(8.0, ink));
        if at_edge {
            return button;
        }
        if let Some(callback) = &self.on_page_changed {
            let callback = callback.clone();
            let target = if previous {
                selected_page.saturating_sub(1)
            } else {
                (selected_page + 1).min(self.number_of_pages.saturating_sub(1))
            };
            button.on_press(move |s: &mut S| callback(s, target))
        } else {
            button
        }
    }

    fn pip(&self, page: usize) -> El {
        let metrics = WinUiMetrics::default();
        let horizontal = self.orientation == Orientation::Horizontal;
        let selected = page == self.clamped_selected_page();
        let diameter = if selected {
            metrics.pips_selected_glyph_size
        } else {
            metrics.pips_normal_glyph_size
        };
        let ink = self.theme.colors.control_strong_fill_default;
        let target_size = if horizontal {
            (12.0, 24.0)
        } else {
            (24.0, 12.0)
        };
        let pip = el()
            .size(diameter, diameter)
            .radius(diameter * 0.5)
            .fill(ink)
            .a11y_hidden();
        let pip_hover = el()
            .absolute(
                (target_size.0 - diameter) * 0.5,
                (target_size.1 - diameter) * 0.5,
            )
            .size(diameter, diameter)
            .radius(diameter * 0.5)
            .fill(self.theme.colors.text_secondary)
            .group_opacity(0.0, 1.0)
            .a11y_hidden();
        let button = el()
            .key(format!("{}-pip-{page}", self.key))
            .role("button")
            .label(format!("Page {}", page + 1))
            .checked(selected)
            .focusable(true)
            .press_on_return()
            .hit()
            .cursor(Cursor::Pointer)
            .size(target_size.0, target_size.1)
            .center()
            .radius(4.0)
            .hover_group()
            .child(pip)
            .child(pip_hover);
        let button = interactive_fill(button, &self.theme, true, Color::TRANSPARENT);
        let button = winui_controls_core::apply_focus_visual(button, &self.theme, 4.0);
        if let Some(callback) = &self.on_page_changed {
            let callback = callback.clone();
            button.on_press(move |s: &mut S| callback(s, page))
        } else {
            button
        }
    }
}

/// Creates a [`PipsPager`] builder.
pub fn pips_pager<S: 'static>(theme: WinUiTheme) -> PipsPager<S> {
    PipsPager::new(theme)
}
