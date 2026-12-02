//! WinUI 3 MenuFlyout and context-menu surface.

use rune::{
    Align, Cursor, Direction, El, Key, KeyEvent, Mods, ScrollSpec, Shape, Side, Tx, canvas, col,
    el, row,
};
use winui_icons::FluentIcon;
use winui_tokens::{WinUiMetrics, WinUiTheme};

use crate::menus::{MENU_LEADING_LANE, MenuLeading, flyout_transition, menu_entry_lane_count};
use winui_controls_core::{
    ControlState, IconSource, OverlayLayer, apply_control_state, apply_focus_visual,
};

use super::{Action, action, light_dismiss_layer, pad_insets, surface_flyout_column};

/// One interactive or structural entry in a [`MenuFlyout`].
///
/// The variants are intentionally public data so callers can construct exact state snapshots;
/// the associated constructors are the ergonomic form and perform the necessary callback type
/// erasure.
pub enum MenuFlyoutEntry<S: 'static> {
    Item {
        key: String,
        text: String,
        icon: Option<IconSource>,
        shortcut: Option<String>,
        disabled: bool,
        on_press: Action<S>,
    },
    Toggle {
        key: String,
        text: String,
        checked: bool,
        shortcut: Option<String>,
        disabled: bool,
        on_toggle: Action<S>,
    },
    Radio {
        key: String,
        text: String,
        selected: bool,
        disabled: bool,
        on_select: Action<S>,
    },
    SubItem {
        key: String,
        text: String,
        icon: Option<IconSource>,
        disabled: bool,
        on_hover_or_press: Action<S>,
        /// Element key to focus when the cascade opens via keyboard (the cascade's
        /// first item), set with [`MenuFlyoutEntry::submenu_focus`].
        submenu_focus: Option<String>,
    },
    Separator,
}

impl<S: 'static> MenuFlyoutEntry<S> {
    pub fn item(
        key: impl Into<String>,
        text: impl Into<String>,
        on_press: impl Fn(&mut S) + 'static,
    ) -> Self {
        Self::Item {
            key: key.into(),
            text: text.into(),
            icon: None,
            shortcut: None,
            disabled: false,
            on_press: action(on_press),
        }
    }

    pub fn toggle(
        key: impl Into<String>,
        text: impl Into<String>,
        checked: bool,
        on_toggle: impl Fn(&mut S) + 'static,
    ) -> Self {
        Self::Toggle {
            key: key.into(),
            text: text.into(),
            checked,
            shortcut: None,
            disabled: false,
            on_toggle: action(on_toggle),
        }
    }

    pub fn radio(
        key: impl Into<String>,
        text: impl Into<String>,
        selected: bool,
        on_select: impl Fn(&mut S) + 'static,
    ) -> Self {
        Self::Radio {
            key: key.into(),
            text: text.into(),
            selected,
            disabled: false,
            on_select: action(on_select),
        }
    }

    pub fn sub_item(
        key: impl Into<String>,
        text: impl Into<String>,
        on_hover_or_press: impl Fn(&mut S) + 'static,
    ) -> Self {
        Self::SubItem {
            key: key.into(),
            text: text.into(),
            icon: None,
            disabled: false,
            on_hover_or_press: action(on_hover_or_press),
            submenu_focus: None,
        }
    }

    pub fn separator() -> Self {
        Self::Separator
    }

    /// Adds or replaces a leading icon on item/subitem entries. Other entry kinds are unchanged.
    pub fn with_icon(mut self, icon: IconSource) -> Self {
        match &mut self {
            Self::Item { icon: slot, .. } | Self::SubItem { icon: slot, .. } => *slot = Some(icon),
            _ => {}
        }
        self
    }

    /// Element key that takes focus when this subitem's cascade opens from the
    /// keyboard (Right in LTR, Left in RTL, Enter or Space). Typically the cascade
    /// flyout's [`MenuFlyout::initial_focus_key`]; pointer opens never move focus.
    pub fn submenu_focus(mut self, focus_key: impl Into<String>) -> Self {
        if let Self::SubItem { submenu_focus, .. } = &mut self {
            *submenu_focus = Some(focus_key.into());
        }
        self
    }

    /// Adds or replaces the trailing keyboard-accelerator hint on item/toggle entries.
    pub fn with_shortcut(mut self, shortcut: impl Into<String>) -> Self {
        let shortcut = Some(shortcut.into());
        match &mut self {
            Self::Item { shortcut: slot, .. } | Self::Toggle { shortcut: slot, .. } => {
                *slot = shortcut
            }
            _ => {}
        }
        self
    }

    pub fn disabled(mut self, disabled: bool) -> Self {
        match &mut self {
            Self::Item { disabled: slot, .. }
            | Self::Toggle { disabled: slot, .. }
            | Self::Radio { disabled: slot, .. }
            | Self::SubItem { disabled: slot, .. } => *slot = disabled,
            Self::Separator => {}
        }
        self
    }
}

