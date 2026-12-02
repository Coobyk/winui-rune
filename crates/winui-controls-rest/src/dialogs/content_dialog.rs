//! WinUI 3 `ContentDialog` with the two-zone content/command-bar anatomy.

use rune::{Color, Effect, El, ScrollSpec, Spring, SpringPair, Transition, col, el, row};
use winui_tokens::{ElevationLevel, WinUiMetrics, WinUiTheme};

use winui_controls_core::{OverlayLayer, apply_elevation_shadow};

use super::{Action, ButtonVisual, action, winui_button};

/// Which ContentDialog button receives accent styling and Return-key default activation.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum DefaultButton {
    #[default]
    None,
    Primary,
    Secondary,
    Close,
}

/// How the command-bar buttons are arranged.
///
/// WinUI's template uses flexible star columns. `End` is also provided for narrow inline
/// gallery previews that mirror the North Star composition.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum DialogButtonLayout {
    #[default]
    Equal,
    End,
}

/// Dialog body content: either simple wrapped body text or an arbitrary element tree.
pub enum ContentDialogBody {
    Text(String),
    Element(El),
}

type DialogButton<S> = (String, Action<S>);

/// WinUI 1.8 `ContentDialogOpenCloseThemeTransition` (generic.xaml `DialogShowing` /
/// `DialogHidden` storyboards): on open the dialog scales 1.05 → 1.0 over
/// `ControlNormalAnimationDuration` (250 ms) on the FastOutSlowIn spline while opacity
/// fades 0 → 1 over `ControlFasterAnimationDuration` (83 ms); on hide the scale runs
/// 1.0 → 1.05 over 167 ms and opacity fades back over 83 ms. Springs approximate the
/// splines; `opacity_window` compresses each fade into its native duration.
fn dialog_transition() -> Transition {
    Transition {
        insertion: Effect {
            opacity: 0.0,
            scale: 1.05,
            opacity_window: (0.0, 0.33),
            ..Effect::IDENTITY
        },
        removal: Effect {
            opacity: 0.0,
            scale: 1.05,
            opacity_window: (0.5, 1.0),
            ..Effect::IDENTITY
        },
        pop_layout: true,
        springs: SpringPair::new(Spring::new(0.25, 0.0), Spring::new(0.167, 0.0)),
    }
}

/// The smoke/dim layer fades with the dialog's opacity component (`s_OpacityChangeDuration`,
/// 83 ms linear both ways in the native `ContentDialogOpenCloseThemeTransition`).
fn smoke_transition() -> Transition {
    Transition::opacity().springs(SpringPair::new(
        Spring::new(0.083, 0.0),
        Spring::new(0.083, 0.0),
    ))
}

/// Pixel-faithful WinUI 3 ContentDialog builder.
///
/// The card uses a 320–548 px width, 184–756 px height, 8 px overlay radius, 1 px surface
/// stroke, dialog elevation, 24 px content/command padding, a 1 px divider, and WinUI's
/// standard/accent button styles. `build_card` is inline and non-modal; `mount` centers the
/// same card over WinUI smoke in an [`OverlayLayer`] and makes it modal.
pub struct ContentDialog<S: 'static> {
    theme: WinUiTheme,
    key: String,
    title: Option<String>,
    body: Option<ContentDialogBody>,
    primary: Option<DialogButton<S>>,
    secondary: Option<DialogButton<S>>,
    close: Option<DialogButton<S>>,
    default_button: DefaultButton,
    button_layout: DialogButtonLayout,
    light_dismiss: bool,
    on_dismiss: Option<Action<S>>,
}

