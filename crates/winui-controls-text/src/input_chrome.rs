//! Shared chrome for WinUI 3 textual input controls.

use std::rc::Rc;

use rune::{
    Anim, Autofill, Color, Cursor, El, InputMode, Key, RichStyle, TextEdit, Tx, col, el, row, text,
    text_input,
};
use winui_icons::FluentIcon;
use winui_tokens::{FontPreference, WinUiMetrics, WinUiRadii, WinUiTheme};

use winui_controls_core::primitives::{
    ELEVATION_FILL_INSET, FOCUS_VISUAL_MARGIN, FOCUS_VISUAL_PRIMARY_THICKNESS,
    FOCUS_VISUAL_SECONDARY_THICKNESS, control_micro_motion,
};

use super::caret::caret_ink;
use super::resolve_typeface;

pub(crate) type EditAccess<S> = Rc<dyn for<'a> Fn(&'a mut S) -> &'a mut TextEdit>;
pub(crate) type TxCallback<S> = Rc<dyn Fn(&mut S, &mut Tx)>;
pub(crate) type InputKeyCallback<S> = Rc<dyn Fn(&mut S, &rune::KeyEvent, &mut Tx) -> bool>;
pub(crate) type FocusWithinCallback<S> = Rc<dyn Fn(&mut S, bool, &mut Tx)>;

fn text_control_inset_fill(fill_child: El, radius: f32) -> El {
    fill_child
        .pin(
            Some(ELEVATION_FILL_INSET),
            Some(ELEVATION_FILL_INSET),
            Some(4.0 / 3.0 + 0.001),
            Some(4.0 / 3.0 + 0.001),
        )
        .corners([(radius - ELEVATION_FILL_INSET).max(0.0); 4])
}

pub(crate) fn text_control_border_widths(disabled: bool) -> [f32; 4] {
    // XAML pixel-rounds the one-dip text-control border to two device px at
    // 150% scale, while Rune's CSS-like border width floors device pixels.
    // Four-thirds dips keeps the same rendered width at common 100-200% scales.
    let width = 4.0 / 3.0;
    if disabled {
        [width; 4]
    } else {
        [width, width, 0.0, width]
    }
}

/// Shared visual/interaction anatomy of TextBox, PasswordBox, NumberBox,
/// AutoSuggestBox, and RichEditBox.
pub(crate) struct TextControl<S: 'static> {
    pub key: String,
    pub edit: TextEdit,
    pub fonts: Option<FontPreference>,
    pub header: Option<String>,
    pub description: Option<String>,
    pub placeholder: Option<String>,
    pub width: Option<f32>,
    pub min_width: f32,
    pub min_height: Option<f32>,
    pub multiline: bool,
    pub focused: bool,
    pub disabled: bool,
    pub read_only: bool,
    pub required: bool,
    pub clear_button: bool,
    pub always_show_clear_button: bool,
    pub input_mode: InputMode,
    pub autofill: Option<Autofill>,
    pub secure: bool,
    pub revealed: bool,
    pub spellcheck: Option<bool>,
    pub rich_style: Option<RichStyle>,
    pub trailing: Vec<El>,
    pub on_edit: Option<EditAccess<S>>,
    pub submit_handlers: Vec<TxCallback<S>>,
    pub input_change_handlers: Vec<TxCallback<S>>,
    pub input_key_handlers: Vec<InputKeyCallback<S>>,
    pub on_focus_within: Option<FocusWithinCallback<S>>,
    pub on_clear: Option<TxCallback<S>>,
    pub a11y_label: Option<String>,
    pub active_descendant: Option<String>,
    pub external_caret: bool,
}

