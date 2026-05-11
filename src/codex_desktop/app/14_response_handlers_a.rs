impl CodexDesktopApp {
fn ui_sidebar(&mut self, root: &mut Ui) {
        let language = self.settings.language;
        let available = root.available_size();
        Frame::NONE
            .fill(sidebar_bg())
            .stroke(Stroke::new(0.0, Color32::TRANSPARENT))
            .inner_margin(Margin::symmetric(10, 12))
            .show(root, |ui| {
                ui.set_min_size(available);
                ui.horizontal(|ui| {
                    ui.label(
                        RichText::new("Codex")
                            .size(17.0)
                            .strong()
                            .color(text_primary()),
                    );
                });
                ui.add_space(6.0);
                ui.horizontal(|ui| {
                    if quiet_button(
                        ui,
                        if self.show_archived {
                            language.tr("hide_archived")
                        } else {
                            language.tr("active_archived")
                        },
                    )
                    .clicked()
                    {
                        self.show_archived = !self.show_archived;
                        self.selected_thread_id = None;
                        self.list_threads();
                    }
                });
                if let Some(account) = &self.account_label {
                    ui.add_space(2.0);
                    let account = if account == "API key account" {
                        language.tr("api_key_account")
                    } else {
                        account
                    };
                    ui.label(RichText::new(account).size(12.0).color(text_muted()));
                }
                ui.add_space(14.0);
                ui.label(
                    RichText::new(language.tr("sessions"))
                        .size(12.0)
                        .strong()
                        .color(text_muted()),
                );
                ui.add_space(6.0);
                let footer_h = 58.0;
                let list_h = (ui.available_height() - footer_h).max(120.0);
                ui.allocate_ui(Vec2::new(ui.available_width(), list_h), |ui| {
                    ScrollArea::vertical()
                        .auto_shrink([false, false])
                        .show(ui, |ui| {
                            if self.threads.is_empty() {
                                ui.add_space(8.0);
                                ui.label(
                                    RichText::new(language.tr("no_sessions"))
                                        .size(13.0)
                                        .color(text_muted()),
                                );
                                return;
                            }

                            let rows: Vec<(String, String, String, String, bool)> = self
                                .threads
                                .iter()
                                .map(|thread| {
                                    (
                                        thread.id.clone(),
                                        thread.cwd.clone(),
                                        display_thread_title(&thread.title, language),
                                        compact_path_label(&thread.cwd, language),
                                        self.busy_threads.contains(&thread.id),
                                    )
                                })
                                .collect();
                            for (id, raw_cwd, title, cwd, busy) in rows {
                                let selected =
                                    self.selected_thread_id.as_deref() == Some(id.as_str());
                                let frame_response = Frame::NONE
                                    .fill(if selected {
                                        selected_bg()
                                    } else {
                                        Color32::TRANSPARENT
                                    })
                                    .corner_radius(7.0)
                                    .inner_margin(Margin::symmetric(9, 7))
                                    .show(ui, |ui| {
                                        ui.horizontal(|ui| {
                                            let text_width =
                                                (ui.available_width() - 34.0).max(92.0);
                                            ui.vertical(|ui| {
                                                ui.set_width(text_width);
                                                let label = if busy {
                                                    format!("{title} ...")
                                                } else {
                                                    title.clone()
                                                };
                                                ui.add_sized(
                                                    Vec2::new(text_width, 18.0),
                                                    egui::Label::new(
                                                        RichText::new(label)
                                                            .size(13.0)
                                                            .color(text_primary())
                                                            .strong(),
                                                    )
                                                    .truncate(),
                                                );
                                                ui.add_space(2.0);
                                                ui.add_sized(
                                                    Vec2::new(text_width, 16.0),
                                                    egui::Label::new(
                                                        RichText::new(&cwd)
                                                            .size(11.0)
                                                            .color(text_muted()),
                                                    )
                                                    .truncate(),
                                                );
                                            });
                                            history_thread_action_button(
                                                ui,
                                                language,
                                                self.show_archived,
                                            )
                                        })
                                        .inner
                                    });
                                let action_response = frame_response.inner;
                                let row_rect = frame_response.response.rect;
                                let row_click_rect = egui::Rect::from_min_max(
                                    row_rect.min,
                                    egui::pos2(
                                        (action_response.rect.left() - 4.0).max(row_rect.left()),
                                        row_rect.bottom(),
                                    ),
                                );
                                let row_response = ui.interact(
                                    row_click_rect,
                                    ui.id().with(("history-thread", id.as_str())),
                                    egui::Sense::click(),
                                );
                                if action_response.clicked() {
                                    self.archive_thread(id.clone());
                                } else if row_response.clicked() {
                                    self.open_history_thread(id.clone(), raw_cwd.clone());
                                }
                                ui.add_space(4.0);
                            }
                        });
                });
                ui.with_layout(Layout::bottom_up(Align::LEFT), |ui| {
                    ui.horizontal(|ui| {
                        if quiet_button(ui, language.tr("refresh")).clicked() {
                            self.list_threads();
                        }
                        if quiet_button(ui, language.tr("logout")).clicked() {
                            self.logout();
                        }
                    });
                    ui.label(
                        RichText::new(format!("v{APP_VERSION}"))
                            .size(11.0)
                            .color(text_muted()),
                    );
                });
            });
    }

    fn ui_topbar(&mut self, root: &mut Ui) {
        let language = self.settings.language;
        Frame::NONE
            .fill(sidebar_bg())
            .stroke(Stroke::new(0.0, Color32::TRANSPARENT))
            .inner_margin(Margin::symmetric(18, 9))
            .show(root, |ui| {
                ui.set_min_height(56.0);
                let toolbar_rect = ui.max_rect();
                let button_rect = egui::Rect::from_center_size(
                    egui::pos2(toolbar_rect.right() - 18.0, toolbar_rect.top() + 19.0),
                    Vec2::splat(38.0),
                );
                let response = ui
                    .interact(
                        button_rect,
                        ui.id().with("topbar-settings"),
                        egui::Sense::click(),
                    )
                    .on_hover_text(language.tr("settings"));
                if response.hovered() || response.is_pointer_button_down_on() {
                    ui.painter().rect_filled(
                        button_rect.shrink(3.0),
                        8.0,
                        Color32::from_rgba_premultiplied(255, 255, 255, 14),
                    );
                }
                ui.painter().text(
                    button_rect.center(),
                    Align2::CENTER_CENTER,
                    "⚙",
                    FontId::proportional(18.0),
                    text_primary(),
                );
                if response.clicked() {
                    self.show_settings = true;
                }
            });
    }

    fn ui_composer(&mut self, root: &mut Ui) {
        let language = self.settings.language;
        let available = root.available_size();
        let mut submit_composer = false;
        let (rect, _) = root.allocate_exact_size(available, egui::Sense::hover());
        let panel = rect.shrink2(Vec2::new(26.0, 10.0));
        root.painter().rect_filled(
            panel
                .translate(Vec2::new(0.0, 6.0))
                .expand2(Vec2::new(5.0, 5.0)),
            18.0,
            Color32::from_rgba_premultiplied(0, 0, 0, 108),
        );
        root.painter().rect(
            panel,
            16.0,
            composer_bg(),
            Stroke::new(1.0, composer_border()),
            egui::StrokeKind::Inside,
        );
        root.painter().line_segment(
            [
                egui::pos2(panel.left() + 18.0, panel.top() + 1.0),
                egui::pos2(panel.right() - 18.0, panel.top() + 1.0),
            ],
            Stroke::new(1.0, Color32::from_rgb(54, 117, 139)),
        );
        let inner = panel.shrink2(Vec2::new(16.0, 13.0));
        let footer_h = 38.0;
        let attachment_count = self.composer_image_paths.len() + self.composer_file_paths.len();
        let attachment_h = if attachment_count > 0 {
            let rows = ((attachment_count as f32) / 3.0).ceil().clamp(1.0, 2.0);
            rows * 30.0
        } else {
            0.0
        };
        let min_editor_h = 58.0;
        let footer_rect = egui::Rect::from_min_max(
            egui::pos2(inner.left(), inner.bottom() - footer_h),
            inner.right_bottom(),
        );
        let attachment_rect = if attachment_count > 0 {
            Some(egui::Rect::from_min_max(
                egui::pos2(inner.left(), footer_rect.top() - attachment_h - 8.0),
                egui::pos2(inner.right(), footer_rect.top() - 8.0),
            ))
        } else {
            None
        };
        let editor_top = inner.top();
        let editor_bottom_limit = attachment_rect
            .as_ref()
            .map(|rect| rect.top() - 8.0)
            .unwrap_or(footer_rect.top() - 10.0);
        let editor_bottom = editor_bottom_limit.max(editor_top + min_editor_h);
        let editor_rect = egui::Rect::from_min_max(
            egui::pos2(inner.left(), editor_top),
            egui::pos2(inner.right(), editor_bottom.min(footer_rect.top() - 8.0)),
        );

        root.scope_builder(egui::UiBuilder::new().max_rect(editor_rect), |ui| {
            ui.set_clip_rect(editor_rect);
            ui.spacing_mut().item_spacing = Vec2::new(6.0, 4.0);
            let content_height =
                composer_editor_content_height(&self.composer, editor_rect.width());
            let editor_height = content_height.max(editor_rect.height());
            let needs_scroll = content_height > editor_rect.height() + 2.0;
            let scroll_bar_visibility = if needs_scroll {
                egui::scroll_area::ScrollBarVisibility::AlwaysVisible
            } else {
                egui::scroll_area::ScrollBarVisibility::AlwaysHidden
            };
            let text_width = if needs_scroll {
                (editor_rect.width() - 12.0).max(24.0)
            } else {
                editor_rect.width()
            };
            let scroll_output = ScrollArea::vertical()
                .id_salt("composer_editor_scroll")
                .auto_shrink([false, false])
                .scroll_bar_visibility(scroll_bar_visibility)
                .max_height(editor_rect.height())
                .show(ui, |ui| {
                    ui.set_width(editor_rect.width());
                    let editor = TextEdit::multiline(&mut self.composer)
                        .desired_width(text_width)
                        .desired_rows(4)
                        .hint_text(RichText::new(language.tr("composer_hint")).color(text_muted()))
                        .lock_focus(true)
                        .frame(Frame::NONE);
                    ui.add_sized(Vec2::new(text_width, editor_height), editor)
                });
            if needs_scroll {
                paint_composer_editor_scrollbar(
                    ui,
                    editor_rect,
                    scroll_output.content_size.y,
                    scroll_output.state.offset.y,
                );
            }
            let editor_response = scroll_output.inner;
            if editor_response.has_focus() {
                let enter_pressed = ui.input(|input| input.key_pressed(egui::Key::Enter));
                let shift = ui.input(|input| input.modifiers.shift);
                let command = ui.input(|input| input.modifiers.command || input.modifiers.ctrl);
                submit_composer = match self.settings.composer_enter_behavior {
                    ComposerEnterBehavior::Enter => enter_pressed && !shift,
                    ComposerEnterBehavior::CmdIfMultiline => enter_pressed && command,
                };
            }
        });

        if let Some(attachment_rect) = attachment_rect {
            root.scope_builder(egui::UiBuilder::new().max_rect(attachment_rect), |ui| {
                self.ui_composer_attachments(ui, language);
            });
        }

        root.scope_builder(egui::UiBuilder::new().max_rect(footer_rect), |ui| {
            self.ui_composer_footer(ui, language);
        });
        if submit_composer {
            self.send_message();
        }
    }

    fn ui_composer_resize_handle(
        &mut self,
        ui: &mut Ui,
        composer_rect: egui::Rect,
        min_height: f32,
        max_height: f32,
    ) {
        let handle_y = composer_rect.top() + 10.0;
        let hit_rect = egui::Rect::from_min_max(
            egui::pos2(composer_rect.left() + 34.0, handle_y - 8.0),
            egui::pos2(composer_rect.right() - 34.0, handle_y + 8.0),
        );
        let response = ui
            .interact(
                hit_rect,
                ui.id().with("composer-resize-handle"),
                egui::Sense::drag(),
            )
            .on_hover_text(self.settings.language.tr("resize"));

        let (pointer_pos, pointer_pressed, pointer_down) = ui.ctx().input(|input| {
            (
                input.pointer.interact_pos(),
                input.pointer.primary_pressed(),
                input.pointer.primary_down(),
            )
        });
        let pointer_on_handle = pointer_pos.is_some_and(|pos| hit_rect.contains(pos));
        let drag_begin = response.drag_started() || (pointer_pressed && pointer_on_handle);
        if drag_begin {
            self.composer_resize_start_height =
                Some(self.settings.composer_height.clamp(min_height, max_height));
            self.composer_resize_start_pointer_y = pointer_pos.map(|pos| pos.y);
        }

        let manual_drag_active = self.composer_resize_start_height.is_some()
            && self.composer_resize_start_pointer_y.is_some();
        if response.hovered() || pointer_on_handle || response.dragged() || manual_drag_active {
            ui.ctx().set_cursor_icon(egui::CursorIcon::ResizeVertical);
        }

        if manual_drag_active && pointer_down {
            let start_height = self
                .composer_resize_start_height
                .unwrap_or(self.settings.composer_height.clamp(min_height, max_height));
            let start_pointer_y = self.composer_resize_start_pointer_y.unwrap_or_else(|| {
                pointer_pos.map(|pos| pos.y).unwrap_or(
                    response
                        .interact_pointer_pos()
                        .map(|pos| pos.y)
                        .unwrap_or(0.0),
                )
            });
            let current_pointer_y = pointer_pos
                .or_else(|| response.interact_pointer_pos())
                .map(|pos| pos.y)
                .unwrap_or(start_pointer_y);
            let next = (start_height - (current_pointer_y - start_pointer_y))
                .clamp(min_height, max_height);
            if (next - self.settings.composer_height).abs() >= 0.5 {
                self.settings.composer_height = next;
                ui.ctx().request_repaint();
            }
        }
        if manual_drag_active && !pointer_down {
            self.settings.composer_height =
                self.settings.composer_height.clamp(min_height, max_height);
            self.composer_resize_start_height = None;
            self.composer_resize_start_pointer_y = None;
            let _ = save_settings(&self.settings);
        }

        let active = response.dragged() || manual_drag_active;
        let hovered = response.hovered() || pointer_on_handle;
        let grip_width = if active { 72.0 } else { 48.0 };
        let grip_rect = egui::Rect::from_center_size(
            egui::pos2(composer_rect.center().x, handle_y),
            Vec2::new(grip_width, 3.0),
        );
        let color = if active {
            accent()
        } else if hovered {
            Color32::from_rgb(92, 178, 202)
        } else {
            Color32::from_rgba_premultiplied(150, 166, 178, 80)
        };
        ui.painter().rect_filled(grip_rect, 2.0, color);
    }

    fn ui_composer_attachments(&mut self, ui: &mut Ui, language: Language) {
        ui.spacing_mut().item_spacing = Vec2::new(6.0, 5.0);
        ui.horizontal_wrapped(|ui| {
            let mut remove_image = None;
            for (index, path) in self.composer_image_paths.iter().enumerate() {
                if attachment_chip(
                    ui,
                    language.tr("image_attached"),
                    &compact_path(path),
                    active_text(),
                )
                .clicked()
                {
                    remove_image = Some(index);
                }
            }
            if let Some(index) = remove_image {
                self.composer_image_paths.remove(index);
            }

            let mut remove_file = None;
            for (index, path) in self.composer_file_paths.iter().enumerate() {
                if attachment_chip(
                    ui,
                    language.tr("attached_file"),
                    &compact_path(path),
                    text_secondary(),
                )
                .clicked()
                {
                    remove_file = Some(index);
                }
            }
            if let Some(index) = remove_file {
                self.composer_file_paths.remove(index);
            }
        });
    }

    fn ui_composer_footer(&mut self, ui: &mut Ui, language: Language) {
        apply_app_visuals(ui.visuals_mut());
        let total_w = ui.available_width();
        let compact = total_w < 760.0;
        ui.allocate_ui_with_layout(
            Vec2::new(total_w, 38.0),
            Layout::left_to_right(Align::Center),
            |ui| {
                let left_w = match language {
                    Language::Zh => 158.0,
                    Language::En => 176.0,
                };
                ui.allocate_ui_with_layout(
                    Vec2::new(left_w, 38.0),
                    Layout::left_to_right(Align::Center),
                    |ui| {
                        ui.spacing_mut().item_spacing = Vec2::new(6.0, 0.0);
                        self.ui_permission_preset_menu(ui, language);
                        ui.menu_button(
                            RichText::new("+").size(18.0).strong().color(text_primary()),
                            |ui| self.ui_composer_add_panel(ui, language),
                        )
                        .response
                        .on_hover_text(language.tr("add_menu"));
                    },
                );
                let right_w = (total_w - left_w - 8.0).max(0.0);
                ui.allocate_ui_with_layout(
                    Vec2::new(right_w, 38.0),
                    Layout::right_to_left(Align::Center),
                    |ui| {
                        ui.spacing_mut().item_spacing = Vec2::new(7.0, 0.0);
                        let can_send = !self.composer.trim().is_empty()
                            || !self.composer_image_paths.is_empty()
                            || !self.composer_file_paths.is_empty();
                        if send_arrow_button(ui, language, can_send).clicked() {
                            self.send_message();
                        }
                        self.ui_model_strength_menu(ui, language, compact);
                        let provider = model_provider_display_name(
                            self.settings.login_method,
                            &self.settings.api_base_url,
                            &self.settings.model,
                        );
                        provider_badge(ui, &provider);
                    },
                );
            },
        );
    }

    fn ui_permission_preset_menu(&mut self, ui: &mut Ui, language: Language) {
        apply_app_visuals(ui.visuals_mut());
        ComboBox::from_id_salt("permission_preset_footer")
            .width(match language {
                Language::Zh => 118.0,
                Language::En => 136.0,
            })
            .selected_text(self.permission_preset_label(language))
            .show_ui(ui, |ui| {
                ui.set_min_width(190.0);
                for preset in [
                    PermissionPreset::Default,
                    PermissionPreset::AutoReview,
                    PermissionPreset::FullAccess,
                ] {
                    if ui
                        .selectable_label(
                            self.current_permission_preset() == preset,
                            preset.label(language),
                        )
                        .clicked()
                    {
                        self.apply_permission_preset(preset);
                    }
                }
            });
    }

    fn ui_model_strength_menu(&mut self, ui: &mut Ui, language: Language, compact: bool) {
        apply_app_visuals(ui.visuals_mut());
        let usage_display = self
            .settings
            .login_method
            .supports_account_usage()
            .then_some(self.rate_limit_display.as_ref())
            .flatten();
        let selected = model_menu_summary(&self.settings, usage_display, language, compact);
        let model_choices = composer_model_choices(&self.settings, &self.model_choices);
        let rate_limit_display = usage_display.cloned();
        let show_speed = self.settings.login_method == LoginAuthMethod::ChatGpt;
        ui.menu_button(selected, |ui| {
            ui.set_min_width(if compact { 240.0 } else { 300.0 });
            ui.label(RichText::new(language.tr("model")).strong());
            if let Some(display) = &rate_limit_display {
                quota_summary_panel(ui, language, display);
                ui.add_space(6.0);
            }
            ScrollArea::vertical()
                .max_height(220.0)
                .auto_shrink([false, true])
                .show(ui, |ui| {
                    for model in model_choices {
                        if ui
                            .selectable_label(self.settings.model == model, &model)
                            .clicked()
                        {
                            self.settings.model = model.clone();
                            let _ = save_settings(&self.settings);
                            ui.close();
                        }
                    }
                });
            if self.settings.login_method == LoginAuthMethod::ApiKey
                && self.model_choices.len() > MAX_COMPOSER_MODEL_CHOICES
            {
                let hint = match language {
                    Language::Zh => "已精简为聊天/推理模型",
                    Language::En => "Showing chat/reasoning models",
                };
                ui.label(RichText::new(hint).size(11.0).color(text_muted()));
            }
            ui.add_space(6.0);
            ui.separator();
            ui.label(RichText::new(language.tr("reasoning_effort")).strong());
            ui.horizontal_wrapped(|ui| {
                for effort in [
                    ReasoningEffort::Low,
                    ReasoningEffort::Medium,
                    ReasoningEffort::High,
                    ReasoningEffort::XHigh,
                ] {
                    if settings_segment_button(
                        ui,
                        self.settings.reasoning_effort == effort,
                        effort.label(language),
                    )
                    .clicked()
                    {
                        self.settings.reasoning_effort = effort;
                        let _ = save_settings(&self.settings);
                        ui.close();
                    }
                }
            });
            if show_speed {
                ui.separator();
                ui.label(RichText::new(language.tr("speed")).strong());
                for tier in [ServiceTier::Standard, ServiceTier::Fast] {
                    let selected = self.settings.service_tier == tier;
                    let response = ui
                        .selectable_label(selected, tier.label(language))
                        .on_hover_text(tier.description(language));
                    if response.clicked() {
                        self.settings.service_tier = tier;
                        let _ = save_settings(&self.settings);
                        ui.close();
                    }
                    ui.label(
                        RichText::new(tier.description(language))
                            .size(11.0)
                            .color(text_muted()),
                    );
                    ui.add_space(2.0);
                }
            }
        })
        .response
        .on_hover_text(match language {
            Language::Zh => "选择模型和推理强度",
            Language::En => "Choose model and reasoning effort",
        });
    }

    }
