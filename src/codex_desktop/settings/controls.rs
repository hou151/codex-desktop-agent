use eframe::egui::{self, Align, Color32, Frame, Layout, Margin, RichText, Stroke, Ui, Vec2};

use crate::{
    accent, active_text, border_soft, draw_popup_toggle, is_light_theme, selected_bg, surface,
    text_muted, text_primary, text_secondary,
};

pub(crate) fn settings_group(ui: &mut Ui, title: &str, add_contents: impl FnOnce(&mut Ui)) {
    Frame::NONE
        .fill(surface())
        .stroke(Stroke::new(1.0, border_soft()))
        .corner_radius(10.0)
        .inner_margin(Margin::symmetric(14, 12))
        .show(ui, |ui| {
            ui.label(
                RichText::new(title)
                    .size(14.0)
                    .strong()
                    .color(text_primary()),
            );
            ui.add_space(8.0);
            add_contents(ui);
        });
    ui.add_space(10.0);
}

pub(crate) fn settings_nav_button(ui: &mut Ui, selected: bool, label: &str) -> egui::Response {
    let fill = if selected {
        selected_bg()
    } else {
        Color32::TRANSPARENT
    };
    let stroke = if selected {
        Stroke::new(1.0, border_soft())
    } else {
        Stroke::new(0.0, Color32::TRANSPARENT)
    };
    let mut text = RichText::new(label).size(14.0).color(if selected {
        text_primary()
    } else {
        text_secondary()
    });
    if selected {
        text = text.strong();
    }
    ui.add_sized(
        Vec2::new(136.0, 34.0),
        egui::Button::new(text)
            .fill(fill)
            .stroke(stroke)
            .corner_radius(8.0),
    )
}

pub(crate) fn settings_row(
    ui: &mut Ui,
    title: &str,
    description: &str,
    add_control: impl FnOnce(&mut Ui),
) {
    let width = ui.available_width();
    ui.horizontal(|ui| {
        ui.set_min_height(48.0);
        ui.vertical(|ui| {
            ui.set_width((width - 240.0).max(260.0));
            ui.label(
                RichText::new(title)
                    .size(13.0)
                    .strong()
                    .color(text_primary()),
            );
            if !description.trim().is_empty() {
                ui.add_space(2.0);
                ui.add(
                    egui::Label::new(RichText::new(description).size(12.0).color(text_muted()))
                        .wrap(),
                );
            }
        });
        ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
            add_control(ui);
        });
    });
}

pub(crate) fn settings_row_separator(ui: &mut Ui) {
    ui.add_space(8.0);
    ui.separator();
    ui.add_space(8.0);
}

pub(crate) fn settings_toggle(ui: &mut Ui, value: &mut bool) -> egui::Response {
    let (rect, mut response) = ui.allocate_exact_size(Vec2::new(42.0, 24.0), egui::Sense::click());
    if response.clicked() {
        *value = !*value;
        response.mark_changed();
    }
    let center = rect.center();
    draw_popup_toggle(ui.painter(), center, *value, true);
    response
}

pub(crate) fn settings_segment_button(ui: &mut Ui, selected: bool, label: &str) -> egui::Response {
    let fill = if selected {
        selected_bg()
    } else if is_light_theme() {
        Color32::from_rgb(246, 248, 250)
    } else {
        Color32::from_rgb(24, 28, 33)
    };
    let text = RichText::new(label).size(12.0).strong().color(if selected {
        active_text()
    } else {
        text_secondary()
    });
    ui.add(
        egui::Button::new(text)
            .fill(fill)
            .stroke(Stroke::new(
                1.0,
                if selected { accent() } else { border_soft() },
            ))
            .corner_radius(8.0),
    )
}