fn compose_invoke<S: 'static>(
    invoke: Action<S>,
    on_dismiss: Option<Action<S>>,
    close_on_invoke: bool,
) -> Action<S> {
    if !close_on_invoke {
        return invoke;
    }
    std::rc::Rc::new(move |s: &mut S| {
        invoke(s);
        if let Some(dismiss) = &on_dismiss {
            dismiss(s);
        }
    })
}

fn entry_leading_lanes<S: 'static>(entry: &MenuFlyoutEntry<S>) -> usize {
    match entry {
        MenuFlyoutEntry::Item { icon, .. } | MenuFlyoutEntry::SubItem { icon, .. } => {
            menu_entry_lane_count(false, icon.is_some())
        }
        MenuFlyoutEntry::Toggle { .. } | MenuFlyoutEntry::Radio { .. } => {
            menu_entry_lane_count(true, false)
        }
        MenuFlyoutEntry::Separator => 0,
    }
}

#[allow(clippy::too_many_arguments)]
fn menu_item_element<S: 'static>(
    menu_key: &str,
    entry_key: String,
    text: String,
    role: &'static str,
    leading: MenuLeading,
    leading_lanes: usize,
    shortcut: Option<String>,
    trailing_chevron: bool,
    submenu_focus: Option<String>,
    checked: Option<bool>,
    disabled: bool,
    invoke: Action<S>,
    theme: &WinUiTheme,
    compact: bool,
) -> El {
    let metrics = WinUiMetrics::default();
    let typeface = theme.typeface();
    let ink = if disabled {
        theme.colors.text_disabled
    } else {
        theme.colors.text_primary
    };
    let state = if disabled {
        ControlState::Disabled
    } else {
        ControlState::Rest
    };
    let padding = if compact {
        metrics.menu_flyout_item_narrow_padding
    } else {
        metrics.menu_flyout_item_padding
    };

    let lane_prefix = format!("{menu_key}-{entry_key}");
    let mut item = row()
        .key(entry_key)
        .role(role)
        .label(text.clone())
        .focusable(!disabled)
        .press_on_return()
        .hit()
        .cursor(Cursor::Pointer)
        .w_full()
        .center_y()
        .mx(metrics.menu_flyout_item_margin.left)
        .my(metrics.menu_flyout_item_margin.top)
        .radius(4.0);
    item = pad_insets(item, padding);
    item = apply_control_state(
        item,
        state,
        theme.colors.subtle_fill_transparent,
        theme.colors.subtle_fill_secondary,
        theme.colors.subtle_fill_tertiary,
        theme.colors.subtle_fill_transparent,
    );
    item = apply_focus_visual(item, theme, 4.0);
    if disabled {
        item = item.disabled(true);
    }
    if let Some(checked) = checked {
        item = item.checked(checked);
    }

    let hover_invoke = invoke.clone();
    let press_invoke = invoke.clone();
    if !disabled {
        item = item
            .on_hover_change(move |s: &mut S, inside, _tx| {
                if inside && trailing_chevron {
                    hover_invoke(s);
                }
            })
            .on_press(move |s: &mut S| press_invoke(s));
    }

    // Submenu rows open their cascade on the "forward" arrow (Right in LTR, Left in
    // RTL), matching WinUI. Enter/Space keep the normal press path; `submenu_focus`
    // names the cascade element that takes focus when it mounts.
    if trailing_chevron && !disabled {
        let open_invoke = invoke.clone();
        item = item.on_key(move |s: &mut S, ev: &KeyEvent, tx: &mut Tx| {
            if ev.mods != Mods::default() {
                return false;
            }
            let forward = match tx.key_direction() {
                Direction::Rtl => Key::Left,
                _ => Key::Right,
            };
            if ev.key != forward {
                return false;
            }
            open_invoke(s);
            if let Some(key) = &submenu_focus {
                tx.focus_when_shown(key.clone(), true);
            }
            true
        });
    }

    let mut leading = leading;
    for index in 0..leading_lanes.min(2) {
        let content = leading
            .lanes
            .get_mut(index)
            .and_then(Option::take)
            .unwrap_or_else(el);
        let lane_key = if index == 0 {
            format!("{lane_prefix}-leading")
        } else {
            format!("{lane_prefix}-leading-{index}")
        };
        item.push_child(
            row()
                .key(lane_key)
                .w(MENU_LEADING_LANE)
                .center_y()
                .child(content)
                .a11y_hidden(),
        );
    }
    item.push_child(
        winui_controls_core::winui_text(text, typeface.body, ink)
            .grow(1.0)
            .center_y(),
    );
    if let Some(shortcut) = shortcut {
        item.push_child(
            winui_controls_core::winui_text(
                shortcut,
                typeface.caption,
                theme.colors.text_secondary,
            )
            .ml(24.0)
            .a11y_hidden(),
        );
    }
    if trailing_chevron {
        let chevron_ink = if disabled {
            theme.colors.text_disabled
        } else {
            theme.colors.text_secondary
        };
        item.push_child(FluentIcon::ChevronRight.el(12.0, chevron_ink).ml(24.0));
    }
    item
}

