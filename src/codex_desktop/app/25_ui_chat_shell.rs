pub(crate) fn thinking_panel(ui: &mut Ui, language: Language, activity: Option<&TurnActivity>) {
    ui.ctx().request_repaint_after(Duration::from_millis(180));
    let time = ui.input(|input| input.time);
    let phase = ((time * 4.0) as usize) % 4;
    let dots = ".".repeat(phase);
    ui.vertical(|ui| {
        ui.set_max_width(780.0);
        ui.horizontal(|ui| {
            ui.spacing_mut().item_spacing = Vec2::new(7.0, 0.0);
            let pulse = 0.45 + 0.35 * (time as f32 * 3.2).sin().abs();
            let color = Color32::from_rgb(
                (88.0 + 60.0 * pulse) as u8,
                (184.0 + 34.0 * pulse) as u8,
                (222.0 + 20.0 * pulse) as u8,
            );
            let (dot_rect, _) = ui.allocate_exact_size(Vec2::new(10.0, 16.0), egui::Sense::hover());
            ui.painter().circle_filled(dot_rect.center(), 3.8, color);
            let elapsed = activity
                .map(|activity| format_elapsed_ms(activity.elapsed_ms()))
                .unwrap_or_else(|| "0秒".to_string());
            ui.label(
                RichText::new(format!("{}{} {}", language.tr("thinking"), dots, elapsed))
                    .size(12.5)
                    .color(text_muted()),
            );
        });
        if let Some(activity) = activity {
            let visible_steps = activity.visible_steps(4);
            if !visible_steps.is_empty() {
                ui.add_space(6.0);
                for step in visible_steps {
                    activity_status_row(ui, step);
                }
            }
        }
    });
}

pub(crate) fn activity_status_row(ui: &mut Ui, step: &str) {
    ui.horizontal_wrapped(|ui| {
        ui.spacing_mut().item_spacing = Vec2::new(6.0, 0.0);
        ui.label(RichText::new("›").size(12.0).color(text_muted()));
        ui.label(
            RichText::new(step)
                .size(12.0)
                .color(text_secondary())
                .monospace(),
        );
    });
}

pub(crate) fn message_bubble(ui: &mut Ui, message: &Message, language: Language) {
    let available = ui.available_width();
    let (_, outer_gap) = message_bubble_metrics(available);
    let align_right = message.role == Role::User;
    let is_assistant = message.role == Role::Assistant;
    let content = localized_message_content(&message.content, language);
    let width = if is_assistant {
        assistant_message_width(available)
    } else if message.role == Role::User {
        user_message_width(available, &content)
    } else {
        let (bubble_width, _) = message_bubble_metrics(available);
        bubble_width
    };
    ui.with_layout(
        if align_right {
            Layout::right_to_left(Align::TOP)
        } else {
            Layout::left_to_right(Align::TOP)
        },
        |ui| {
            Frame::NONE
                .fill(match message.role {
                    Role::User => Color32::from_rgb(37, 38, 40),
                    Role::Assistant => Color32::TRANSPARENT,
                    Role::Tool => Color32::from_rgb(31, 32, 34),
                    Role::System => Color32::from_rgb(31, 32, 34),
                })
                .stroke(Stroke::new(
                    1.0,
                    match message.role {
                        Role::User => border_soft(),
                        Role::Assistant => Color32::TRANSPARENT,
                        Role::Tool => border_soft(),
                        Role::System => border_soft(),
                    },
                ))
                .corner_radius(16.0)
                .inner_margin(if is_assistant {
                    Margin::symmetric(0, 4)
                } else {
                    Margin::same(14)
                })
                .outer_margin(Margin {
                    left: if is_assistant {
                        0
                    } else if align_right {
                        outer_gap
                    } else {
                        20
                    },
                    right: if is_assistant {
                        0
                    } else if align_right {
                        20
                    } else {
                        outer_gap
                    },
                    top: if is_assistant { 5 } else { 8 },
                    bottom: if is_assistant { 5 } else { 8 },
                })
                .show(ui, |ui| {
                    ui.set_width(width);
                    ui.with_layout(Layout::top_down(Align::LEFT), |ui| match message.role {
                        Role::Assistant => {
                            if let Some(elapsed) = message.thinking_ms {
                                assistant_status_line(ui, language, elapsed);
                            }
                            render_assistant_markdown(
                                ui,
                                if content.is_empty() { "..." } else { &content },
                            );
                        }
                        Role::User => {
                            ui.add(
                                egui::Label::new(RichText::new(if content.is_empty() {
                                    "..."
                                } else {
                                    &content
                                }))
                                .wrap(),
                            );
                        }
                        Role::Tool | Role::System => {
                            ui.label(
                                RichText::new(message.role.label(language))
                                    .size(12.0)
                                    .strong()
                                    .color(text_muted()),
                            );
                            ui.add_space(6.0);
                            ui.add(
                                egui::Label::new(
                                    RichText::new(if content.is_empty() {
                                        "..."
                                    } else {
                                        &content
                                    })
                                    .monospace(),
                                )
                                .wrap(),
                            );
                        }
                    });
                });
        },
    );
}

