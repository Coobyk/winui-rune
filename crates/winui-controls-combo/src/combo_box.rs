use std::rc::Rc;

use rune::{Align, Color, Cursor, El, Side, col, el, row};
use winui_icons::FluentIcon;
use winui_tokens::{WinUiMetrics, WinUiRadii, WinUiTheme, control_elevation_border};

use winui_controls_core::primitives::{
    ELEVATION_FILL_INSET, apply_control_state_instant, apply_elevation_border,
    apply_elevation_ring, apply_focus_visual, elevation_inset_fill,
    selection_pill_vertical_with_radius, surface_flyout,
};
use winui_controls_core::{ControlState, OverlayLayer};

use winui_controls_core::shared::{
    body_text, effective_state, is_disabled, key_suffix, normal_text_color,
};

/// One item in a WinUI `ComboBox` popup.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ComboBoxItem {
    pub text: String,
    pub enabled: bool,
}

impl ComboBoxItem {
    pub fn new(text: impl Into<String>) -> Self {
        Self {
            text: text.into(),
            enabled: true,
        }
    }

    pub fn disabled(mut self, disabled: bool) -> Self {
        self.enabled = !disabled;
        self
    }
}

impl From<&str> for ComboBoxItem {
    fn from(text: &str) -> Self {
        Self::new(text)
    }
}

impl From<String> for ComboBoxItem {
    fn from(text: String) -> Self {
        Self::new(text)
    }
}

type Toggle<S> = Rc<dyn Fn(&mut S) + 'static>;
type Select<S> = Rc<dyn Fn(&mut S, usize) + 'static>;

/// WinUI `ComboBox`: a 32 px elevated trigger plus an anchored acrylic light-dismiss popup.
///
/// The popup is mounted only when `.open(true)` is set. Because anchored popups must escape
/// clipping ancestors, `build` takes the root [`OverlayLayer`] and pushes the scrim and flyout
/// into it before returning the inline trigger/control element.
pub struct ComboBox<S> {
    key: String,
    header: Option<String>,
    placeholder: String,
    items: Vec<ComboBoxItem>,
    selected: Option<usize>,
    open: bool,
    disabled: bool,
    visual_state: ControlState,
    width: Option<f32>,
    min_width: f32,
    on_toggle: Option<Toggle<S>>,
    on_close: Option<Toggle<S>>,
    on_select: Option<Select<S>>,
}