impl<S: 'static> TextControl<S> {
    pub fn new(key: impl Into<String>, edit: &TextEdit) -> Self {
        let metrics = WinUiMetrics::default();
        Self {
            key: key.into(),
            edit: edit.clone(),
            fonts: None,
            header: None,
            description: None,
            placeholder: None,
            width: None,
            min_width: metrics.text_control_min_width,
            min_height: None,
            multiline: false,
            focused: false,
            disabled: false,
            read_only: false,
            required: false,
            clear_button: false,
            always_show_clear_button: false,
            input_mode: InputMode::Text,
            autofill: None,
            secure: false,
            revealed: false,
            spellcheck: None,
            rich_style: None,
            trailing: Vec::new(),
            on_edit: None,
            submit_handlers: Vec::new(),
            input_change_handlers: Vec::new(),
            input_key_handlers: Vec::new(),
            on_focus_within: None,
            on_clear: None,
            a11y_label: None,
            active_descendant: None,
            external_caret: false,
        }
    }

    pub fn build(self, theme: &WinUiTheme) -> El {
        let metrics = WinUiMetrics::for_mode(theme.mode);
        let radii = WinUiRadii::default();
        let typeface = resolve_typeface(self.fonts, theme);
        let key = self.key;
        let disabled = self.disabled;
        let focused = (self.focused || self.edit.focused) && !disabled;
        let high_contrast = theme.mode.is_high_contrast();

        let text_color = if disabled {
            theme.colors.text_disabled
        } else {
            theme.colors.text_primary
        };
        let placeholder_color = if disabled {
            theme.colors.text_disabled
        } else {
            theme.colors.text_secondary
        };
        // `AccentFillColorSelectedTextBackgroundBrush` is the opaque
        // `SystemAccentColor` in both normal themes: WinUI paints the selection
        // highlight as a solid accent band, not a translucent wash. Rune
        // alpha-blends whatever color is passed to `.caret`, so the brush is
        // used verbatim; attenuating it (the earlier 45% alpha) only
        // approximated the native look on light themes.
        let selection_color = theme.colors.accent_fill_selected_text_background;

        let mut trailing = Vec::new();
        let show_clear = self.clear_button
            && !self.multiline
            && !self.edit.text.is_empty()
            && !disabled
            && !self.read_only
            && (focused || self.always_show_clear_button);
        if show_clear && let Some(access) = self.on_edit.clone() {
            let on_clear = self.on_clear.clone();
            let clear_press: TxCallback<S> = Rc::new(move |s: &mut S, tx: &mut Tx| {
                access(s).clear();
                if let Some(on_clear) = &on_clear {
                    on_clear(s, tx);
                }
            });
            trailing.push(clear_text_button(
                format!("{key}-clear"),
                theme,
                clear_press,
            ));
        }
        trailing.extend(self.trailing);

        let caret_color = if self.external_caret {
            Color::TRANSPARENT
        } else {
            caret_ink(theme)
        };

        let mut input = text_input(&self.edit, typeface.body)
            .key(format!("{key}-input"))
            .color(text_color)
            .caret(caret_color, selection_color)
            .read_only(disabled || self.read_only)
            .input_mode(self.input_mode)
            .grow(1.0)
            .min_w(0.0)
            .pl(11.0)
            .pr(7.0)
            .pt(5.0)
            .pb(6.0)
            .disabled(disabled)
            .required(self.required);

        if !self.multiline {
            input = input.single_line();
        }
        if let Some(placeholder) = self.placeholder {
            input = input.placeholder(placeholder, placeholder_color);
        }
        if self.secure {
            input = input.secure().revealed(self.revealed);
        }
        if let Some(autofill) = self.autofill {
            input = input.autofill(autofill);
        }
        if let Some(spellcheck) = self.spellcheck {
            input = input.spellcheck(spellcheck);
        }
        if let Some(rich_style) = self.rich_style {
            input = input.rich_style(rich_style);
        }
        if !disabled {
            // The visible fill is a pinned background sibling of the content row, so hit-test
            // occlusion keeps the pointer's hover from ever reaching it (rune lights the hit
            // element, its ancestors and its descendants; the fill is none of those). Sharing
            // this key with the editor lights the fill exactly while the pointer is over the
            // input's box: padding strips count geometrically, while the clear, reveal, query
            // and spin buttons keep their isolated hover because the editor is not under the
            // pointer there.
            input = input.hover_group_shared(format!("{key}-input-hover"));
        }
        let label = self
            .a11y_label
            .or_else(|| self.header.clone())
            .or_else(|| self.description.clone());
        if let Some(label) = label {
            input = input.label(label);
        }
        if let Some(active_descendant) = self.active_descendant {
            input = input.active_descendant(active_descendant);
        }
        if let Some(description) = self.description.clone() {
            input = input.description(description);
        }
        let edit_access = self.on_edit.clone();
        if let Some(access) = self.on_edit {
            input = input.on_edit(move |s: &mut S| access(s));
        }
        if !self.submit_handlers.is_empty() {
            let handlers = self.submit_handlers;
            input = input.on_submit(move |s: &mut S, tx: &mut Tx| {
                for handler in &handlers {
                    handler(s, tx);
                }
            });
        }
        let input_change_handlers = self.input_change_handlers.clone();
        if !self.input_change_handlers.is_empty() {
            let handlers = self.input_change_handlers;
            input = input.on_input_change(move |s: &mut S, tx: &mut Tx| {
                for handler in &handlers {
                    handler(s, tx);
                }
            });
        }
        if self.multiline || !self.input_key_handlers.is_empty() {
            let handlers = self.input_key_handlers;
            let multiline = self.multiline;
            input = input.on_input_key(move |s: &mut S, ev: &rune::KeyEvent, tx: &mut Tx| {
                if handlers.iter().any(|handler| handler(s, ev, tx)) {
                    return true;
                }
                if multiline
                    && ev.key == Key::Enter
                    && !ev.mods.shift
                    && !ev.mods.alt
                    && !ev.mods.ctrl
                    && !ev.mods.cmd
                    && let Some(access) = &edit_access
                {
                    access(s).insert("\n");
                    for handler in &input_change_handlers {
                        handler(s, tx);
                    }
                    return true;
                }
                false
            });
        }

        let fill = if disabled {
            theme.colors.control_fill_disabled
        } else {
            theme.colors.control_fill_default
        };
        let focus_opacity = if focused { 1.0 } else { 0.0 };
        let mut frame = control_micro_motion(
            row()
                .key(key.clone())
                .min_w(self.min_width)
                .min_h(self.min_height.unwrap_or(if self.multiline {
                    64.0
                } else {
                    metrics.text_control_min_height
                }))
                .w_full()
                .radius(radii.control)
                .clip_rounded(radii.control)
                .hover_group(),
        );
        // XAML's `BackgroundSizing=InnerBorderEdge` keeps the translucent input
        // fill out from under the border ring. That makes the ring composite
        // directly over the card/page behind the control, which is visible in
        // the native captures as darker/lighter edge colors than a CSS-style
        // border-over-fill would produce.
        let mut rest_fill = el().key(format!("{key}-fill")).fill(fill).a11y_hidden();
        if !disabled {
            rest_fill = control_micro_motion(
                rest_fill
                    .hover_fill(theme.colors.control_fill_secondary)
                    .press_fill(theme.colors.control_fill_secondary)
                    .hover_group_shared(format!("{key}-input-hover"))
                    .group_focus_within(key.clone())
                    .group_opacity(1.0 - focus_opacity, 0.0)
                    .opacity_motion(Anim::INSTANT)
                    .group_motion(Anim::INSTANT, Anim::INSTANT),
            );
        }
        frame.push_child(text_control_inset_fill(rest_fill, radii.control));

        if !disabled {
            let focus_fill = el()
                .key(format!("{key}-focus-fill"))
                .fill(theme.colors.control_fill_input_active)
                .group_focus_within(key.clone())
                .group_opacity(focus_opacity, 1.0)
                .opacity_motion(Anim::INSTANT)
                .group_motion(Anim::INSTANT, Anim::INSTANT)
                .a11y_hidden();
            frame.push_child(text_control_inset_fill(focus_fill, radii.control));
        }

        let mut content = control_micro_motion(
            row()
                .key(format!("{key}-content"))
                .grow(1.0)
                .self_stretch()
                .min_w(0.0)
                .min_h(0.0)
                .fill(Color::TRANSPARENT)
                .hover_alone()
                .focus_within_flat(),
        );
        content = if self.multiline {
            content.items_start()
        } else {
            content.items_center()
        };
        content.push_child(input);
        for item in trailing {
            content.push_child(item);
        }
        frame.push_child(content);

        if high_contrast {
            let (width, color) = if disabled {
                (1.0, theme.colors.control_aa_stroke_disabled)
            } else if focused {
                (2.0, theme.colors.control_aa_stroke_default)
            } else {
                (1.0, theme.colors.control_aa_stroke_default)
            };
            frame.push_child(
                el().key(format!("{key}-border"))
                    .pin(Some(0.0), Some(0.0), Some(0.0), Some(0.0))
                    .radius(radii.control)
                    .border(width, color)
                    .a11y_hidden(),
            );
        } else {
            if !disabled {
                // The bottom bands are per-side borders on a pinned full-frame
                // element, not rectangular strips: the strip geometry was
                // clipped by the frame's rounded corners, while WinUI's
                // `TextControlBorderThemeThickness` (rest `1,1,1,1`, focused
                // `1,1,1,2`) bends the bottom stroke around the control radius.
                // Zero-width sides paint nothing, so only the bottom edge of
                // the rounded border ring is visible.
                frame.push_child(
                    el().key(format!("{key}-elevation-bottom"))
                        .pin(Some(0.0), Some(0.0), Some(0.0), Some(0.0))
                        .radius(radii.control)
                        .border_sides(
                            [0.0, 0.0, 4.0 / 3.0, 0.0],
                            theme.colors.control_strong_stroke_default,
                        )
                        .a11y_hidden(),
                );
                frame.push_child(
                    el().key(format!("{key}-focus-bar"))
                        .pin(Some(0.0), Some(0.0), Some(0.0), Some(0.0))
                        .radius(radii.control)
                        .border_sides(
                            [
                                0.0,
                                0.0,
                                metrics.text_control_focused_bottom_border_thickness,
                                0.0,
                            ],
                            theme.colors.accent_fill_default,
                        )
                        .group_focus_within(key.clone())
                        .group_opacity(focus_opacity, 1.0)
                        .opacity_motion(Anim::INSTANT)
                        .group_motion(Anim::INSTANT, Anim::INSTANT)
                        .a11y_hidden(),
                );
            }
            frame.push_child(
                el().key(format!("{key}-border"))
                    .pin(Some(0.0), Some(0.0), Some(0.0), Some(0.0))
                    .radius(radii.control)
                    .border_sides(
                        text_control_border_widths(disabled),
                        theme.colors.control_stroke_default,
                    )
                    .a11y_hidden(),
            );
        }

        if let Some(on_focus_within) = self.on_focus_within {
            frame = frame.on_focus_within_change(move |s: &mut S, within, tx: &mut Tx| {
                on_focus_within(s, within, tx)
            });
        }

        // WinUI's keyboard focus visual is a two-stroke band outside the control's
        // border box: a 2 px primary stroke outboard and a 1 px secondary stroke
        // against the edge, inside the `FocusVisualMargin` band. Focus lands on the
        // inner input element, so the strokes gate on its key (`focus_ring_for`)
        // rather than on focus-within, and they live on an unclipped wrapper
        // because `frame`'s `clip_rounded` would cut the out-of-bounds band.
        // Pointer focus shows no band, matching WinUI's Reveal focus visuals; the
        // accent bottom bar below still appears on any focus. High contrast uses
        // the same two-stroke focus visual as the normal themes (its brushes
        // resolve to system window-text/window colors), so the band is not
        // suppressed there; the uniform 2 px focused control border above is
        // the high-contrast-specific part.
        let mut chrome = el()
            .key(format!("{key}-chrome"))
            .role("none")
            .w_full()
            .min_w(self.min_width)
            .child(frame);
        if !disabled {
            let input_key = format!("{key}-input");
            let inset = FOCUS_VISUAL_MARGIN - FOCUS_VISUAL_PRIMARY_THICKNESS;
            chrome = chrome
                .focus_ring_for(
                    input_key.clone(),
                    FOCUS_VISUAL_PRIMARY_THICKNESS,
                    inset,
                    theme.colors.focus_stroke_outer,
                )
                .focus_ring_radius(radii.control + FOCUS_VISUAL_MARGIN);
            chrome.push_child(
                el().key(format!("{key}-focus-inner"))
                    .pin(Some(-inset), Some(-inset), Some(-inset), Some(-inset))
                    .focus_ring_for(
                        input_key,
                        FOCUS_VISUAL_SECONDARY_THICKNESS,
                        -FOCUS_VISUAL_SECONDARY_THICKNESS,
                        theme.colors.focus_stroke_inner,
                    )
                    .focus_ring_radius(radii.control + inset)
                    .a11y_hidden(),
            );
        }

        let mut root = col().key(format!("{key}-root"));
        root = if let Some(width) = self.width {
            root.w(width)
        } else {
            root.w_full()
        };
        if let Some(header) = self.header {
            root.push_child(
                text(header)
                    .key(format!("{key}-header"))
                    .font(typeface.body)
                    .color(if disabled {
                        theme.colors.text_disabled
                    } else {
                        theme.colors.text_primary
                    })
                    .mb(metrics.text_control_header_bottom_margin),
            );
        }
        root.push_child(chrome);
        if let Some(description) = self.description {
            root.push_child(
                text(description)
                    .key(format!("{key}-description"))
                    .font(typeface.caption)
                    .color(if disabled {
                        theme.colors.text_disabled
                    } else {
                        theme.colors.text_secondary
                    })
                    .mt(4.0),
            );
        }
        root
    }
}