pub(crate) fn assistant_status_line(ui: &mut Ui, language: Language, elapsed: u64) {
    ui.horizontal(|ui| {
        ui.label(
            RichText::new(format!(
                "{} {}",
                language.tr("thinking_finished"),
                format_elapsed_ms(elapsed)
            ))
            .size(12.0)
            .color(text_muted()),
        );
        ui.label(RichText::new("›").size(13.0).color(text_muted()));
    });
    ui.add_space(7.0);
}

pub(crate) fn render_assistant_markdown(ui: &mut Ui, content: &str) {
    let mut in_code = false;
    let mut code = String::new();
    for raw_line in content.lines() {
        let line = raw_line.trim_end();
        let trimmed = line.trim();
        if trimmed.starts_with("```") {
            if in_code {
                code_block(ui, code.trim_end());
                code.clear();
                in_code = false;
            } else {
                in_code = true;
            }
            continue;
        }
        if in_code {
            code.push_str(line);
            code.push('\n');
            continue;
        }
        if trimmed.is_empty() {
            ui.add_space(7.0);
            continue;
        }
        if let Some(heading) = trimmed.strip_prefix("### ") {
            markdown_inline_label(ui, heading, 15.0, text_primary(), true);
            ui.add_space(5.0);
            continue;
        }
        if let Some(heading) = trimmed.strip_prefix("## ") {
            markdown_inline_label(ui, heading, 16.0, text_primary(), true);
            ui.add_space(6.0);
            continue;
        }
        if let Some(heading) = trimmed.strip_prefix("# ") {
            markdown_inline_label(ui, heading, 17.0, text_primary(), true);
            ui.add_space(7.0);
            continue;
        }
        if let Some(item) = bullet_text(trimmed) {
            markdown_list_item(ui, "•", item);
            continue;
        }
        if let Some((number, item)) = numbered_text(trimmed) {
            markdown_list_item(ui, &format!("{number}."), item);
            continue;
        }
        markdown_inline_label(ui, trimmed, 14.0, text_primary(), false);
        ui.add_space(5.0);
    }
    if in_code && !code.trim().is_empty() {
        code_block(ui, code.trim_end());
    }
}

pub(crate) fn bullet_text(line: &str) -> Option<&str> {
    line.strip_prefix("- ")
        .or_else(|| line.strip_prefix("* "))
        .or_else(|| line.strip_prefix("• "))
}

pub(crate) fn numbered_text(line: &str) -> Option<(&str, &str)> {
    let (number, rest) = line.split_once(". ")?;
    if !number.is_empty() && number.chars().all(|ch| ch.is_ascii_digit()) {
        Some((number, rest))
    } else {
        None
    }
}

pub(crate) fn markdown_list_item(ui: &mut Ui, marker: &str, text: &str) {
    ui.horizontal_top(|ui| {
        ui.add_sized(
            Vec2::new(22.0, 18.0),
            egui::Label::new(RichText::new(marker).size(14.0).color(text_secondary())),
        );
        let width = ui.available_width().max(80.0);
        ui.allocate_ui(Vec2::new(width, 0.0), |ui| {
            markdown_inline_label(ui, text, 14.0, text_primary(), false);
        });
    });
    ui.add_space(4.0);
}