impl<S: 'static> ComboBox<S> {
    pub fn new(key: impl Into<String>) -> Self {
        Self {
            key: key.into(),
            header: None,
            placeholder: String::new(),
            items: Vec::new(),
            selected: None,
            open: false,
            disabled: false,
            visual_state: ControlState::Rest,
            width: None,
            min_width: WinUiMetrics::default().combo_min_width,
            on_toggle: None,
            on_close: None,
            on_select: None,
        }
    }

    pub fn header(mut self, header: impl Into<String>) -> Self {
        self.header = Some(header.into());
        self
    }

    pub fn placeholder(mut self, placeholder: impl Into<String>) -> Self {
        self.placeholder = placeholder.into();
        self
    }

    pub fn items(mut self, items: impl IntoIterator<Item = ComboBoxItem>) -> Self {
        self.items = items.into_iter().collect();
        self
    }

    pub fn item(mut self, item: impl Into<ComboBoxItem>) -> Self {
        self.items.push(item.into());
        self
    }

    pub fn selected(mut self, selected: Option<usize>) -> Self {
        self.selected = selected.filter(|i| *i < self.items.len());
        self
    }

    pub fn open(mut self, open: bool) -> Self {
        self.open = open;
        self
    }

    pub fn disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }

    pub fn state(mut self, state: ControlState) -> Self {
        self.visual_state = state;
        self
    }

    pub fn width(mut self, width: f32) -> Self {
        self.width = Some(width);
        self
    }

    pub fn min_width(mut self, width: f32) -> Self {
        self.min_width = width;
        self
    }

    pub fn on_toggle(mut self, f: impl Fn(&mut S) + 'static) -> Self {
        self.on_toggle = Some(Rc::new(f));
        self
    }

    pub fn on_close(mut self, f: impl Fn(&mut S) + 'static) -> Self {
        self.on_close = Some(Rc::new(f));
        self
    }

    pub fn on_select(mut self, f: impl Fn(&mut S, usize) + 'static) -> Self {
        self.on_select = Some(Rc::new(f));
        self
    }

    /// The stable key of the inline trigger, useful when anchoring custom popup content.
    pub fn trigger_key(&self) -> String {
        key_suffix(&self.key, "trigger")
    }

    pub fn build(self, theme: &WinUiTheme, overlays: &mut OverlayLayer) -> El {
        let metrics = WinUiMetrics::default();
        let radii = WinUiRadii::default();
        let state = effective_state(self.visual_state, self.disabled);
        let disabled = is_disabled(state);
        let trigger_key = self.trigger_key();
        let selected_item = self.selected.and_then(|i| self.items.get(i));
        let shown = selected_item
            .map(|item| item.text.clone())
            .filter(|text| !text.is_empty())
            .unwrap_or_else(|| self.placeholder.clone());
        let text_color = if disabled {
            theme.colors.text_disabled
        } else if state == ControlState::Pressed || selected_item.is_none() {
            theme.colors.text_secondary
        } else {
            theme.colors.text_primary
        };
        let chevron_color = if disabled {
            theme.colors.text_disabled
        } else {
            theme.colors.text_secondary
        };

        // WinUI's template reserves a 38 px glyph column and puts the 12 px chevron's
        // center 20 px from the control's right edge. Centering it in the same column
        // is one dip short of that position, so cancel that with a paint-space offset.
        let chevron_slot = el()
            .key(key_suffix(&self.key, "chevron-slot"))
            .w(38.0)
            .center()
            .a11y_hidden()
            .child(
                FluentIcon::ChevronDown
                    .el(12.0, chevron_color)
                    .key(key_suffix(&self.key, "chevron"))
                    .offset(-1.0, 0.0),
            );
        let content = row()
            .w_full()
            .center_y()
            .justify_between()
            .child(
                body_text(theme, shown, text_color)
                    .key(key_suffix(&self.key, "text"))
                    .press_color(theme.colors.text_secondary)
                    .truncate()
                    .grow(1.0)
                    .shrink()
                    .min_w(0.0)
                    .a11y_hidden(),
            )
            // WinUI keeps an eight-dip textual truncation gutter ahead of the glyph column.
            .child(el().w(8.0).a11y_hidden())
            .child(chevron_slot);
        let content = winui_controls_core::shared::winui_padding(content, metrics.combo_padding);

        let mut trigger = el()
            .key(trigger_key.clone())
            .role("combobox")
            .label(
                self.header
                    .clone()
                    .unwrap_or_else(|| "ComboBox".to_string()),
            )
            .expanded(self.open)
            .min_h(metrics.combo_min_height)
            .min_w(self.min_width)
            .center()
            .radius(radii.control)
            .hit()
            .focusable(!disabled)
            .press_on_return()
            .cursor(Cursor::Pointer);
        if let Some(width) = self.width {
            trigger = trigger.w(width);
        }

        // Match the button template's BackgroundSizing=InnerBorderEdge: the translucent
        // elevation stroke composites over the surface behind the control, never over
        // this inset fill. ComboBox uses the same absolute three-stop control elevation
        // brush as Button; its pressed resource flattens to ControlStrokeColorDefault.
        let fill = apply_control_state_instant(
            el().a11y_hidden(),
            state,
            theme.colors.control_fill_default,
            theme.colors.control_fill_secondary,
            theme.colors.control_fill_tertiary,
            theme.colors.control_fill_disabled,
        );
        trigger = trigger.child(elevation_inset_fill(
            fill,
            ELEVATION_FILL_INSET,
            radii.control,
        ));
        if theme.mode.is_high_contrast() {
            trigger = apply_elevation_border(
                trigger,
                control_elevation_border(theme.mode, &theme.colors),
                1.0,
            );
        } else {
            trigger = apply_elevation_ring(
                trigger,
                theme.colors.control_stroke_secondary,
                theme.colors.control_stroke_default,
                4.0 / 3.0,
                radii.control,
                !theme.mode.is_dark(),
                Some(theme.colors.control_stroke_default),
            );
        }
        trigger = apply_focus_visual(trigger, theme, radii.control);
        trigger = trigger.child(content);
        if !disabled {
            if let Some(toggle) = self.on_toggle.clone() {
                trigger = trigger.on_press(move |s: &mut S| toggle(s));
            }
        }

        if self.open && !disabled {
            let close = self.on_close.clone();
            let mut scrim = el()
                .key(key_suffix(&self.key, "scrim"))
                .absolute(0.0, 0.0)
                .w_full()
                .h_full()
                .fill(Color::TRANSPARENT)
                .hit()
                .press_focuses_below()
                .hover_passes_below()
                .wheel_dismiss_below(true)
                .a11y_hidden();
            if let Some(close) = close {
                scrim = scrim.on_press(move |s: &mut S| close(s));
            }

            let mut list = col().key(key_suffix(&self.key, "items")).gap(1.0);
            let count = self.items.len();
            for (index, item) in self.items.iter().enumerate() {
                let selected = self.selected == Some(index);
                let item_disabled = disabled || !item.enabled;
                let item_state = if item_disabled {
                    ControlState::Disabled
                } else {
                    ControlState::Rest
                };
                let color = normal_text_color(theme, item_state);
                let mut row_el = row()
                    .key(format!("{}-item-{index}", self.key))
                    .role("option")
                    .label(item.text.clone())
                    .position_in_set(index + 1, count)
                    .min_h(32.0)
                    .min_w(
                        self.width
                            .unwrap_or(0.0)
                            .max(self.min_width)
                            .max(metrics.combo_popup_min_width)
                            - 8.0,
                    )
                    .center_y()
                    .radius(radii.combo_item)
                    .hit()
                    .focusable(!item_disabled)
                    .press_on_return()
                    .cursor(Cursor::Pointer)
                    .pl(metrics.combo_item_padding.left)
                    .px(metrics.combo_item_padding.right)
                    .pt(metrics.combo_item_padding.top)
                    .pb(metrics.combo_item_padding.bottom)
                    .child(body_text(theme, item.text.clone(), color).a11y_hidden());
                row_el = if selected {
                    row_el
                        .fill(theme.colors.subtle_fill_secondary)
                        .hover_fill(theme.colors.subtle_fill_tertiary)
                        .press_fill(theme.colors.subtle_fill_tertiary)
                        .child(
                            selection_pill_vertical_with_radius(
                                theme,
                                metrics.combo_selection_pill_radius,
                                None,
                            )
                            .key(format!("{}-item-{index}-pill", self.key))
                            .absolute(1.0, 8.0),
                        )
                } else {
                    row_el
                        .hover_fill(theme.colors.subtle_fill_secondary)
                        .press_fill(theme.colors.subtle_fill_tertiary)
                };
                if item_disabled {
                    row_el = row_el.disabled(true).focusable(false);
                } else {
                    let select = self.on_select.clone();
                    let close = self.on_close.clone();
                    row_el = row_el.on_press(move |s: &mut S| {
                        if let Some(select) = &select {
                            select(s, index);
                        }
                        if let Some(close) = &close {
                            close(s);
                        }
                    });
                }
                list = list.child(row_el);
            }

            let mut popup = surface_flyout(theme)
                .max_h(504.0)
                .min_w(80.0)
                .key(key_suffix(&self.key, "popup"))
                .role("listbox")
                .min_w(self.min_width.max(metrics.combo_popup_min_width))
                .max_h(metrics.combo_dropdown_max_height)
                .padding(4.0)
                .anchored_fit(trigger_key, Side::Bottom, Align::Start, 4.0)
                .anchored_round()
                .child(list);
            if let Some(width) = self.width {
                popup = popup.w(width);
            }
            overlays.push(scrim);
            overlays.push(popup);
        }

        let mut root = col().key(self.key).gap(8.0);
        if let Some(header) = self.header {
            root = root.child(body_text(theme, header, theme.colors.text_primary).a11y_hidden());
        }
        root.child(trigger).disabled(disabled)
    }
}