impl<S: 'static> ContentDialog<S> {
    pub fn new(theme: WinUiTheme) -> Self {
        Self {
            theme,
            key: "winui-content-dialog".into(),
            title: None,
            body: None,
            primary: None,
            secondary: None,
            close: None,
            default_button: DefaultButton::None,
            button_layout: DialogButtonLayout::Equal,
            light_dismiss: true,
            on_dismiss: None,
        }
    }

    pub fn key(mut self, key: impl Into<String>) -> Self {
        self.key = key.into();
        self
    }

    pub fn title(mut self, title: impl Into<String>) -> Self {
        self.title = Some(title.into());
        self
    }

    /// Sets simple wrapped body text in WinUI Body (14/20) typography.
    pub fn body(mut self, body: impl Into<String>) -> Self {
        self.body = Some(ContentDialogBody::Text(body.into()));
        self
    }

    /// Sets arbitrary body content. The caller owns styling of custom content.
    pub fn content(mut self, content: El) -> Self {
        self.body = Some(ContentDialogBody::Element(content));
        self
    }

    pub fn primary_button(
        mut self,
        label: impl Into<String>,
        on_press: impl Fn(&mut S) + 'static,
    ) -> Self {
        self.primary = Some((label.into(), action(on_press)));
        self
    }

    pub fn secondary_button(
        mut self,
        label: impl Into<String>,
        on_press: impl Fn(&mut S) + 'static,
    ) -> Self {
        self.secondary = Some((label.into(), action(on_press)));
        self
    }

    pub fn close_button(
        mut self,
        label: impl Into<String>,
        on_press: impl Fn(&mut S) + 'static,
    ) -> Self {
        self.close = Some((label.into(), action(on_press)));
        self
    }

    pub fn default_button(mut self, default_button: DefaultButton) -> Self {
        self.default_button = default_button;
        self
    }

    pub fn button_layout(mut self, layout: DialogButtonLayout) -> Self {
        self.button_layout = layout;
        self
    }

    /// Enables or disables dismissal by a press outside the dialog when mounted.
    ///
    /// Escape is controlled by the modal close affordance instead: when [`Self::on_dismiss`] is
    /// installed, Escape requests that close regardless of this flag. The callback performs the
    /// actual state transition; this method only controls outside-click dismissal.
    pub fn light_dismiss(mut self, enabled: bool) -> Self {
        self.light_dismiss = enabled;
        self
    }

    /// Callback requested by Escape or a press on the smoke backdrop while mounted.
    pub fn on_dismiss(mut self, on_dismiss: impl Fn(&mut S) + 'static) -> Self {
        self.on_dismiss = Some(action(on_dismiss));
        self
    }

    fn command_button(
        key: String,
        button: DialogButton<S>,
        accent: bool,
        theme: &WinUiTheme,
        layout: DialogButtonLayout,
    ) -> El {
        let metrics = WinUiMetrics::default();
        let (label, on_press) = button;
        let visual = if accent {
            ButtonVisual::Accent
        } else {
            ButtonVisual::Standard
        };
        let mut element = winui_button(key, label, theme, visual, on_press)
            .min_w(metrics.dialog_button_min_width)
            .max_w(metrics.dialog_button_max_width)
            .h(metrics.dialog_button_height);
        if layout == DialogButtonLayout::Equal {
            element = element.grow(1.0);
        }
        if accent {
            element = element.default_button();
        }
        element
    }

    /// Builds the non-modal dialog card for inline gallery and North Star preview use.
    pub fn build_card(self) -> El {
        let theme = self.theme;
        let metrics = WinUiMetrics::default();
        let typeface = theme.typeface();
        let title_text = self.title.clone();

        let button_count = usize::from(self.primary.is_some())
            + usize::from(self.secondary.is_some())
            + usize::from(self.close.is_some());

        let mut content_zone = col()
            .key(format!("{}-content-zone", self.key))
            .w_full()
            .shrink()
            .min_h(0.0)
            .padding(24.0)
            .gap(12.0)
            .fill(theme.colors.layer_fill_alt)
            .clip_corners([8.0, 8.0, 0.0, 0.0]);

        if let Some(title) = self.title {
            content_zone.push_child(
                winui_controls_core::winui_text(
                    title,
                    typeface.subtitle,
                    theme.colors.text_primary,
                )
                .key(format!("{}-title", self.key))
                .max_h(metrics.dialog_title_max_height)
                .wrap(),
            );
        }
        if let Some(body) = self.body {
            let body_content = match body {
                ContentDialogBody::Text(body) => {
                    winui_controls_core::winui_text(body, typeface.body, theme.colors.text_primary)
                        .key(format!("{}-body", self.key))
                        .wrap()
                }
                ContentDialogBody::Element(content) => el()
                    .key(format!("{}-body", self.key))
                    .w_full()
                    .child(content),
            };
            content_zone.push_child(
                col()
                    .key(format!("{}-body-scroll", self.key))
                    .w_full()
                    .shrink()
                    .min_h(0.0)
                    .scroll(ScrollSpec::default())
                    .child(body_content),
            );
        }

        let mut shell = col()
            .key(self.key.clone())
            .role("dialog")
            .label(title_text.unwrap_or_else(|| "Dialog".into()))
            .self_start()
            .min_w(metrics.dialog_min_width)
            .max_w(metrics.dialog_max_width)
            .min_h(metrics.dialog_min_height)
            .max_h(metrics.dialog_max_height)
            .radius(8.0)
            .fill(theme.colors.solid_bg_base)
            .border(1.0, theme.colors.surface_stroke_default)
            .hit()
            .transition(dialog_transition());
        shell = apply_elevation_shadow(shell, &theme, ElevationLevel::Dialog);
        shell.push_child(content_zone);

        let mut top_overlay_extension = el()
            .key(format!("{}-top-overlay-extension", self.key))
            .w_full()
            .grow(1.0)
            .fill(theme.colors.layer_fill_alt)
            .a11y_hidden();
        if button_count == 0 {
            top_overlay_extension = top_overlay_extension.corners([0.0, 0.0, 8.0, 8.0]);
        }
        shell.push_child(top_overlay_extension);

        if button_count > 0 {
            shell.push_child(
                el().key(format!("{}-divider", self.key))
                    .h(1.0)
                    .w_full()
                    .fill(theme.colors.card_stroke_default)
                    .a11y_hidden(),
            );
            let commands_base = if button_count == 1 {
                el().equal_columns(2)
            } else {
                row()
            };
            let mut commands = commands_base
                .key(format!("{}-command-bar", self.key))
                .w_full()
                .padding(24.0)
                .gap(8.0)
                .fill(theme.colors.solid_bg_base)
                .clip_corners([0.0, 0.0, 8.0, 8.0]);
            if button_count > 1 && self.button_layout == DialogButtonLayout::End {
                commands = commands.justify_end();
            }
            if button_count == 1 {
                commands.push_child(
                    el().key(format!("{}-command-spacer", self.key))
                        .grow(1.0)
                        .a11y_hidden(),
                );
            }

            if let Some(primary) = self.primary {
                commands.push_child(Self::command_button(
                    format!("{}-primary", self.key),
                    primary,
                    self.default_button == DefaultButton::Primary,
                    &theme,
                    self.button_layout,
                ));
            }
            if let Some(secondary) = self.secondary {
                commands.push_child(Self::command_button(
                    format!("{}-secondary", self.key),
                    secondary,
                    self.default_button == DefaultButton::Secondary,
                    &theme,
                    self.button_layout,
                ));
            }
            if let Some(close) = self.close {
                commands.push_child(Self::command_button(
                    format!("{}-close", self.key),
                    close,
                    self.default_button == DefaultButton::Close,
                    &theme,
                    self.button_layout,
                ));
            }
            shell.push_child(commands);
        }

        shell
    }

    /// Mounts smoke plus the centered modal dialog in paint/hit order.
    ///
    /// The dialog itself is the modal scope, so pressing the smoke counts as an outside press.
    /// With `light_dismiss(true)` and an `on_dismiss` callback, both Escape and backdrop presses
    /// request dismissal; without a callback the dialog remains an explicit-close modal trap.
    pub fn mount(self, overlays: &mut OverlayLayer) {
        let key = self.key.clone();
        let light_dismiss = self.light_dismiss;
        let on_dismiss = self.on_dismiss.clone();
        let theme = self.theme;
        let card = self.build_card();

        let mut smoke = el()
            .key(format!("{key}-smoke"))
            .absolute(0.0, 0.0)
            .w_full()
            .h_full()
            .fill(theme.colors.smoke_fill_default)
            .transition(smoke_transition())
            .hit()
            .a11y_hidden();
        if light_dismiss && let Some(dismiss) = on_dismiss.clone() {
            smoke = smoke.on_press(move |s: &mut S| dismiss(s));
        }
        overlays.push(smoke);

        let card = card.self_center();
        let card = if let Some(dismiss) = on_dismiss {
            card.modal(light_dismiss, move |s: &mut S| dismiss(s))
        } else {
            card.modal_trap()
        };

        overlays.push(
            el().key(format!("{key}-center-host"))
                .pin(Some(0.0), Some(0.0), Some(0.0), Some(0.0))
                .w_full()
                .h_full()
                .center()
                .center_y()
                .child(card),
        );
    }
}

/// Smoke color is kept as a named function for tests and for host applications that need to
/// compose a custom dialog container while retaining WinUI's exact modal dimming color.
pub fn modal_smoke_color(theme: &WinUiTheme) -> Color {
    theme.colors.smoke_fill_default
}
