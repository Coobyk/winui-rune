use std::rc::Rc;

use rune::{
    Align, Color, Cursor, Edge, Effect, El, Reveal, Side, Spring, SpringPair, Transition, col, el,
    row,
};
use winui_icons::FluentIcon;
use winui_tokens::{WinUiMetrics, WinUiRadii, WinUiTheme, control_elevation_border};

use winui_controls_core::primitives::{
    ELEVATION_FILL_INSET, ELEVATION_RING_WIDTH, apply_control_state_instant,
    apply_elevation_border, apply_elevation_ring, apply_focus_visual, elevation_inset_fill,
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

/// `ComboBoxItem` slot pitch in dips, measured from Windows App SDK 1.8 captures
/// (56 physical px at 150% scale): the 33.33 dip `LayoutRoot` plus the template's
/// `Margin="5,2,5,2"` container margins.
const COMBO_ITEM_PITCH: f32 = 37.333;
/// `ComboBoxItem` `LayoutRoot` height in dips (50 physical px at 150% scale): the
/// `11,5,11,7` content padding around the ~21.3 dip text line.
const COMBO_ITEM_HEIGHT: f32 = 33.333;
/// Effective distance from the popup's top edge to the first item's slot center
/// offset, measured from captures: the 1 dip border, 4 dip presenter margin and
/// 2 dip item margin net out to ~4 dip once border-box and margin interplay is
/// accounted for.
const COMBO_POPUP_CHROME_TOP: f32 = 4.0;
/// WinUI's `SplitOpenThemeAnimation` reveal: the dropdown wipes open with its
/// bottom edge traveling down over ~250 ms with a hard leading edge, then the
/// items fade in over the already-visible surface.
fn combo_popup_transition() -> Transition {
    let reveal = Effect {
        reveal: Some(Reveal {
            edge: Edge::Top,
            feather: 1.5,
        }),
        ..Effect::IDENTITY
    };
    Transition {
        insertion: reveal,
        removal: reveal,
        pop_layout: true,
        springs: SpringPair::new(Spring::new(0.25, 0.0), Spring::new(0.167, 0.0)),
    }
}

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
            // generic.xaml resolves ComboBoxBorderBrushDisabled to a solid
            // ControlStrokeColorDefaultBrush, replacing the elevation gradient.
            let (rim, body) = if disabled {
                (
                    theme.colors.control_stroke_default,
                    theme.colors.control_stroke_default,
                )
            } else {
                (
                    theme.colors.control_stroke_secondary,
                    theme.colors.control_stroke_default,
                )
            };
            trigger = apply_elevation_ring(
                trigger,
                rim,
                body,
                ELEVATION_RING_WIDTH,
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

            // WinUI wraps each item in a container with `Margin="5,2,5,2"`; the
            // margins provide the inter-item spacing, so the column itself has none.
            // The items fade in after the surface wipe, like the native
            // `ContentThemeTransition`.
            let mut list = col()
                .key(key_suffix(&self.key, "items"))
                .w_full()
                .transition(Transition::opacity());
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
                    .w_full()
                    .min_h(COMBO_ITEM_HEIGHT)
                    .mx(5.0)
                    .mt(2.0)
                    .mb(2.0)
                    .radius(radii.combo_item)
                    .hit()
                    .focusable(!item_disabled)
                    .press_on_return()
                    .cursor(Cursor::Pointer)
                    .pl(metrics.combo_item_padding.left)
                    .pr(metrics.combo_item_padding.right)
                    .pt(metrics.combo_item_padding.top)
                    .pb(metrics.combo_item_padding.bottom)
                    .child(
                        body_text(theme, item.text.clone(), color)
                            .truncate()
                            .min_w(0.0)
                            .a11y_hidden(),
                    );
                row_el = if selected {
                    // Selected and pointer-over share SubtleFillColorSecondary;
                    // selected + pointer-over steps up to Tertiary. Disabled
                    // selections keep the secondary fill with disabled text.
                    let row_el = row_el.fill(theme.colors.subtle_fill_secondary).child(
                        selection_pill_vertical_with_radius(
                            theme,
                            metrics.combo_selection_pill_radius,
                            None,
                        )
                        .key(format!("{}-item-{index}-pill", self.key))
                        .absolute(
                            0.0,
                            (COMBO_ITEM_HEIGHT - metrics.combo_selection_pill_height) * 0.5,
                        ),
                    );
                    if item_disabled {
                        row_el
                    } else {
                        row_el
                            .hover_fill(theme.colors.subtle_fill_tertiary)
                            .press_fill(theme.colors.subtle_fill_secondary)
                    }
                } else if item_disabled {
                    row_el.fill(theme.colors.subtle_fill_disabled)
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

            // WinUI keeps the selected item's slot centered on the trigger: the
            // dropdown extends upward past the trigger as needed. `Side::Bottom`
            // with a negative gap places the popup's top edge that far above the
            // trigger's bottom edge; the anchor flips above the trigger only when
            // the popup cannot fit below.
            let selected_index = self.selected.unwrap_or(0).min(count.saturating_sub(1)) as f32;
            let selected_center =
                COMBO_POPUP_CHROME_TOP + selected_index * COMBO_ITEM_PITCH + COMBO_ITEM_PITCH * 0.5;
            let gap = -metrics.combo_min_height * 0.5 - selected_center;

            // Width coupling: WinUI sizes the dropdown to the ComboBox's
            // laid-out width. Rune's anchored overlays at this revision lay
            // out in a separate window-level subtree and expose no API to
            // read or match the anchor's laid-out width, so exact coupling is
            // only possible when the app passes an explicit `.width(..)`;
            // otherwise the popup falls back to the trigger/popup minimum
            // width floor and grows with its longest item.
            let mut popup = surface_flyout(theme)
                .key(key_suffix(&self.key, "popup"))
                .role("listbox")
                .min_w(self.min_width.max(metrics.combo_popup_min_width))
                .max_h(metrics.combo_dropdown_max_height)
                // `ComboBoxDropdownContentMargin` is `0,4`: vertical inset only,
                // the items' own margins provide the horizontal inset.
                .pt(4.0)
                .pb(4.0)
                .transition(combo_popup_transition())
                .anchored(trigger_key, Side::Bottom, Align::Start, gap)
                .anchored_round()
                .child(list);
            if let Some(width) = self.width {
                popup = popup.w(width);
            }
            overlays.push(scrim);
            overlays.push(popup);
        }

        // `ComboBoxHeaderThemeMargin` is `0,0,0,4`: a four-dip bottom margin on
        // the header itself, not column spacing, so any future sibling below
        // the trigger is unaffected.
        let header_key = key_suffix(&self.key, "header");
        let mut root = col().key(self.key);
        if let Some(header) = self.header {
            root = root.child(
                body_text(theme, header, theme.colors.text_primary)
                    .key(header_key)
                    .mb(4.0)
                    .a11y_hidden(),
            );
        }
        root.child(trigger).disabled(disabled)
    }
}
