#![forbid(unsafe_code)]

use winui_rune::fonts;
use winui_rune::rune::tok::{self, type_};
use winui_rune::rune::{AppSpec, Cx, El, TextStyle, col, el, row, text};
use winui_rune::{controls, icons, tokens};

#[derive(Default)]
struct State {
    activations: usize,
}

fn view(s: &State, cx: &mut Cx<State>) -> El {
    let dark = cx.system_dark();
    let t = tok::theme(dark);
    let accent = tokens::accent();
    let stroke = tokens::color(tokens::hex::CARD_STROKE);
    let subtle = tokens::color(tokens::hex::SUBTLE_FILL);

    let title = text("WinUI 3 in Rune")
        .key("title")
        .font(TextStyle::new(tokens::typography::TITLE, 650.0))
        .color(t.text);
    let subtitle = text("A GPU-rendered smoke test using bundled Medeo Sans variable type.")
        .key("subtitle")
        .font(TextStyle::new(tokens::typography::BODY, 430.0))
        .color(t.text_secondary)
        .w_full()
        .wrap();
    let badge = controls::subtle_badge("Wave 1 foundation", t.text_secondary, subtle);
    let icon_text = text(icons::CHECKMARK.glyph().to_string())
        .font(TextStyle::new(18.0, 650.0))
        .color(accent);
    let status = row()
        .gap(tokens::spacing::SM)
        .center_y()
        .child(icon_text)
        .child(
            text(format!("Ready • activated {} times", s.activations))
                .key("status")
                .font(type_::BODY)
                .color(t.text),
        );
    let button = controls::primary_button(
        "activate",
        format!("Activate WinUI ({})", s.activations),
        accent,
        |s: &mut State| s.activations += 1,
    );
    let mono = text("Medeo Mono: cargo run -p winui-gallery -- --snap tmp_renders/gallery.png")
        .key("mono-proof")
        .font(type_::MONO_CAPTION.mono())
        .color(t.text_secondary)
        .w_full()
        .wrap();

    col()
        .key("root")
        .w_full()
        .h_full()
        .center()
        .fill(t.bg)
        .child(
            col()
                .key("hero-card")
                .w(680.0)
                .padding(28.0)
                .gap(tokens::spacing::LG)
                .radius(tokens::radii::WINDOW)
                .fill(t.card)
                .border(1.0, stroke)
                .shadow(14.0, 42.0, t.shadow_soft)
                .child(
                    row()
                        .w_full()
                        .center_y()
                        .child(title)
                        .child(el().grow(1.0))
                        .child(badge),
                )
                .child(subtitle)
                .child(status)
                .child(row().gap(tokens::spacing::MD).child(button))
                .child(mono),
        )
}

fn main() {
    let spec = AppSpec::<State> {
        fonts: fonts::MEDEO_FONTS,
        families: (fonts::MEDEO_SANS_FAMILY, fonts::MEDEO_MONO_FAMILY),
        ..AppSpec::new("WinUI 3 in Rune", (840.0, 560.0), State::default, view)
    };
    winui_rune::rune::run(spec);
}
