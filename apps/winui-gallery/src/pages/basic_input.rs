use winui_rune::controls::basic_input as bi;
use winui_rune::prelude::*;
use winui_rune::rune::{El, col, el, row};

use crate::state::{Page, State};

use super::{caption, section_card, strong, wrap_row};

fn icon(icon: FluentIcon) -> IconSource {
    IconSource::Fluent(icon)
}

pub fn page(state: &State, theme: &WinUiTheme, overlays: &mut OverlayLayer) -> El {
    let b = &state.basic_input;

    let buttons = col()
        .gap(12.0)
        .child(wrap_row(vec![
            bi::Button::<State>::new("bi-standard", "Standard")
                .leading_icon(icon(FluentIcon::Save))
                .on_press(|s: &mut State| s.basic_input.clicks += 1)
                .build(theme),
            bi::Button::<State>::new("bi-accent", "Accent")
                .variant(bi::ButtonVariant::Accent)
                .on_press(|s: &mut State| s.basic_input.clicks += 1)
                .build(theme),
            bi::Button::<State>::new("bi-subtle", "Subtle")
                .variant(bi::ButtonVariant::Subtle)
                .on_press(|s: &mut State| s.basic_input.clicks += 1)
                .build(theme),
            bi::Button::<State>::new("bi-icon", "Icon")
                .leading_icon(icon(FluentIcon::Add))
                .on_press(|s: &mut State| s.basic_input.clicks += 1)
                .build(theme),
            bi::Button::<State>::new("bi-disabled", "Disabled")
                .disabled(true)
                .build(theme),
        ]))
        .child(wrap_row(vec![
            bi::ToggleButton::<State>::new("bi-toggle", "ToggleButton")
                .checked(b.toggle_checked)
                .width(150.0)
                .on_toggle(|s: &mut State, checked| s.basic_input.toggle_checked = checked)
                .build(theme),
            bi::RepeatButton::<State>::new("bi-repeat", "Hold RepeatButton")
                .width(170.0)
                .on_press(|s: &mut State| s.basic_input.clicks += 1)
                .build(theme),
            bi::HyperlinkButton::<State>::new("bi-link", "HyperlinkButton")
                .on_press(|s: &mut State| s.basic_input.clicks += 1)
                .build(theme),
        ]))
        .child(wrap_row(vec![
            bi::DropDownButton::<State>::new("bi-dropdown", "DropDownButton")
                .width(170.0)
                .expanded(false)
                .on_press(|s: &mut State| s.basic_input.clicks += 1)
                .build(theme),
            bi::SplitButton::<State>::new("bi-split", "SplitButton")
                .width(180.0)
                .on_primary_press(|s: &mut State| s.basic_input.clicks += 1)
                .on_dropdown_press(|s: &mut State| s.basic_input.clicks += 1)
                .build(theme),
            bi::ToggleSplitButton::<State>::new("bi-toggle-split", "ToggleSplitButton")
                .checked(b.split_checked)
                .width(190.0)
                .on_toggle(|s: &mut State, checked| s.basic_input.split_checked = checked)
                .on_dropdown_press(|s: &mut State| s.basic_input.clicks += 1)
                .build(theme),
        ]))
        .child(caption(
            theme,
            format!("Live button activations: {}", b.clicks),
        ));

    let selection = col()
        .gap(12.0)
        .child(wrap_row(vec![
            bi::CheckBox::<State>::new("bi-check", "Checked")
                .checked(b.check_checked)
                .on_change(|s: &mut State, value| {
                    s.basic_input.check_checked = matches!(value, bi::CheckState::Checked);
                })
                .build(theme),
            bi::CheckBox::<State>::new("bi-indeterminate", "Indeterminate")
                .indeterminate()
                .build(theme),
            bi::CheckBox::<State>::new("bi-check-disabled", "Disabled")
                .checked(true)
                .disabled(true)
                .build(theme),
        ]))
        .child(
            bi::RadioButtons::<State>::new("bi-radio-group")
                .header("RadioButtons")
                .max_columns(3)
                .item(
                    bi::RadioButton::new("radio-a", "Option A")
                        .checked(b.radio_selection == "radio-a")
                        .on_change(|s: &mut State, checked| {
                            if checked {
                                s.basic_input.radio_selection = "radio-a".into();
                            }
                        }),
                )
                .item(
                    bi::RadioButton::new("radio-b", "Option B")
                        .checked(b.radio_selection == "radio-b")
                        .on_change(|s: &mut State, checked| {
                            if checked {
                                s.basic_input.radio_selection = "radio-b".into();
                            }
                        }),
                )
                .item(bi::RadioButton::new("radio-c", "Disabled").disabled(true))
                .build(theme),
        )
        .child(
            bi::ToggleSwitch::<State>::new("bi-switch")
                .header("ToggleSwitch")
                .on(b.switch_on)
                .on_content("On")
                .off_content("Off")
                .on_change(|s: &mut State, on| s.basic_input.switch_on = on)
                .build(theme),
        )
        .child(
            bi::ToggleSwitch::<State>::new("bi-switch-disabled")
                .header("ToggleSwitch disabled")
                .on(true)
                .disabled(true)
                .build(theme),
        );

    let combo = bi::ComboBox::<State>::new("bi-combo")
        .header("ComboBox")
        .placeholder("Choose an item")
        .items([
            bi::ComboBoxItem::new("First item"),
            bi::ComboBoxItem::new("Selected item"),
            bi::ComboBoxItem::new("Third item"),
            bi::ComboBoxItem::new("Disabled item").disabled(true),
        ])
        .selected(b.combo_selected)
        .open(b.combo_open)
        .width(250.0)
        .on_toggle(|s: &mut State| s.basic_input.combo_open = !s.basic_input.combo_open)
        .on_close(|s: &mut State| s.basic_input.combo_open = false)
        .on_select(|s: &mut State, index| {
            s.basic_input.combo_selected = Some(index);
            s.basic_input.combo_open = false;
        })
        .build(theme, overlays);

    let inputs = col()
        .gap(14.0)
        .child(combo)
        .child(
            bi::Slider::<State>::new("bi-slider", b.slider_value)
                .header("Horizontal Slider with ticks")
                .range(0.0, 100.0)
                .step(1.0)
                .width(360.0)
                .tick_placement(bi::TickPlacement::BottomRight)
                .tick_frequency(25.0)
                .on_change(|s: &mut State, value| s.basic_input.slider_value = value)
                .build(theme),
        )
        .child(
            row()
                .gap(24.0)
                .center_y()
                .child(
                    bi::Slider::<State>::new("bi-slider-vertical", b.vertical_slider_value)
                        .header("Vertical")
                        .vertical()
                        .range(0.0, 100.0)
                        .height(132.0)
                        .tick_placement(bi::TickPlacement::Outside)
                        .tick_frequency(25.0)
                        .on_change(|s: &mut State, value| {
                            s.basic_input.vertical_slider_value = value
                        })
                        .build(theme),
                )
                .child(
                    col()
                        .gap(8.0)
                        .child(strong(theme, "RatingControl"))
                        .child(
                            bi::RatingControl::<State>::new("bi-rating")
                                .value(b.rating)
                                .caption("312 ratings")
                                .on_change(|s: &mut State, rating| s.basic_input.rating = rating)
                                .build(theme),
                        )
                        .child(
                            bi::RatingControl::<State>::new("bi-rating-disabled")
                                .value(Some(4.0))
                                .disabled(true)
                                .caption("Disabled")
                                .build(theme),
                        ),
                ),
        );

    let color = col()
        .gap(12.0)
        .child(
            bi::ColorPicker::<State>::new("bi-color-picker", b.color)
                .header("ColorPicker")
                // Native spectra clamp to 256..=336 px; the 256 px default already applies.
                .alpha_slider(true)
                .on_change(|s: &mut State, color| {
                    if s.basic_input.color != color {
                        s.basic_input.color = color;
                    }
                })
                .build(theme),
        )
        .child(caption(
            theme,
            format!("Interactive spectrum • {}", b.color.hex_alpha()),
        ))
        .child(
            el().h(34.0)
                .w(160.0)
                .radius(5.0)
                .fill(b.color.to_color())
                .border(1.0, theme.colors.control_stroke_default),
        );

    super::page_shell(
        state,
        Page::BasicInput,
        vec![
            section_card(theme, "bi-buttons-card", "Buttons", buttons),
            section_card(theme, "bi-selection-card", "Selection", selection),
            section_card(
                theme,
                "bi-inputs-card",
                "ComboBox, sliders, and rating",
                inputs,
            ),
            section_card(theme, "bi-color-card", "Color picker", color),
        ],
    )
}
