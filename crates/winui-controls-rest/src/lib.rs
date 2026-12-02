#![forbid(unsafe_code)]

//! Remaining WinUI 3 control groups kept together behind the compatibility facade.

pub mod collections;
pub mod datetime;
pub mod dialogs;
pub mod layout;
pub mod media;
pub mod menus;
pub mod navigation;
pub mod status;

mod color_picker;

pub use color_picker::{ColorPicker, ColorPickerState};

#[cfg(test)]
mod color_picker_tests;