fn separator_element(menu_key: &str, index: usize, theme: &WinUiTheme) -> El {
    el().key(format!("{menu_key}-separator-{index}"))
        .role("separator")
        .w_full()
        .h(1.0)
        .mx(-4.0)
        .my(1.0)
        .fill(theme.colors.divider_stroke_default)
}

/// WinUI 3 MenuFlyout builder.
///
/// Supports normal items, checkmark toggles, radio-dot items, cascading subitems, separators,
/// keyboard shortcut hints, disabled entries, anchored invocation, and absolute context-menu
/// invocation. The menu surface itself uses the standard flyout acrylic material, overlay
/// radius/stroke/elevation, and scale/fade entrance.
pub struct MenuFlyout<S: 'static> {
    theme: WinUiTheme,
    key: String,
    entries: Vec<MenuFlyoutEntry<S>>,
    side: Side,
    align: Align,
    gap: f32,
    compact: bool,
    light_dismiss: bool,
    close_on_invoke: bool,
    /// Whether this flyout is a cascade opened from a parent menu's subitem. Cascade
    /// surfaces treat the "back" arrow (Left in LTR, Right in RTL) as dismiss, returning
    /// focus to the parent through [`El::focus_return`].
    submenu: bool,
    on_dismiss: Option<Action<S>>,
}

