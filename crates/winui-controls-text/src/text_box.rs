//! WinUI 3 TextBox.

use std::rc::Rc;

use rune::{Autofill, El, InputMode, TextEdit, Tx};
use winui_tokens::{FontPreference, WinUiTheme};

use super::input_chrome::TextControl;

/// WinUI 3 single-line or multiline text input.
///
/// `TextBox` owns only the immutable view snapshot passed to [`new`](Self::new).
/// Route edits back into application state with [`on_edit`](Self::on_edit).
pub struct TextBox<S: 'static> {
    pub(crate) control: TextControl<S>,
}

impl<S: 'static> TextBox<S> {
    pub fn new(key: impl Into<String>, edit: &TextEdit) -> Self {
        Self {
            control: TextControl::new(key, edit),
        }
    }

    pub fn header(mut self, header: impl Into<String>) -> Self {
        self.control.header = Some(header.into());
        self
    }

    /// Visible helper text below the input. It is also exposed as accessibility
    /// description unless assistive technology reads the input value instead.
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

    pub fn multiline(mut self, multiline: bool) -> Self {
        self.control.multiline = multiline;
        self
    }

    /// Forces the focused visual state. Pair this with
    /// [`on_focus_within_change`](Self::on_focus_within_change) in interactive apps.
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

    pub fn clear_button(mut self, clear_button: bool) -> Self {
        self.control.clear_button = clear_button;
        self
    }

    pub fn always_show_clear_button(mut self, always: bool) -> Self {
        self.control.always_show_clear_button = always;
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

    pub fn min_height(mut self, height: f32) -> Self {
        self.control.min_height = Some(height);
        self
    }

    pub fn input_mode(mut self, mode: InputMode) -> Self {
        self.control.input_mode = mode;
        self
    }

    pub fn autofill(mut self, autofill: Autofill) -> Self {
        self.control.autofill = Some(autofill);
        self
    }

    pub fn spellcheck(mut self, enabled: bool) -> Self {
        self.control.spellcheck = Some(enabled);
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

    pub fn on_input_key(
        mut self,
        f: impl Fn(&mut S, &rune::KeyEvent, &mut Tx) -> bool + 'static,
    ) -> Self {
        self.control.input_key_handlers.push(Rc::new(f));
        self
    }

    pub fn on_focus_within_change(mut self, f: impl Fn(&mut S, bool, &mut Tx) + 'static) -> Self {
        self.control.on_focus_within = Some(Rc::new(f));
        self
    }

    /// Additional notification after the built-in clear button empties the edit.
    pub fn on_clear(mut self, f: impl Fn(&mut S, &mut Tx) + 'static) -> Self {
        self.control.on_clear = Some(Rc::new(f));
        self
    }

    pub fn build(self, theme: &WinUiTheme) -> El {
        self.control.build(theme)
    }

    pub fn el(self, theme: &WinUiTheme) -> El {
        self.build(theme)
    }
}

/// Convenience constructor for a WinUI [`TextBox`].
pub fn text_box<S: 'static>(key: impl Into<String>, edit: &TextEdit) -> TextBox<S> {
    TextBox::new(key, edit)
}
