//! WinUI 3 PasswordBox.

use std::rc::Rc;

use rune::{Autofill, El, Phase, TextEdit, Tx};
use winui_icons::FluentIcon;
use winui_tokens::{FontPreference, WinUiTheme};

use super::input_chrome::{TextControl, TxCallback, subtle_icon_button};

type RevealCallback<S> = Rc<dyn Fn(&mut S, bool, &mut Tx)>;

/// How a WinUI `PasswordBox` reveals its concealed value.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum PasswordRevealMode {
    /// Show a reveal affordance while the field is non-empty.
    #[default]
    Peek,
    /// Never show a reveal affordance.
    Hidden,
    /// Always show plain text; no reveal affordance is needed.
    Visible,
}

/// WinUI 3 password input sharing the exact TextBox frame, elevation border,
/// focus underline, header, and description anatomy.
pub struct PasswordBox<S: 'static> {
    control: TextControl<S>,
    reveal_mode: PasswordRevealMode,
    revealed: bool,
    reveal_button_always_visible: bool,
    on_toggle_reveal: Option<TxCallback<S>>,
    on_reveal_change: Option<RevealCallback<S>>,
}

impl<S: 'static> PasswordBox<S> {
    pub fn new(key: impl Into<String>, edit: &TextEdit) -> Self {
        let mut control = TextControl::new(key, edit);
        control.secure = true;
        control.autofill = Some(Autofill::CurrentPassword);
        Self {
            control,
            reveal_mode: PasswordRevealMode::default(),
            revealed: false,
            reveal_button_always_visible: false,
            on_toggle_reveal: None,
            on_reveal_change: None,
        }
    }

    pub fn header(mut self, header: impl Into<String>) -> Self {
        self.control.header = Some(header.into());
        self
    }

    pub fn description(mut self, description: impl Into<String>) -> Self {
        self.control.description = Some(description.into());
        self
    }

    pub fn placeholder(mut self, placeholder: impl Into<String>) -> Self {
        self.control.placeholder = Some(placeholder.into());
        self
    }

    pub fn fonts(mut self, fonts: FontPreference) -> Self {
        self.control.fonts = Some(fonts);
        self
    }

    pub fn reveal_mode(mut self, mode: PasswordRevealMode) -> Self {
        self.reveal_mode = mode;
        self
    }

    /// Temporary plaintext state used in [`PasswordRevealMode::Peek`].
    pub fn revealed(mut self, revealed: bool) -> Self {
        self.revealed = revealed;
        self
    }

    pub fn reveal_button_always_visible(mut self, always: bool) -> Self {
        self.reveal_button_always_visible = always;
        self
    }

    pub fn focused(mut self, focused: bool) -> Self {
        self.control.focused = focused;
        self
    }

    /// Hides Rune's caret so the application can draw its own — pair with
    /// [`crate::blinking_caret`] for WinUI's ~530 ms blink. The caret position is
    /// read from [`rune::Cx::caret`] keyed by this control's key.
    pub fn external_caret(mut self, external: bool) -> Self {
        self.control.external_caret = external;
        self
    }

    pub fn disabled(mut self, disabled: bool) -> Self {
        self.control.disabled = disabled;
        self
    }

    pub fn read_only(mut self, read_only: bool) -> Self {
        self.control.read_only = read_only;
        self
    }

    pub fn required(mut self, required: bool) -> Self {
        self.control.required = required;
        self
    }

    pub fn width(mut self, width: f32) -> Self {
        self.control.width = Some(width);
        self
    }

    pub fn min_width(mut self, width: f32) -> Self {
        self.control.min_width = width;
        self
    }

    pub fn autofill(mut self, autofill: Autofill) -> Self {
        self.control.autofill = Some(autofill);
        self
    }

    pub fn label(mut self, label: impl Into<String>) -> Self {
        self.control.a11y_label = Some(label.into());
        self
    }

    pub fn on_edit(
        mut self,
        access: impl for<'a> Fn(&'a mut S) -> &'a mut TextEdit + 'static,
    ) -> Self {
        self.control.on_edit = Some(Rc::new(access));
        self
    }

    pub fn on_submit(mut self, f: impl Fn(&mut S, &mut Tx) + 'static) -> Self {
        self.control.submit_handlers.push(Rc::new(f));
        self
    }

    pub fn on_input_change(mut self, f: impl Fn(&mut S, &mut Tx) + 'static) -> Self {
        self.control.input_change_handlers.push(Rc::new(f));
        self
    }

    pub fn on_focus_within_change(mut self, f: impl Fn(&mut S, bool, &mut Tx) + 'static) -> Self {
        self.control.on_focus_within = Some(Rc::new(f));
        self
    }

    /// Called when the trailing eye button is activated. The app owns and
    /// updates the boolean passed back through [`revealed`](Self::revealed).
    pub fn on_toggle_reveal(mut self, f: impl Fn(&mut S, &mut Tx) + 'static) -> Self {
        self.on_toggle_reveal = Some(Rc::new(f));
        self
    }

    pub fn on_reveal_change(mut self, f: impl Fn(&mut S, bool, &mut Tx) + 'static) -> Self {
        self.on_reveal_change = Some(Rc::new(f));
        self
    }

    pub fn build(mut self, theme: &WinUiTheme) -> El {
        let visible = self.reveal_mode == PasswordRevealMode::Visible;
        self.control.revealed =
            visible || (self.revealed && self.reveal_mode == PasswordRevealMode::Peek);
        let editable = !self.control.disabled && !self.control.read_only;
        let show_reveal = self.reveal_mode == PasswordRevealMode::Peek
            && !self.control.edit.text.is_empty()
            && editable
            && ((self.control.focused || self.control.edit.focused)
                || self.reveal_button_always_visible);
        if show_reveal {
            let key = format!("{}-reveal", self.control.key);
            let icon = if self.control.revealed {
                FluentIcon::EyeOff
            } else {
                FluentIcon::Eye
            };
            let label = if self.control.revealed {
                "Hide password"
            } else {
                "Reveal password"
            };
            let toggle = if self.on_reveal_change.is_some() {
                None
            } else {
                self.on_toggle_reveal.clone()
            };
            let mut button =
                subtle_icon_button(key, icon, 12.0, 30.0, 26.0, theme, true, label, toggle);
            if let Some(on_reveal_change) = self.on_reveal_change.clone() {
                button =
                    button.on_drag(
                        move |s: &mut S, drag: &mut rune::Drag, tx: &mut Tx| match drag.phase {
                            Phase::Down => on_reveal_change(s, true, tx),
                            Phase::Up => on_reveal_change(s, false, tx),
                            _ => {}
                        },
                    );
            }
            self.control.trailing.push(button);
        }
        self.control.build(theme)
    }

    pub fn el(self, theme: &WinUiTheme) -> El {
        self.build(theme)
    }
}

/// Convenience constructor for a WinUI [`PasswordBox`].
pub fn password_box<S: 'static>(key: impl Into<String>, edit: &TextEdit) -> PasswordBox<S> {
    PasswordBox::new(key, edit)
}