impl<S: 'static> MenuFlyout<S> {
    pub fn new(theme: WinUiTheme) -> Self {
        Self {
            theme,
            key: "winui-menu-flyout".into(),
            entries: Vec::new(),
            side: Side::Bottom,
            align: Align::Start,
            gap: 4.0,
            compact: false,
            light_dismiss: true,
            close_on_invoke: true,
            submenu: false,
            on_dismiss: None,
        }
    }

    pub fn key(mut self, key: impl Into<String>) -> Self {
        self.key = key.into();
        self
    }

    pub fn entry(mut self, entry: MenuFlyoutEntry<S>) -> Self {
        self.entries.push(entry);
        self
    }

    pub fn entries(mut self, entries: impl IntoIterator<Item = MenuFlyoutEntry<S>>) -> Self {
        self.entries.extend(entries);
        self
    }

    pub fn item(
        self,
        key: impl Into<String>,
        text: impl Into<String>,
        on_press: impl Fn(&mut S) + 'static,
    ) -> Self {
        self.entry(MenuFlyoutEntry::item(key, text, on_press))
    }

    pub fn toggle(
        self,
        key: impl Into<String>,
        text: impl Into<String>,
        checked: bool,
        on_toggle: impl Fn(&mut S) + 'static,
    ) -> Self {
        self.entry(MenuFlyoutEntry::toggle(key, text, checked, on_toggle))
    }

    pub fn radio(
        self,
        key: impl Into<String>,
        text: impl Into<String>,
        selected: bool,
        on_select: impl Fn(&mut S) + 'static,
    ) -> Self {
        self.entry(MenuFlyoutEntry::radio(key, text, selected, on_select))
    }

    pub fn sub_item(
        self,
        key: impl Into<String>,
        text: impl Into<String>,
        on_hover_or_press: impl Fn(&mut S) + 'static,
    ) -> Self {
        self.entry(MenuFlyoutEntry::sub_item(key, text, on_hover_or_press))
    }

    pub fn separator(self) -> Self {
        self.entry(MenuFlyoutEntry::separator())
    }

    pub fn placement(mut self, side: Side, align: Align) -> Self {
        self.side = side;
        self.align = align;
        self
    }

    pub fn gap(mut self, gap: f32) -> Self {
        self.gap = gap;
        self
    }

    /// Uses the narrow MenuFlyoutItem padding (`11,4,11,5` in this workspace's contract).
    pub fn compact(mut self, compact: bool) -> Self {
        self.compact = compact;
        self
    }

    pub fn light_dismiss(mut self, enabled: bool) -> Self {
        self.light_dismiss = enabled;
        self
    }

    /// Controls whether item/toggle/radio invocation also requests menu dismissal.
    /// Cascading subitems never close the parent menu merely by opening their cascade.
    pub fn close_on_invoke(mut self, enabled: bool) -> Self {
        self.close_on_invoke = enabled;
        self
    }

    /// Marks this flyout as a submenu cascade: the back arrow (Left in LTR, Right in
    /// RTL) dismisses it like Escape, and `mount` hands focus back to its anchor.
    pub fn submenu(mut self, enabled: bool) -> Self {
        self.submenu = enabled;
        self
    }

    pub fn on_dismiss(mut self, on_dismiss: impl Fn(&mut S) + 'static) -> Self {
        self.on_dismiss = Some(action(on_dismiss));
        self
    }

    /// Element key of the first enabled, focusable entry — the target for
    /// `Tx::focus_when_shown` when the flyout opens from the keyboard. `None` when the
    /// menu has no enabled entries.
    pub fn initial_focus_key(&self) -> Option<String> {
        self.entries.iter().find_map(|entry| match entry {
            MenuFlyoutEntry::Item { key, disabled, .. }
            | MenuFlyoutEntry::Toggle { key, disabled, .. }
            | MenuFlyoutEntry::Radio { key, disabled, .. }
            | MenuFlyoutEntry::SubItem { key, disabled, .. }
                if !disabled =>
            {
                Some(key.clone())
            }
            _ => None,
        })
    }

    /// Builds the unpositioned menu surface for inline gallery previews.
    pub fn build_surface(self) -> El {
        let metrics = WinUiMetrics::default();
        let theme = self.theme;
        let key = self.key;
        let compact = self.compact;
        let close_on_invoke = self.close_on_invoke;
        let submenu = self.submenu;
        let on_dismiss = self.on_dismiss;

        let leading_lanes = self
            .entries
            .iter()
            .map(entry_leading_lanes)
            .max()
            .unwrap_or(0);
        let surface = surface_flyout_column(&theme)
            .key(key.clone())
            .transition(flyout_transition(self.side))
            .role("menu")
            .hit()
            .on_press(|_: &mut S| {})
            .self_start()
            .min_w(metrics.flyout_min_width)
            .max_w(metrics.flyout_max_width)
            .min_h(32.0)
            .max_h(metrics.flyout_max_height)
            .py(2.0);
        let mut items = col()
            .key(format!("{key}-items"))
            .w_full()
            .shrink()
            .min_h(0.0)
            .scroll(ScrollSpec::default());

        for (index, entry) in self.entries.into_iter().enumerate() {
            let element = match entry {
                MenuFlyoutEntry::Item {
                    key: entry_key,
                    text,
                    icon,
                    shortcut,
                    disabled,
                    on_press,
                } => {
                    let ink = if disabled {
                        theme.colors.text_disabled
                    } else {
                        theme.colors.text_primary
                    };
                    let leading = icon.map(|icon| icon.el(16.0, ink));
                    let leading = leading.map_or_else(MenuLeading::default, MenuLeading::icon);
                    menu_item_element(
                        &key,
                        entry_key,
                        text,
                        "menuitem",
                        leading,
                        leading_lanes,
                        shortcut,
                        false,
                        None,
                        None,
                        disabled,
                        compose_invoke(on_press, on_dismiss.clone(), close_on_invoke),
                        &theme,
                        compact,
                    )
                }
                MenuFlyoutEntry::Toggle {
                    key: entry_key,
                    text,
                    checked,
                    shortcut,
                    disabled,
                    on_toggle,
                } => {
                    let ink = if disabled {
                        theme.colors.text_disabled
                    } else {
                        theme.colors.text_primary
                    };
                    let leading = MenuLeading::check(
                        checked.then(|| FluentIcon::Checkmark.el(12.0, ink)),
                        None,
                    );
                    menu_item_element(
                        &key,
                        entry_key,
                        text,
                        "menuitemcheckbox",
                        leading,
                        leading_lanes,
                        shortcut,
                        false,
                        None,
                        Some(checked),
                        disabled,
                        compose_invoke(on_toggle, on_dismiss.clone(), close_on_invoke),
                        &theme,
                        compact,
                    )
                }
                MenuFlyoutEntry::Radio {
                    key: entry_key,
                    text,
                    selected,
                    disabled,
                    on_select,
                } => {
                    let dot_fill = if disabled {
                        theme.colors.text_disabled
                    } else {
                        theme.colors.text_primary
                    };
                    let leading = MenuLeading::check(
                        selected.then(|| {
                            canvas(Shape::new().rounded_rect([0.0, 0.0, 6.0, 6.0], 3.0, dot_fill))
                                .size(6.0, 6.0)
                                .a11y_hidden()
                        }),
                        None,
                    );
                    menu_item_element(
                        &key,
                        entry_key,
                        text,
                        "menuitemradio",
                        leading,
                        leading_lanes,
                        None,
                        false,
                        None,
                        Some(selected),
                        disabled,
                        compose_invoke(on_select, on_dismiss.clone(), close_on_invoke),
                        &theme,
                        compact,
                    )
                }
                MenuFlyoutEntry::SubItem {
                    key: entry_key,
                    text,
                    icon,
                    disabled,
                    on_hover_or_press,
                    submenu_focus,
                } => {
                    let ink = if disabled {
                        theme.colors.text_disabled
                    } else {
                        theme.colors.text_primary
                    };
                    let leading = icon.map(|icon| icon.el(16.0, ink));
                    let leading = leading.map_or_else(MenuLeading::default, MenuLeading::icon);
                    menu_item_element(
                        &key,
                        entry_key,
                        text,
                        "menuitem",
                        leading,
                        leading_lanes,
                        None,
                        true,
                        submenu_focus,
                        None,
                        disabled,
                        on_hover_or_press,
                        &theme,
                        compact,
                    )
                }
                MenuFlyoutEntry::Separator => separator_element(&key, index, &theme),
            };
            items.push_child(element);
        }

        // `role("menu")` + `focus_group` give WinUI's wrapping Up/Down/Home/End/typeahead
        // item navigation for free; the surface stays a Tab stop only so unpadded chrome
        // clicks give Escape a receiver (`tab_index(-1)`). Escape always dismisses; on a
        // cascade (`submenu`) the back arrow dismisses too, returning focus to the parent
        // through `focus_return` in `mount`.
        let surface = surface.child(items).focus_group();
        match on_dismiss {
            Some(dismiss) => surface.focusable(true).tab_index(-1).on_key(
                move |s: &mut S, ev: &KeyEvent, tx: &mut Tx| {
                    if ev.mods != Mods::default() || tx.key_repeat() {
                        return false;
                    }
                    let back = match tx.key_direction() {
                        Direction::Rtl => Key::Right,
                        _ => Key::Left,
                    };
                    if ev.key == Key::Escape || (submenu && ev.key == back) {
                        dismiss(s);
                        return true;
                    }
                    false
                },
            ),
            None => surface,
        }
    }

    /// Mounts a transparent light-dismiss layer and the menu anchored to `anchor_key`.
    pub fn mount(self, anchor_key: impl Into<String>, overlays: &mut OverlayLayer) {
        let key = self.key.clone();
        let side = self.side;
        let align = self.align;
        let gap = self.gap;
        let light_dismiss = self.light_dismiss;
        let on_dismiss = self.on_dismiss.clone();
        let surface = self.build_surface();

        // `focus_return` hands focus back to the trigger whenever the menu unmounts
        // while focus is inside it (Escape, light dismiss, item invoke).
        let anchor = anchor_key.into();
        let positioned = surface
            .anchored_fit(anchor.clone(), side, align, gap)
            .focus_return(anchor);
        if light_dismiss {
            overlays
                .push(light_dismiss_layer(format!("{key}-scrim"), on_dismiss).child(positioned));
        } else {
            overlays.push(positioned);
        }
    }

    /// Mounts a right-click/context menu at absolute window coordinates.
    pub fn mount_at(mut self, x: f32, y: f32, overlays: &mut OverlayLayer) {
        // Context menus always open downward from the point; keep the entrance
        // transition direction consistent with that placement.
        self.side = Side::Bottom;
        let key = self.key.clone();
        let light_dismiss = self.light_dismiss;
        let on_dismiss = self.on_dismiss.clone();
        let surface = self.build_surface();
        let point_anchor_key = format!("{key}-point-anchor");

        overlays.push(
            el().key(point_anchor_key.clone())
                .absolute(x, y)
                .size(0.0, 0.0)
                .a11y_hidden(),
        );
        let positioned = surface.anchored_fit(point_anchor_key, Side::Bottom, Align::Start, 0.0);
        if light_dismiss {
            overlays
                .push(light_dismiss_layer(format!("{key}-scrim"), on_dismiss).child(positioned));
        } else {
            overlays.push(positioned);
        }
    }
}
