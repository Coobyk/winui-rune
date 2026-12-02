#![forbid(unsafe_code)]

//! WinUI 3 Text & Textual Input controls (TextBlock, TextBox, PasswordBox, NumberBox, AutoSuggestBox, RichEditBox, RichTextBlock).

use winui_tokens::{FontPreference, WinUiTheme, WinUiType};

pub(crate) fn resolve_fonts(fonts: Option<FontPreference>, theme: &WinUiTheme) -> FontPreference {
    fonts.unwrap_or(theme.fonts)
}

pub(crate) fn resolve_typeface(fonts: Option<FontPreference>, theme: &WinUiTheme) -> WinUiType {
    WinUiType::new(resolve_fonts(fonts, theme))
}

mod auto_suggest_box;
mod caret;
mod input_chrome;
mod number_box;
mod password_box;
mod rich_text;
mod text_block;
mod text_box;

pub use auto_suggest_box::{AutoSuggestBox, auto_suggest_box};
pub use caret::{blinking_caret, caret_ink};
pub use number_box::{NumberBox, NumberBoxState, SpinButtonPlacementMode, number_box};
pub use password_box::{PasswordBox, PasswordRevealMode, password_box};
pub use rich_text::{RichEditBox, RichRun, RichTextBlock, rich_edit_box, rich_text_block};
pub use text_block::{TextBlock, TextStyleVariant, TextTone, text_block};
pub use text_box::{TextBox, text_box};

#[cfg(test)]
mod tests;
