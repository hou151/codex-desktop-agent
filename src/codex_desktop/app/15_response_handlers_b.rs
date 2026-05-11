impl CodexDesktopApp {
#[allow(dead_code)]
    fn ui_composer_more_menu(&mut self, ui: &mut Ui, language: Language, compact: bool) {
        ui.set_min_width(240.0);
        if compact {
            if ui.button(language.tr("add_context")).clicked() {
                self.show_add_context = true;
                ui.close();
            }
            if ui.button(language.tr("files")).clicked() {
                self.show_files = true;
                if self.file_entries.is_empty() {
                    self.read_file_browser_directory(self.file_browser_path.clone());
                }
                ui.close();
            }
            if ui.button(language.tr("terminal")).clicked() {
                self.show_terminal = true;
                ui.close();
            }
            ui.separator();
        }
        ui.label(RichText::new(language.tr("follow_up_mode")).strong());
        for mode in [
            FollowUpMode::Queue,
            FollowUpMode::Steer,
            FollowUpMode::Interrupt,
        ] {
            if ui
                .selectable_value(
                    &mut self.settings.follow_up_mode,
                    mode,
                    mode.label(language),
                )
                .clicked()
            {
                let _ = save_settings(&self.settings);
            }
        }
        ui.separator();
        ui.label(RichText::new(language.tr("collaboration")).strong());
        if ui
            .selectable_value(
                &mut self.settings.collaboration_mode,
                None,
                language.tr("default_mode"),
            )
            .clicked()
        {
            let _ = save_settings(&self.settings);
        }
        for mode in &self.collaboration_modes {
            if ui
                .selectable_value(
                    &mut self.settings.collaboration_mode,
                    Some(mode.name.clone()),
                    &mode.name,
                )
                .clicked()
            {
                let _ = save_settings(&self.settings);
            }
        }
        if self.selected_thread_id.is_some() {
            ui.separator();
            if ui.button(language.tr("compact")).clicked() {
                self.compact_thread();
                ui.close();
            }
            if ui.button(language.tr("diff")).clicked() {
                self.show_diff = true;
                ui.close();
            }
            if ui.button(language.tr("review")).clicked() {
                self.show_review = true;
                ui.close();
            }
            if ui.button(language.tr("fork")).clicked() {
                self.fork_thread();
                ui.close();
            }
            if ui.button(language.tr("rename")).clicked() {
                self.open_rename_dialog();
                ui.close();
            }
            if ui.button(language.tr("undo")).clicked() {
                self.rollback_thread();
                ui.close();
            }
            if ui.button(language.tr("metadata")).clicked() {
                self.update_thread_metadata();
                ui.close();
            }
            if ui.button(language.tr("unsubscribe")).clicked() {
                self.unsubscribe_thread();
                ui.close();
            }
            let archive_label = if self.show_archived {
                language.tr("unarchive")
            } else {
                language.tr("archive")
            };
            if ui.button(archive_label).clicked() {
                self.archive_selected_thread();
                ui.close();
            }
        }
        ui.separator();
        if ui.button(language.tr("settings")).clicked() {
            self.show_settings = true;
            ui.close();
        }
        if ui.button(language.tr("logout")).clicked() {
            self.logout();
            ui.close();
        }
    }

    fn ui_composer_add_panel(&mut self, ui: &mut Ui, language: Language) {
        let (fill, stroke) = if is_light_theme() {
            (
                Color32::from_rgb(252, 252, 253),
                Color32::from_rgb(222, 224, 228),
            )
        } else {
            (Color32::from_rgb(22, 24, 28), Color32::from_rgb(54, 58, 64))
        };
        Frame::NONE
            .fill(fill)
            .stroke(Stroke::new(1.0, stroke))
            .corner_radius(10.0)
            .inner_margin(Margin::symmetric(7, 5))
            .show(ui, |ui| {
                ui.set_width(218.0);
                ui.spacing_mut().item_spacing = Vec2::ZERO;
                if add_popup_action_row(ui, "○", language.tr("add_photos_files")).clicked() {
                    self.pick_and_attach_files();
                    ui.close();
                }
                let mut auto_context = self.settings.auto_context_on;
                if add_popup_toggle_row(
                    ui,
                    "✧",
                    language.tr("include_ide_context"),
                    &mut auto_context,
                    true,
                )
                .on_hover_text(language.tr("include_ide_context_hint"))
                .changed()
                {
                    self.settings.auto_context_on = auto_context;
                    let _ = save_settings(&self.settings);
                }
                let mut plan_mode = self.is_plan_mode_enabled();
                let plan_available = self.plan_mode_name().is_some();
                if add_popup_toggle_row(
                    ui,
                    "⌁",
                    language.tr("plan_mode"),
                    &mut plan_mode,
                    plan_available,
                )
                .on_hover_text(language.tr("plan_mode_hint"))
                .changed()
                {
                    self.set_plan_mode_enabled(plan_mode);
                }
                let enabled_skills = self
                    .skills
                    .iter()
                    .filter(|skill| skill.enabled)
                    .take(8)
                    .cloned()
                    .collect::<Vec<_>>();
                if !enabled_skills.is_empty() {
                    ui.add_space(4.0);
                    ui.separator();
                    ui.add_space(4.0);
                    ui.label(
                        RichText::new(language.tr("enabled_skills"))
                            .size(11.0)
                            .color(text_muted()),
                    );
                    for skill in enabled_skills {
                        if add_popup_action_row(ui, "$", &skill.name)
                            .on_hover_text(language.tr("use_skill"))
                            .clicked()
                        {
                            if self
                                .composer
                                .chars()
                                .last()
                                .is_some_and(|ch| !ch.is_whitespace())
                            {
                                self.composer.push(' ');
                            }
                            self.composer.push_str(&format!("${} ", skill.name));
                            ui.close();
                        }
                    }
                }
            });
    }

    fn ui_messages(&mut self, root: &mut Ui, _composer_top: f32) {
        let language = self.settings.language;
        let available = root.available_size();
        let selected_activity = self.selected_turn_activity();
        let selected_change_summary = self
            .selected_thread_id
            .as_deref()
            .and_then(|thread_id| self.turn_diffs.get(thread_id))
            .and_then(|diff| diff_summary_from_unified_diff(diff))
            .or_else(|| {
                self.selected_thread_id
                    .as_deref()
                    .and_then(|thread_id| self.change_summaries.get(thread_id).cloned())
            })
            .or_else(|| {
                selected_activity
                    .as_ref()
                    .and_then(TurnActivity::diff_summary)
            });
        Frame::NONE
            .fill(chat_panel_bg())
            .corner_radius(0.0)
            .inner_margin(Margin::symmetric(28, 18))
            .outer_margin(Margin::symmetric(18, 10))
            .show(root, |ui| {
                ui.set_min_size(Vec2::new(
                    (available.x - 36.0).max(0.0),
                    (available.y - 20.0).max(0.0),
                ));
                ui.scope(|ui| {
                    let scroll = &mut ui.spacing_mut().scroll;
                    *scroll = egui::style::ScrollStyle::thin();
                    scroll.bar_width = 9.0;
                    scroll.floating_width = 6.0;
                    scroll.floating_allocated_width = 9.0;
                    scroll.handle_min_length = 58.0;
                    scroll.bar_inner_margin = 0.0;
                    scroll.bar_outer_margin = 8.0;
                    scroll.dormant_background_opacity = 0.28;
                    scroll.active_background_opacity = 0.36;
                    scroll.interact_background_opacity = 0.46;
                    scroll.dormant_handle_opacity = 0.72;
                    scroll.active_handle_opacity = 0.86;
                    scroll.interact_handle_opacity = 1.0;
                    scroll.foreground_color = false;
                    ui.visuals_mut().extreme_bg_color = chat_scroll_track();
                    ui.visuals_mut().widgets.inactive.bg_fill = chat_scroll_thumb();
                    ui.visuals_mut().widgets.hovered.bg_fill = chat_scroll_thumb_hover();
                    ui.visuals_mut().widgets.active.bg_fill = chat_scroll_thumb_active();

                    ScrollArea::vertical()
                        .id_salt("chat-record-scroll")
                        .stick_to_bottom(true)
                        .auto_shrink([false, false])
                        .show(ui, |ui| {
                            ui.add_space(12.0);
                            if let Some(thread) = self.current_thread() {
                                let visible_messages = thread
                                    .messages
                                    .iter()
                                    .filter(|message| message.visible_in_chat())
                                    .collect::<Vec<_>>();
                                if visible_messages.is_empty() {
                                    ui.add_space((available.y * 0.5).clamp(120.0, 260.0));
                                } else {
                                    for message in visible_messages {
                                        message_bubble(ui, message, language);
                                    }
                                }
                            } else {
                                ui.add_space((available.y * 0.5).clamp(120.0, 260.0));
                            }
                            if self.selected_busy() {
                                ui.add_space(12.0);
                                thinking_panel(ui, language, selected_activity.as_ref());
                            }
                            if let Some(summary) = &selected_change_summary {
                                ui.add_space(10.0);
                                if change_summary_panel(ui, summary, language) {
                                    self.show_diff = true;
                                }
                            }
                            if self.status == "Error" {
                                if let Some(error) = &self.last_error {
                                    ui.add_space(10.0);
                                    notice_box(ui, language.tr("last_event"), error);
                                }
                            }
                            ui.add_space(
                                (self.settings.composer_height + 34.0).clamp(210.0, 410.0),
                            );
                            ui.add_space(14.0);
                        });
                });
            });
    }

    fn ui_add_context(&mut self, ctx: &EguiContext) {
        if !self.show_add_context {
            return;
        }
        let language = self.settings.language;
        let results = self.file_search_results.clone();
        egui::Window::new(language.tr("add_context"))
            .collapsible(false)
            .resizable(true)
            .default_width(660.0)
            .show(ctx, |ui| {
                ui.label(
                    RichText::new(format!(
                        "{}: {}",
                        language.tr("workspace"),
                        compact_path_label(&self.settings.cwd, language)
                    ))
                    .size(12.0)
                    .color(text_muted()),
                );
                ui.add_space(8.0);
                ui.horizontal(|ui| {
                    ui.add_sized(
                        Vec2::new((ui.available_width() - 116.0).max(280.0), 34.0),
                        app_text_edit(
                            TextEdit::singleline(&mut self.add_context_query)
                                .hint_text(language.tr("search_files")),
                        ),
                    );
                    if primary_button(ui, language.tr("search_files"), Vec2::new(104.0, 34.0))
                        .clicked()
                    {
                        self.search_context_files();
                    }
                });
                ui.horizontal(|ui| {
                    if quiet_button(ui, language.tr("start")).clicked() {
                        self.start_file_search_session();
                    }
                    if quiet_button(ui, language.tr("refresh")).clicked() {
                        self.update_file_search_session();
                    }
                    if quiet_button(ui, language.tr("stop")).clicked() {
                        self.stop_file_search_session();
                    }
                    if let Some(session_id) = &self.file_search_session_id {
                        ui.label(RichText::new(session_id).size(12.0).color(text_muted()));
                    }
                });
                ui.add_space(8.0);
                ui.horizontal(|ui| {
                    ui.add_sized(
                        Vec2::new((ui.available_width() - 84.0).max(280.0), 34.0),
                        app_text_edit(
                            TextEdit::singleline(&mut self.add_context_path)
                                .hint_text(language.tr("path")),
                        ),
                    );
                    if primary_button(ui, language.tr("inject"), Vec2::new(72.0, 34.0)).clicked() {
                        let path = self.add_context_path.trim().to_string();
                        if !path.is_empty() {
                            self.inject_context_file(path);
                        }
                    }
                });
                ui.add_space(12.0);
                ScrollArea::vertical()
                    .max_height(300.0)
                    .auto_shrink([false, false])
                    .show(ui, |ui| {
                        if results.is_empty() {
                            ui.label(RichText::new(language.tr("no_results")).color(text_muted()));
                            return;
                        }
                        for result in results {
                            Frame::NONE
                                .fill(surface())
                                .stroke(Stroke::new(1.0, border_soft()))
                                .corner_radius(8.0)
                                .inner_margin(Margin::symmetric(10, 8))
                                .show(ui, |ui| {
                                    ui.horizontal(|ui| {
                                        ui.vertical(|ui| {
                                            ui.label(
                                                RichText::new(&result.file_name)
                                                    .strong()
                                                    .color(text_primary()),
                                            );
                                            ui.label(
                                                RichText::new(format!(
                                                    "{} · {} · {} · score {}",
                                                    result.path,
                                                    compact_path(&result.root),
                                                    result.match_type,
                                                    result.score
                                                ))
                                                .size(12.0)
                                                .color(text_muted()),
                                            );
                                        });
                                        ui.with_layout(
                                            Layout::right_to_left(Align::Center),
                                            |ui| {
                                                if quiet_button(ui, language.tr("inject")).clicked()
                                                {
                                                    self.inject_context_file(result.path.clone());
                                                }
                                            },
                                        );
                                    });
                                });
                            ui.add_space(6.0);
                        }
                    });
                ui.add_space(8.0);
                if quiet_button(ui, language.tr("cancel")).clicked() {
                    self.show_add_context = false;
                }
            });
    }

    fn ui_rename(&mut self, ctx: &EguiContext) {
        if !self.show_rename {
            return;
        }
        let language = self.settings.language;
        egui::Window::new(language.tr("rename"))
            .collapsible(false)
            .resizable(false)
            .default_width(420.0)
            .show(ctx, |ui| {
                ui.label(language.tr("name"));
                ui.add_sized(
                    Vec2::new(ui.available_width(), 34.0),
                    app_text_edit(TextEdit::singleline(&mut self.rename_input)),
                );
                ui.add_space(10.0);
                ui.horizontal(|ui| {
                    if quiet_button(ui, language.tr("cancel")).clicked() {
                        self.show_rename = false;
                    }
                    if primary_button(ui, language.tr("apply"), Vec2::new(82.0, 34.0)).clicked() {
                        self.rename_thread();
                    }
                });
            });
    }

    fn ui_review(&mut self, ctx: &EguiContext) {
        if !self.show_review {
            return;
        }
        let language = self.settings.language;
        egui::Window::new(language.tr("review_title"))
            .collapsible(false)
            .resizable(true)
            .default_width(560.0)
            .show(ctx, |ui| {
                ui.label(
                    RichText::new(language.tr("review_uncommitted"))
                        .strong()
                        .color(text_primary()),
                );
                ui.add_space(10.0);
                ComboBox::from_id_salt("review_delivery")
                    .selected_text(self.settings.review_delivery.label(language))
                    .show_ui(ui, |ui| {
                        for delivery in [ReviewDeliveryMode::Inline, ReviewDeliveryMode::Detached] {
                            if ui
                                .selectable_value(
                                    &mut self.settings.review_delivery,
                                    delivery,
                                    delivery.label(language),
                                )
                                .clicked()
                            {
                                let _ = save_settings(&self.settings);
                            }
                        }
                    });
                ui.add_space(10.0);
                ui.label(language.tr("review_custom"));
                ui.add_sized(
                    Vec2::new(ui.available_width(), 120.0),
                    app_text_edit(
                        TextEdit::multiline(&mut self.review_instructions)
                            .desired_rows(5)
                            .hint_text(language.tr("review_custom")),
                    ),
                );
                ui.add_space(10.0);
                ui.horizontal(|ui| {
                    if quiet_button(ui, language.tr("cancel")).clicked() {
                        self.show_review = false;
                    }
                    if primary_button(ui, language.tr("review"), Vec2::new(92.0, 34.0)).clicked() {
                        self.start_review();
                    }
                });
            });
    }

    fn ui_wecom_binding_settings(&mut self, ui: &mut Ui, language: Language) {
        settings_group(ui, language.tr("wecom_binding"), |ui| {
            ui.horizontal_wrapped(|ui| {
                ui.label(RichText::new(language.tr("wecom_bot_id")).strong());
                let id_width = (ui.available_width() - 4.0).max(180.0);
                ui.add_sized(
                    Vec2::new(id_width, 34.0),
                    app_text_edit(
                        TextEdit::singleline(&mut self.wecom_bot_id_input)
                            .hint_text(language.tr("wecom_bot_id")),
                    ),
                );
            });
            ui.add_space(8.0);
            ui.horizontal_wrapped(|ui| {
                ui.label(RichText::new(language.tr("wecom_secret")).strong());
                let secret_width = (ui.available_width() - 72.0).max(180.0);
                let mut secret_edit = app_text_edit(
                    TextEdit::singleline(&mut self.wecom_secret_input)
                        .hint_text(language.tr("wecom_secret")),
                );
                if !self.wecom_secret_visible {
                    secret_edit = secret_edit.password(true);
                }
                ui.add_sized(Vec2::new(secret_width, 34.0), secret_edit);
                let secret_toggle = if self.wecom_secret_visible {
                    language.tr("hide_secret")
                } else {
                    language.tr("show_secret")
                };
                if quiet_button(ui, secret_toggle).clicked() {
                    self.wecom_secret_visible = !self.wecom_secret_visible;
                }
            });
            ui.add_space(8.0);
            let config_path = wecom_config_path().display().to_string();
            context_row(ui, language.tr("wecom_service"), &self.wecom_status);
            context_row(ui, language.tr("wecom_config_path"), &config_path);
            ui.horizontal_wrapped(|ui| {
                if secondary_button(ui, language.tr("wecom_open_admin"), Vec2::new(156.0, 32.0))
                    .clicked()
                {
                    open_external_url("https://work.weixin.qq.com/wework_admin/frame#apps");
                }
                if primary_button(
                    ui,
                    language.tr("wecom_save_restart"),
                    Vec2::new(156.0, 32.0),
                )
                .clicked()
                {
                    self.save_wecom_binding();
                }
            });
            if let Some(status) = &self.wecom_bind_status {
                ui.add_space(8.0);
                status_banner(ui, status);
            }
        });
    }

    fn ui_settings(&mut self, ctx: &EguiContext) {
        if !self.show_settings {
            return;
        }
        let language = self.settings.language;
        let mut open = self.show_settings;
        let mut close_requested = false;
        let screen_size = ctx.content_rect().size();
        let settings_size = Vec2::new(
            (screen_size.x * 0.74)
                .clamp(560.0, 920.0)
                .min((screen_size.x - 56.0).max(360.0)),
            (screen_size.y * 0.74)
                .clamp(440.0, 640.0)
                .min((screen_size.y - 56.0).max(320.0)),
        );
        let content_height = (settings_size.y - 100.0).max(420.0);
        let nav_width = 150.0;
        let settings_style = ctx.global_style();
        let settings_frame = Frame::window(&settings_style)
            .fill(surface())
            .stroke(Stroke::new(1.0, border_soft()))
            .corner_radius(8.0);
        egui::Window::new(language.tr("codex_settings"))
            .open(&mut open)
            .resizable(true)
            .default_size(settings_size)
            .anchor(Align2::CENTER_CENTER, Vec2::ZERO)
            .frame(settings_frame)
            .show(ctx, |ui| {
                apply_app_visuals(ui.visuals_mut());
                ui.horizontal(|ui| {
                    ui.label(
                        RichText::new(language.tr("codex_settings"))
                            .size(20.0)
                            .strong()
                            .color(text_primary()),
                    );
                    ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                        if quiet_button(ui, language.tr("cancel")).clicked() {
                            close_requested = true;
                        }
                    });
                });
                ui.add_space(12.0);
                ui.horizontal(|ui| {
                    ui.set_min_height(content_height);
                    ui.vertical(|ui| {
                        ui.set_width(nav_width);
                        ui.spacing_mut().item_spacing = Vec2::new(0.0, 6.0);
                        for tab in SETTINGS_TABS {
                            if settings_nav_button(
                                ui,
                                self.settings_tab == tab,
                                tab.label(language),
                            )
                            .clicked()
                            {
                                self.settings_tab = tab;
                                if matches!(
                                    tab,
                                    SettingsTab::Usage
                                        | SettingsTab::Plugins
                                        | SettingsTab::Skills
                                        | SettingsTab::McpServers
                                        | SettingsTab::Hooks
                                ) {
                                    self.refresh_capabilities();
                                }
                            }
                        }
                    });
                    ui.separator();
                    ui.add_space(16.0);
                    ui.vertical(|ui| {
                        ui.set_width((settings_size.x - nav_width - 48.0).max(420.0));
                        ui.label(
                            RichText::new(self.settings_tab.label(language))
                                .size(18.0)
                                .strong()
                                .color(text_primary()),
                        );
                        ui.add_space(14.0);
                        ScrollArea::vertical().auto_shrink([false, false]).show(
                            ui,
                            |ui| match self.settings_tab {
                                SettingsTab::General => self.ui_settings_general(ui, language),
                                SettingsTab::Configuration => self.ui_settings_configuration(
                                    ui,
                                    language,
                                    &mut close_requested,
                                ),
                                SettingsTab::Personalization => {
                                    self.ui_settings_personalization(ui, ctx, language)
                                }
                                SettingsTab::Skills => self.ui_settings_skills(ui, language),
                                SettingsTab::McpServers => self.ui_settings_mcp(ui, language),
                                SettingsTab::Hooks => self.ui_settings_hooks(ui, language),
                                SettingsTab::ComputerUse => {
                                    self.ui_settings_computer_use(ui, language)
                                }
                                SettingsTab::Usage => self.ui_settings_usage(ui, language),
                                SettingsTab::Plugins => self.ui_settings_plugins(ui, language),
                            },
                        );
                    });
                });
            });
        self.show_settings = open && !close_requested;
    }

    }