pub(crate) fn markdown_inline_label(ui: &mut Ui, text: &str, size: f32, color: Color32, strong: bool) {
    let mut job = egui::text::LayoutJob::default();
    let mut rest = text;
    let normal_font = if strong {
        FontId::proportional(size + 0.2)
    } else {
        FontId::proportional(size)
    };
    let code_font = FontId::monospace(size - 0.5);
    let normal_format = egui::TextFormat {
        font_id: normal_font,
        color,
        ..Default::default()
    };
    let code_format = egui::TextFormat {
        font_id: code_font,
        color: text_secondary(),
        background: inline_code_bg(),
        ..Default::default()
    };
    let mut code_mode = false;
    while let Some(index) = rest.find('`') {
        let (before, after_tick) = rest.split_at(index);
        if !before.is_empty() {
            job.append(
                before,
                0.0,
                if code_mode {
                    code_format.clone()
                } else {
                    normal_format.clone()
                },
            );
        }
        rest = &after_tick[1..];
        code_mode = !code_mode;
    }
    if !rest.is_empty() {
        job.append(
            rest,
            0.0,
            if code_mode {
                code_format
            } else {
                normal_format
            },
        );
    }
    ui.add(egui::Label::new(job).wrap());
}

pub(crate) fn code_block(ui: &mut Ui, code: &str) {
    Frame::NONE
        .fill(code_block_bg())
        .stroke(Stroke::new(1.0, border_soft()))
        .corner_radius(7.0)
        .inner_margin(Margin::symmetric(10, 8))
        .show(ui, |ui| {
            ui.add(
                egui::Label::new(
                    RichText::new(if code.trim().is_empty() { " " } else { code })
                        .monospace()
                        .size(13.0)
                        .color(text_secondary()),
                )
                .wrap(),
            );
        });
    ui.add_space(8.0);
}

pub(crate) fn inline_code_bg() -> Color32 {
    if is_light_theme() {
        Color32::from_rgb(236, 239, 243)
    } else {
        Color32::from_rgb(38, 41, 45)
    }
}

pub(crate) fn code_block_bg() -> Color32 {
    if is_light_theme() {
        Color32::from_rgb(246, 248, 250)
    } else {
        Color32::from_rgb(18, 20, 24)
    }
}

pub(crate) fn chat_layout_metrics(width: f32, has_attachment: bool, add_panel_open: bool) -> (f32, f32, f32) {
    let sidebar_w = if width < 900.0 {
        216.0
    } else if width < 980.0 {
        228.0
    } else if width < 1280.0 {
        244.0
    } else {
        260.0
    };
    let topbar_h = if width < 980.0 { 72.0 } else { 64.0 };
    let composer_h = match (width < 980.0, has_attachment, add_panel_open) {
        (true, true, true) => 332.0,
        (true, false, true) => 304.0,
        (false, true, true) => 320.0,
        (false, false, true) => 292.0,
        (true, true, false) => 176.0,
        (true, false, false) => 148.0,
        (false, true, false) => 176.0,
        (false, false, false) => 148.0,
    };

    (sidebar_w, topbar_h, composer_h)
}

pub(crate) fn composer_max_height(main_height: f32, min_height: f32) -> f32 {
    (main_height - 96.0).max(min_height).min(560.0)
}

pub(crate) fn composer_width_for_main(main_width: f32) -> f32 {
    let margin = if main_width < 720.0 { 20.0 } else { 56.0 };
    let usable = (main_width - margin).clamp(120.0, 1480.0);
    if main_width < 460.0 {
        usable
    } else {
        usable.max(420.0)
    }
}

pub(crate) fn composer_editor_visual_rows(text: &str, width: f32) -> usize {
    let chars_per_row = ((width - 24.0) / 8.0).floor().max(18.0) as usize;
    let rows = text
        .split('\n')
        .map(|line| {
            let count = line.chars().count().max(1);
            count.div_ceil(chars_per_row).max(1)
        })
        .sum::<usize>();
    rows.max(4)
}

pub(crate) fn composer_editor_content_height(text: &str, width: f32) -> f32 {
    composer_editor_visual_rows(text, width) as f32 * 21.0 + 10.0
}

