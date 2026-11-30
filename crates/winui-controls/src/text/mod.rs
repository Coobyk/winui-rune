//! WinUI 3 Text & Textual Input controls (TextBlock, TextBox, PasswordBox, NumberBox, AutoSuggestBox, RichEditBox, RichTextBlock).

mod auto_suggest_box;
mod input_chrome;
mod number_box;
mod password_box;
mod rich_text;
mod text_block;
mod text_box;

pub use auto_suggest_box::{AutoSuggestBox, auto_suggest_box};
pub use number_box::{NumberBox, NumberBoxState, SpinButtonPlacementMode, number_box};
pub use password_box::{PasswordBox, PasswordRevealMode, password_box};
pub use rich_text::{RichEditBox, RichRun, RichTextBlock, rich_edit_box, rich_text_block};
pub use text_block::{TextBlock, TextStyleVariant, TextTone, text_block};
pub use text_box::{TextBox, text_box};

#[cfg(test)]
mod tests;
