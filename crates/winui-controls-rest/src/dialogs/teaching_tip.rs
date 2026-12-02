//! WinUI 3 TeachingTip with hero content, close affordance, actions, and directional tail.

use rune::{
    Align, Cursor, El, LineCap, ScrollSpec, Shape, Side, Spring, SpringPair, Transition, canvas,
    col, el, row,
};
use winui_icons::FluentIcon;
use winui_tokens::{ElevationLevel, WinUiMetrics, WinUiTheme};

use winui_controls_core::{
    ControlState, IconSource, OverlayLayer, apply_control_state, apply_elevation_shadow,
    apply_focus_visual,
};

use super::{Action, ButtonVisual, action, escape_dismiss, light_dismiss_layer, winui_button};

fn close_x<S: 'static>(key: String, theme: &WinUiTheme, on_close: Action<S>) -> El {
    let size = WinUiMetrics::default().teachingtip_alternate_close_button_size;
    let button = el()
        .key(key)
        .role("button")
        .label("Close")
        .focusable(true)
        .press_on_return()
        .hit()
        .cursor(Cursor::Pointer)
        .size(size, size)
        .center()
        .radius(4.0);
    let button = apply_control_state(
        button,
        ControlState::Rest,
        theme.colors.subtle_fill_transparent,
        theme.colors.subtle_fill_secondary,
        theme.colors.subtle_fill_tertiary,
        theme.colors.subtle_fill_transparent,
    );
    apply_focus_visual(button, theme, 4.0)
        .on_press(move |s: &mut S| on_close(s))
        .child(FluentIcon::Dismiss.el(16.0, theme.colors.text_primary))
}

fn tail_shape(side: Side, fill: rune::Color, stroke: rune::Color) -> El {
    let (size, fill_points, stroke_points): ((f32, f32), Vec<[f32; 2]>, Vec<[f32; 2]>) = match side
    {
        Side::Top => (
            (20.0, 10.0),
            vec![[10.0, 0.0], [20.0, 10.0], [0.0, 10.0]],
            vec![[0.0, 10.0], [10.0, 0.0], [20.0, 10.0]],
        ),
        Side::Bottom => (
            (20.0, 10.0),
            vec![[0.0, 0.0], [20.0, 0.0], [10.0, 10.0]],
            vec![[0.0, 0.0], [10.0, 10.0], [20.0, 0.0]],
        ),
        Side::Left => (
            (10.0, 20.0),
            vec![[0.0, 10.0], [10.0, 0.0], [10.0, 20.0]],
            vec![[10.0, 0.0], [0.0, 10.0], [10.0, 20.0]],
        ),
        Side::Right => (
            (10.0, 20.0),
            vec![[0.0, 0.0], [10.0, 10.0], [0.0, 20.0]],
            vec![[0.0, 0.0], [10.0, 10.0], [0.0, 20.0]],
        ),
    };
    canvas(Shape::new().fill(fill_points, fill).stroke_with(
        stroke_points,
        false,
        1.0,
        LineCap::Round,
        stroke,
    ))
    .size(size.0, size.1)
    .a11y_hidden()
}

fn attach_tail(card: El, side: Side, fill: rune::Color, stroke: rune::Color, key: &str) -> El {
    let tail = tail_shape(side, fill, stroke).key(format!("{key}-tail"));
    match side {
        Side::Top => col().items_center().child(tail).child(card.mt(-1.0)),
        Side::Bottom => col().items_center().child(card).child(tail.mt(-1.0)),
        Side::Left => row().center_y().child(tail).child(card.ml(-1.0)),
        Side::Right => row().center_y().child(card).child(tail.ml(-1.0)),
    }
}