fn clear_text_button<S: 'static>(
    key: impl Into<String>,
    theme: &WinUiTheme,
    on_press: TxCallback<S>,
) -> El {
    control_micro_motion(
        el().key(key)
            .role("button")
            .label("Clear text")
            .w(30.0)
            .self_stretch()
            .my(4.0)
            .mr(4.0)
            .center()
            .radius(3.0)
            .fill(Color::TRANSPARENT)
            .focus_ring(2.0, 1.0, theme.colors.focus_stroke_outer)
            .focus_ring_radius(5.0)
            .hit()
            .focusable(true)
            .cursor(Cursor::Pointer)
            .preserve_focus_on_press(true)
            .hover_alone()
            .hover_fill(theme.colors.subtle_fill_secondary)
            .press_fill(theme.colors.subtle_fill_tertiary)
            .on_press_tx(move |s: &mut S, tx: &mut Tx| on_press(s, tx))
            .child(FluentIcon::Dismiss.el(12.0, theme.colors.text_secondary)),
    )
}

/// A small transparent WinUI button used for clear, reveal, query, and spin actions.
pub(crate) fn subtle_icon_button<S: 'static>(
    key: impl Into<String>,
    icon: FluentIcon,
    icon_size: f32,
    width: f32,
    height: f32,
    theme: &WinUiTheme,
    enabled: bool,
    label: impl Into<String>,
    on_press: Option<TxCallback<S>>,
) -> El {
    let ink = if enabled {
        theme.colors.text_secondary
    } else {
        theme.colors.text_disabled
    };
    let key = key.into();
    let mut button = el()
        .key(key.clone())
        .role("button")
        .label(label)
        .size(width, height)
        .center()
        .radius(3.0)
        .fill(Color::TRANSPARENT)
        .focus_ring(2.0, 1.0, theme.colors.focus_stroke_outer)
        .focus_ring_radius(5.0)
        .child(icon.el(icon_size, ink).key(format!("{key}-icon")));
    if enabled {
        button = button
            .hit()
            .focusable(true)
            .cursor(Cursor::Pointer)
            .preserve_focus_on_press(true)
            .hover_alone()
            .hover_fill(theme.colors.subtle_fill_secondary)
            .press_fill(theme.colors.subtle_fill_tertiary);
        if let Some(on_press) = on_press {
            button = button.on_press_tx(move |s: &mut S, tx: &mut Tx| on_press(s, tx));
        }
    } else {
        button = button.disabled(true).focusable(false);
    }
    control_micro_motion(button)
}
