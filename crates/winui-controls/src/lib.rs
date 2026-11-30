#![forbid(unsafe_code)]

use rune::tok::type_;
use rune::{Color, El, TextStyle, el, text};
use winui_icons::FluentIcon;
use winui_tokens::{radii, spacing};

pub fn icon_glyph(icon: FluentIcon, size: f32, weight: f32, color: Color) -> El {
    text(icon.glyph().to_string())
        .font(TextStyle::new(size, weight))
        .color(color)
}

pub fn primary_button<S: 'static>(
    key: impl Into<String>,
    label: impl Into<String>,
    accent: Color,
    on_press: impl Fn(&mut S) + 'static,
) -> El {
    let label = label.into();
    el().key(key)
        .role("button")
        .label(label.clone())
        .focusable(true)
        .hit()
        .h(32.0)
        .px(spacing::LG)
        .center()
        .radius(radii::CONTROL)
        .fill(accent)
        .press(Color::BLACK.alpha(0.12))
        .focus_ring(2.0, 2.0, Color::WHITE)
        .on_press(on_press)
        .child(
            text(label)
                .font(type_::LABEL)
                .color(Color::BLACK)
                .a11y_hidden(),
        )
}

pub fn subtle_badge(label: impl Into<String>, foreground: Color, background: Color) -> El {
    let label = label.into();
    el().h(24.0)
        .px(spacing::SM)
        .center()
        .radius(radii::CONTROL)
        .fill(background)
        .child(text(label).font(type_::LABEL).color(foreground))
}