/// WinUI 3 TeachingTip builder.
///
/// Width is constrained to WinUI's 320–336 px range. The card uses the solid tertiary flyout
/// surface (the non-transient TeachingTip surface), 8 px overlay corners, the default surface
/// stroke and flyout elevation, optional edge-to-edge hero content, a 16 px Dismiss close glyph,
/// BodyStrong title, secondary Body subtitle, and right-aligned standard/accent action buttons.
pub struct TeachingTip<S: 'static> {
    theme: WinUiTheme,
    key: String,
    width: f32,
    hero_content: Option<El>,
    icon: Option<IconSource>,
    title: Option<String>,
    subtitle: Option<String>,
    action_button: Option<(String, Action<S>)>,
    close_button: Option<(String, Action<S>)>,
    on_close: Option<Action<S>>,
    tail: Option<Side>,
    side: Side,
    align: Align,
    gap: f32,
    light_dismiss: bool,
}

impl<S: 'static> TeachingTip<S> {
    pub fn new(theme: WinUiTheme) -> Self {
        Self {
            theme,
            key: "winui-teaching-tip".into(),
            width: 320.0,
            hero_content: None,
            icon: None,
            title: None,
            subtitle: None,
            action_button: None,
            close_button: None,
            on_close: None,
            tail: None,
            side: Side::Bottom,
            align: Align::Center,
            gap: 4.0,
            light_dismiss: false,
        }
    }

    pub fn key(mut self, key: impl Into<String>) -> Self {
        self.key = key.into();
        self
    }

    /// Requested width, clamped into WinUI's exact 320–336 px TeachingTip range.
    pub fn width(mut self, width: f32) -> Self {
        self.width = width.clamp(320.0, 336.0);
        self
    }

    /// Edge-to-edge top banner content. Supplying a fixed-height visual is recommended.
    pub fn hero_content(mut self, content: El) -> Self {
        self.hero_content = Some(content);
        self
    }

    pub fn icon(mut self, icon: IconSource) -> Self {
        self.icon = Some(icon);
        self
    }

    pub fn title(mut self, title: impl Into<String>) -> Self {
        self.title = Some(title.into());
        self
    }

    pub fn subtitle(mut self, subtitle: impl Into<String>) -> Self {
        self.subtitle = Some(subtitle.into());
        self
    }

    /// Rightmost accent action button.
    pub fn action_button(
        mut self,
        label: impl Into<String>,
        on_press: impl Fn(&mut S) + 'static,
    ) -> Self {
        self.action_button = Some((label.into(), action(on_press)));
        self
    }

    /// Standard button placed before the accent action in the bottom button row.
    pub fn close_button(
        mut self,
        label: impl Into<String>,
        on_press: impl Fn(&mut S) + 'static,
    ) -> Self {
        self.close_button = Some((label.into(), action(on_press)));
        self
    }

    /// Callback for the top-right Dismiss affordance and optional light dismiss.
    pub fn on_close(mut self, on_close: impl Fn(&mut S) + 'static) -> Self {
        self.on_close = Some(action(on_close));
        self
    }

    /// Adds a triangular tail on the given side of the card.
    pub fn tail(mut self, side: Side) -> Self {
        self.tail = Some(side);
        self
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

    pub fn light_dismiss(mut self, enabled: bool) -> Self {
        self.light_dismiss = enabled;
        self
    }

    /// Builds the non-modal TeachingTip card for inline previews.
    pub fn build_card(self) -> El {
        let theme = self.theme;
        let metrics = WinUiMetrics::default();
        let typeface = theme.typeface();
        let surface_color = theme.colors.solid_bg_tertiary;

        let mut card = col()
            .key(self.key.clone())
            .role("dialog")
            .label(self.title.clone().unwrap_or_else(|| "Teaching tip".into()))
            .self_start()
            .w(self.width)
            .min_w(metrics.teachingtip_min_width)
            .max_w(metrics.teachingtip_max_width)
            .min_h(metrics.teachingtip_min_height)
            .max_h(metrics.teachingtip_max_height)
            .radius(8.0)
            .fill(surface_color)
            .border(1.0, theme.colors.surface_stroke_default)
            .hit()
            .on_press(|_: &mut S| {})
            .transition(
                Transition::opacity()
                    .combined(Transition::scale(0.96))
                    .springs(SpringPair::new(
                        Spring::new(0.25, 0.0),
                        Spring::new(0.167, 0.0),
                    )),
            );
        card = apply_elevation_shadow(card, &theme, ElevationLevel::Flyout);

        if let Some(hero) = self.hero_content {
            card.push_child(
                el().key(format!("{}-hero", self.key))
                    .w_full()
                    .clip_corners([8.0, 8.0, 0.0, 0.0])
                    .child(hero),
            );
        }

        let mut text_column = col().grow(1.0).gap(4.0);
        if let Some(title) = self.title {
            text_column.push_child(
                winui_controls_core::winui_text(
                    title,
                    typeface.body_strong,
                    theme.colors.text_primary,
                )
                .key(format!("{}-title", self.key))
                .wrap(),
            );
        }
        if let Some(subtitle) = self.subtitle {
            text_column.push_child(
                winui_controls_core::winui_text(
                    subtitle,
                    typeface.body,
                    theme.colors.text_secondary,
                )
                .key(format!("{}-subtitle", self.key))
                .wrap(),
            );
        }

        let mut heading = row().w_full().center_y().gap(8.0).pr(32.0);
        if let Some(icon) = self.icon {
            heading.push_child(
                el().size(20.0, 20.0)
                    .center()
                    .child(icon.el(16.0, theme.colors.text_primary)),
            );
        }
        heading.push_child(text_column);

        let mut content = col()
            .key(format!("{}-content", self.key))
            .w_full()
            .shrink()
            .min_h(0.0)
            .scroll(ScrollSpec::default())
            .padding(metrics.teachingtip_content_margin)
            .child(heading);

        if self.close_button.is_some() || self.action_button.is_some() {
            let mut buttons = row()
                .key(format!("{}-buttons", self.key))
                .w_full()
                .mt(metrics.teachingtip_button_panel_top_margin)
                .gap(8.0)
                .justify_end();
            if let Some((label, on_press)) = self.close_button {
                buttons.push_child(winui_button(
                    format!("{}-close-command", self.key),
                    label,
                    &theme,
                    ButtonVisual::Standard,
                    on_press,
                ));
            }
            if let Some((label, on_press)) = self.action_button {
                buttons.push_child(winui_button(
                    format!("{}-action", self.key),
                    label,
                    &theme,
                    ButtonVisual::Accent,
                    on_press,
                ));
            }
            content.push_child(buttons);
        }
        card.push_child(content);

        let on_close = self
            .on_close
            .unwrap_or_else(|| std::rc::Rc::new(|_: &mut S| {}));
        card.push_child(
            close_x(format!("{}-dismiss", self.key), &theme, on_close).pin(
                None,
                Some(4.0),
                Some(4.0),
                None,
            ),
        );

        if let Some(tail) = self.tail {
            attach_tail(
                card,
                tail,
                surface_color,
                theme.colors.surface_stroke_default,
                &self.key,
            )
        } else {
            card
        }
    }

    /// Mounts the tip anchored to `anchor_key`; optionally includes transparent light-dismiss.
    pub fn mount(self, anchor_key: impl Into<String>, overlays: &mut OverlayLayer) {
        let key = self.key.clone();
        let side = self.side;
        let align = self.align;
        let gap = self.gap;
        let light_dismiss = self.light_dismiss;
        let on_close = self.on_close.clone();
        let card = self.build_card();
        let card = if light_dismiss {
            escape_dismiss(card, on_close.clone())
        } else {
            card
        };

        let positioned = card.anchored_fit(anchor_key.into(), side, align, gap);
        if light_dismiss {
            overlays.push(light_dismiss_layer(format!("{key}-scrim"), on_close).child(positioned));
        } else {
            overlays.push(positioned);
        }
    }
}