pub(crate) fn paint_composer_editor_scrollbar(ui: &Ui, rect: egui::Rect, content_height: f32, offset_y: f32) {
    let visible_height = rect.height().max(1.0);
    if content_height <= visible_height + 1.0 {
        return;
    }

    let track = egui::Rect::from_min_max(
        egui::pos2(rect.right() - 5.0, rect.top() + 7.0),
        egui::pos2(rect.right() - 2.0, rect.bottom() - 7.0),
    );
    let thumb_height =
        (track.height() * (visible_height / content_height)).clamp(18.0, track.height());
    let max_offset = (content_height - visible_height).max(1.0);
    let offset_ratio = (offset_y / max_offset).clamp(0.0, 1.0);
    let thumb_top = track.top() + (track.height() - thumb_height) * offset_ratio;
    let thumb = egui::Rect::from_min_max(
        egui::pos2(track.left(), thumb_top),
        egui::pos2(track.right(), thumb_top + thumb_height),
    );

    ui.painter().rect_filled(
        track,
        2.0,
        Color32::from_rgba_premultiplied(150, 166, 178, 46),
    );
    ui.painter().rect_filled(
        thumb,
        2.0,
        Color32::from_rgba_premultiplied(205, 222, 232, 150),
    );
}

#[cfg(test)]
pub(crate) fn chat_record_scrollbar_rect(content_rect: egui::Rect, composer_top: f32) -> egui::Rect {
    let top = content_rect.top() + 8.0;
    let natural_bottom = (composer_top - 18.0).min(content_rect.bottom() - 8.0);
    let min_bottom = top + 96.0;
    let bottom = natural_bottom
        .max(min_bottom)
        .min(content_rect.bottom() - 8.0)
        .max(top);
    egui::Rect::from_min_max(
        egui::pos2(content_rect.left(), top),
        egui::pos2(content_rect.right(), bottom),
    )
}

pub(crate) fn message_bubble_metrics(available: f32) -> (f32, i8) {
    let outer_gap = if available < 680.0 { 12 } else { 72 };
    let fixed_margin = outer_gap as f32 + 20.0;
    let fit_width = (available - fixed_margin).max(120.0);
    let preferred = (available * 0.82).min(1080.0);
    (preferred.min(fit_width).max(120.0), outer_gap)
}

pub(crate) fn assistant_message_width(available: f32) -> f32 {
    (available - 8.0).clamp(120.0, 860.0)
}

pub(crate) fn user_message_width(available: f32, content: &str) -> f32 {
    let text_width = content
        .lines()
        .map(|line| {
            line.chars()
                .map(|ch| if ch.is_ascii() { 7.2 } else { 14.0 })
                .sum::<f32>()
        })
        .fold(0.0, f32::max);
    let preferred = text_width + 32.0;
    let maximum = (available * 0.72).clamp(96.0, 760.0);
    preferred.clamp(64.0, maximum)
}

pub(crate) fn localized_message_content(content: &str, language: Language) -> String {
    let replacements = [
        ("Plan\n", format!("{}\n", language.tr("plan"))),
        ("Reasoning\n", format!("{}\n", language.tr("reasoning"))),
        (
            "File changes\n",
            format!("{}\n", language.tr("file_changes")),
        ),
        ("Diff\n", format!("{}\n", language.tr("diff"))),
        (
            "Context added\n",
            format!("{}\n", language.tr("add_context")),
        ),
        (
            "No patch details available.",
            language.tr("no_patch_details").to_string(),
        ),
        ("status:", format!("{}:", language.tr("status"))),
    ];
    let mut next = content.to_string();
    for (from, to) in replacements {
        next = next.replace(from, &to);
    }
    next
}

pub(crate) fn run() -> eframe::Result {
    let args: Vec<String> = std::env::args().collect();
    if args.iter().any(|arg| arg == "--version" || arg == "-V") {
        println!("{APP_NAME} {APP_VERSION}");
        return Ok(());
    }

    let native_options = NativeOptions {
        viewport: ViewportBuilder::default()
            .with_inner_size([1180.0, 780.0])
            .with_min_inner_size([820.0, 560.0]),
        ..Default::default()
    };

    eframe::run_native(
        APP_NAME,
        native_options,
        Box::new(|cc| Ok(Box::new(CodexDesktopApp::new(cc)))),
    )
}

