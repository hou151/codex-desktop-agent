pub(crate) fn pending_user_message_already_visible(messages: &[Message], content: &str) -> bool {
    messages
        .iter()
        .rev()
        .take_while(|message| message.role != Role::Assistant)
        .any(|message| message.role == Role::User && message.content == content)
}

impl CodexDesktopApp {
    fn append_message(&mut self, thread_id: &str, message: Message) {
        if let Some(thread) = self.thread_mut(thread_id) {
            if message.role == Role::User && thread.preview.trim().is_empty() {
                thread.preview = message.content.lines().next().unwrap_or("").to_string();
                thread.title = thread.preview.chars().take(56).collect();
            }
            thread.messages.push(message);
            thread.updated_at = now();
            thread.loaded = true;
        }
    }

    fn append_user_input_once(&mut self, thread_id: &str, input: &PendingUserInput) {
        let content = input.summary(self.settings.language);
        if content.trim().is_empty() || self.user_input_already_visible(thread_id, &content) {
            return;
        }
        self.append_message(thread_id, Message::new(Role::User, content));
    }

    fn user_input_already_visible(&self, thread_id: &str, content: &str) -> bool {
        self.threads
            .iter()
            .find(|thread| thread.id == thread_id)
            .is_some_and(|thread| pending_user_message_already_visible(&thread.messages, content))
    }

    fn upsert_item_message(&mut self, thread_id: &str, item_id: &str, role: Role, content: String) {
        if content.trim().is_empty() {
            return;
        }
        if let Some(thread) = self.thread_mut(thread_id) {
            if let Some(existing) = thread
                .messages
                .iter_mut()
                .find(|message| message.item_id.as_deref() == Some(item_id))
            {
                existing.role = role;
                existing.content = content;
            } else {
                thread
                    .messages
                    .push(Message::new(role, content).with_item_id(Some(item_id.to_string())));
            }
            thread.loaded = true;
            thread.updated_at = now();
        }
    }

    fn append_agent_delta(&mut self, thread_id: &str, item_id: &str, delta: &str) {
        if let Some(thread) = self.thread_mut(thread_id) {
            if let Some(existing) = thread
                .messages
                .iter_mut()
                .find(|message| message.item_id.as_deref() == Some(item_id))
            {
                existing.content.push_str(delta);
            } else {
                thread.messages.push(
                    Message::new(Role::Assistant, delta.to_string())
                        .with_item_id(Some(item_id.to_string())),
                );
            }
            thread.loaded = true;
            thread.updated_at = now();
        }
    }

    fn start_turn_activity(&mut self, thread_id: &str) {
        self.turn_activity
            .entry(thread_id.to_string())
            .or_insert_with(TurnActivity::new);
    }

    fn record_turn_activity(&mut self, thread_id: &str, summary: impl Into<String>) {
        self.turn_activity
            .entry(thread_id.to_string())
            .or_insert_with(TurnActivity::new)
            .push(summary);
    }

    fn record_command_activity(
        &mut self,
        thread_id: &str,
        item_id: &str,
        command: &str,
        completed: bool,
    ) {
        let language = self.settings.language;
        self.turn_activity
            .entry(thread_id.to_string())
            .or_insert_with(TurnActivity::new)
            .record_command(item_id, command, completed, language);
    }

    fn record_file_change_activity(
        &mut self,
        thread_id: &str,
        changes: Option<&Value>,
        completed: bool,
    ) {
        let entries = file_change_entries(changes);
        if !entries.is_empty() {
            let summary = diff_summary_from_entries(&entries);
            if summary.additions > 0 || summary.deletions > 0 {
                self.change_summaries.insert(thread_id.to_string(), summary);
            }
        }
        let language = self.settings.language;
        self.turn_activity
            .entry(thread_id.to_string())
            .or_insert_with(TurnActivity::new)
            .record_file_changes(changes, completed, language);
    }

    fn thread_id_for_activity_event(&self, params: &Value) -> Option<String> {
        for key in ["threadId", "thread_id"] {
            if let Some(thread_id) = params.get(key).and_then(Value::as_str) {
                if !thread_id.trim().is_empty() {
                    return Some(thread_id.to_string());
                }
            }
        }
        let turn_id = ["turnId", "turn_id"]
            .into_iter()
            .find_map(|key| params.get(key).and_then(Value::as_str))?;
        for (thread_id, active_turn_id) in &self.active_turn_ids {
            if active_turn_id == turn_id {
                return Some(thread_id.clone());
            }
        }
        for (thread_id, last_turn_id) in &self.last_turn_ids {
            if last_turn_id == turn_id {
                return Some(thread_id.clone());
            }
        }
        None
    }

    fn selected_or_busy_thread_id(&self) -> Option<String> {
        self.selected_thread_id
            .clone()
            .or_else(|| self.busy_threads.iter().next().cloned())
    }

    fn activity_event_turn_is_active(&self, params: &Value, thread_id: &str) -> bool {
        let turn_id = ["turnId", "turn_id"]
            .into_iter()
            .find_map(|key| params.get(key).and_then(Value::as_str));
        if let Some(turn_id) = turn_id {
            return self
                .active_turn_ids
                .get(thread_id)
                .is_some_and(|active_turn_id| active_turn_id == turn_id);
        }
        self.busy_threads.contains(thread_id)
    }

    fn finish_turn_activity(&mut self, thread_id: &str) -> Option<u64> {
        self.turn_activity
            .remove(thread_id)
            .map(|activity| activity.elapsed_ms())
    }

    fn selected_turn_activity(&self) -> Option<TurnActivity> {
        let thread_id = self.selected_thread_id.as_deref()?;
        self.turn_activity.get(thread_id).cloned()
    }

    fn decorate_last_assistant_message(&mut self, thread_id: &str, thinking_ms: u64) {
        if let Some(thread) = self.thread_mut(thread_id) {
            if let Some(message) = thread
                .messages
                .iter_mut()
                .rev()
                .find(|message| message.role == Role::Assistant)
            {
                message.thinking_ms = Some(thinking_ms);
            }
        }
    }

    fn append_selected_system_message(&mut self, content: String) {
        if let Some(thread_id) = self.selected_thread_id.clone() {
            self.append_message(&thread_id, Message::new(Role::System, content));
        } else {
            self.last_error = Some(content);
        }
    }

    fn mark_thread_busy(&mut self, thread_id: &str, busy: bool) {
        if busy {
            self.busy_threads.insert(thread_id.to_string());
        } else {
            self.busy_threads.remove(thread_id);
        }
    }

    fn run_next_queued_followup(&mut self, thread_id: String) {
        let next = self
            .queued_followups
            .get_mut(&thread_id)
            .and_then(|queue| (!queue.is_empty()).then(|| queue.remove(0)));
        if self
            .queued_followups
            .get(&thread_id)
            .is_some_and(Vec::is_empty)
        {
            self.queued_followups.remove(&thread_id);
        }
        if let Some(input) = next {
            self.start_turn(thread_id, input);
        }
    }

    fn queue_input_until_resume(&mut self, thread_id: &str, input: PendingUserInput) {
        self.pending_resume_inputs
            .entry(thread_id.to_string())
            .or_default()
            .push(input);
    }

    fn start_resume_inputs(&mut self, thread_id: String, first_input: Option<PendingUserInput>) {
        let mut inputs = Vec::new();
        if let Some(input) = first_input {
            inputs.push(input);
        }
        if let Some(mut pending) = self.pending_resume_inputs.remove(&thread_id) {
            inputs.append(&mut pending);
        }
        if let Some(first) = inputs.first().cloned() {
            self.start_turn(thread_id.clone(), first);
            for input in inputs.into_iter().skip(1) {
                self.queued_followups
                    .entry(thread_id.clone())
                    .or_default()
                    .push(input);
            }
        }
    }

    fn open_history_thread(&mut self, thread_id: String, cwd: String) {
        self.selected_thread_id = Some(thread_id.clone());
        if !cwd.trim().is_empty() && cleaned_cwd(&self.settings.cwd) != cleaned_cwd(&cwd) {
            self.settings.cwd = cleaned_cwd(&cwd);
            self.file_browser_path = self.settings.cwd.clone();
            let _ = save_settings(&self.settings);
        }
        self.status = "Opening thread".to_string();
        if self.resumed_threads.contains(&thread_id) {
            self.refresh_thread(thread_id);
        } else {
            self.resume_thread(thread_id, None);
        }
    }

    fn maybe_notify_turn_completed(&self, thread_id: &str) {
        if !self.settings.desktop_notifications {
            return;
        }
        let title = self
            .threads
            .iter()
            .find(|thread| thread.id == thread_id)
            .map(|thread| display_thread_title(&thread.title, self.settings.language))
            .unwrap_or_else(|| APP_NAME.to_string());
        send_desktop_notification(APP_NAME, &title);
    }

    fn selected_busy(&self) -> bool {
        self.selected_thread_id
            .as_ref()
            .is_some_and(|id| self.busy_threads.contains(id))
    }

    fn toggle_desktop_notifications(&mut self) {
        self.settings.desktop_notifications = !self.settings.desktop_notifications;
        let _ = save_settings(&self.settings);
        if self.settings.desktop_notifications {
            send_desktop_notification(APP_NAME, "Notifications enabled");
        }
    }

    fn toggle_prevent_sleep(&mut self) {
        self.settings.prevent_sleep = !self.settings.prevent_sleep;
        let _ = save_settings(&self.settings);
        self.update_sleep_inhibitor();
    }

    fn update_sleep_inhibitor(&mut self) {
        if !self.settings.prevent_sleep {
            if let Some(mut child) = self.sleep_inhibitor.take() {
                let _ = child.kill();
                let _ = child.wait();
            }
            self.interface_summary = Some(
                self.settings
                    .language
                    .tr("prevent_sleep_disabled")
                    .to_string(),
            );
            return;
        }
        if self.sleep_inhibitor.is_some() {
            self.interface_summary = Some(
                self.settings
                    .language
                    .tr("prevent_sleep_enabled")
                    .to_string(),
            );
            return;
        }
        #[cfg(target_os = "linux")]
        {
            match Command::new("systemd-inhibit")
                .args([
                    "--what=sleep",
                    "--why=Codex Desktop active task",
                    "--mode=block",
                    "sleep",
                    "infinity",
                ])
                .stdin(Stdio::null())
                .stdout(Stdio::null())
                .stderr(Stdio::null())
                .spawn()
            {
                Ok(child) => {
                    self.sleep_inhibitor = Some(child);
                    self.interface_summary = Some(
                        self.settings
                            .language
                            .tr("prevent_sleep_enabled")
                            .to_string(),
                    );
                }
                Err(err) => {
                    let message = format!("prevent sleep unavailable: {err}");
                    self.last_error = Some(message.clone());
                    self.interface_summary = Some(message);
                    self.settings.prevent_sleep = false;
                    let _ = save_settings(&self.settings);
                }
            }
        }
        #[cfg(not(target_os = "linux"))]
        {
            let message = "prevent sleep is currently implemented for Linux builds.".to_string();
            self.last_error = Some(message.clone());
            self.interface_summary = Some(message);
            self.settings.prevent_sleep = false;
            let _ = save_settings(&self.settings);
        }
    }

    fn toggle_language(&mut self) {
        self.settings.locale_override = match self.settings.language {
            Language::Zh => LocaleOverride::En,
            Language::En => LocaleOverride::Zh,
        };
        self.settings.language = self.settings.locale_override.resolved_language();
        let _ = save_settings(&self.settings);
    }

    fn ui_booting(&mut self, root: &mut Ui) {
        let language = self.settings.language;
        Frame::NONE.fill(app_bg()).show(root, |ui| {
            ui.set_min_size(ui.available_size());
            ui.horizontal(|ui| {
                ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                    if quiet_button(ui, language.toggle_label()).clicked() {
                        self.toggle_language();
                    }
                });
            });
            ui.vertical_centered(|ui| {
                ui.add_space((ui.available_height() * 0.24).clamp(120.0, 190.0));
                ui.label(
                    RichText::new("Codex")
                        .size(28.0)
                        .strong()
                        .color(text_primary()),
                );
                ui.add_space(8.0);
                ui.label(
                    RichText::new(status_label(language, &self.status))
                        .size(15.0)
                        .color(text_secondary()),
                );
                ui.add_space(10.0);
                ui.label(
                    RichText::new(&self.server_status)
                        .size(12.0)
                        .color(text_muted()),
                );
                if let Some(error) = &self.last_error {
                    ui.add_space(18.0);
                    notice_box(ui, language.tr("last_event"), error);
                }
            });
        });
    }

    fn ui_login(&mut self, root: &mut Ui) {
        let language = self.settings.language;
        Frame::NONE.fill(app_bg()).show(root, |ui| {
            ui.set_min_size(ui.available_size());
            ui.add_space(20.0);
            Frame::NONE
                .inner_margin(Margin::symmetric(28, 0))
                .show(ui, |ui| {
                    ui.horizontal(|ui| {
                        ui.label(
                            RichText::new("Codex")
                                .size(20.0)
                                .strong()
                                .color(text_primary()),
                        );
                        ui.label(
                            RichText::new(language.tr("app_subtitle"))
                                .size(13.0)
                                .color(text_muted()),
                        );
                        ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                            if quiet_button(ui, language.toggle_label()).clicked() {
                                self.toggle_language();
                            }
                        });
                    });
                });
            ui.add_space((ui.available_height() * 0.12).clamp(56.0, 110.0));
            ui.vertical_centered(|ui| {
                ui.label(
                    RichText::new(language.tr("login_title_account"))
                        .size(32.0)
                        .strong()
                        .color(text_primary()),
                );
                ui.add_space(8.0);
                ui.label(
                    RichText::new(language.tr("login_subtitle_account"))
                        .size(15.0)
                        .color(text_secondary()),
                );
                ui.add_space(30.0);
                let form_width = ui.available_width().clamp(320.0, 460.0);
                Frame::NONE
                    .fill(surface())
                    .stroke(Stroke::new(1.0, border()))
                    .corner_radius(8.0)
                    .inner_margin(Margin::same(28))
                    .show(ui, |ui| {
                        ui.set_width(form_width);
                        ui.label(
                            RichText::new(language.tr("login_method"))
                                .size(13.0)
                                .color(text_secondary()),
                        );
                        ui.add_space(6.0);
                        ui.horizontal(|ui| {
                            let half = (form_width - 8.0) / 2.0;
                            for method in [LoginAuthMethod::ApiKey, LoginAuthMethod::ChatGpt] {
                                let selected = self.settings.login_method == method;
                                let response = if selected {
                                    primary_button(
                                        ui,
                                        method.label(language),
                                        Vec2::new(half, 36.0),
                                    )
                                } else {
                                    secondary_button(
                                        ui,
                                        method.label(language),
                                        Vec2::new(half, 36.0),
                                    )
                                };
                                if response.clicked() {
                                    self.set_login_method(method);
                                }
                            }
                        });
                        ui.add_space(18.0);
                        match self.settings.login_method {
                            LoginAuthMethod::ApiKey => {
                                ui.label(RichText::new(language.tr("api_key")).size(18.0).strong());
                                ui.add_space(5.0);
                                ui.label(
                                    RichText::new(language.tr("login_help"))
                                        .color(text_secondary()),
                                );
                                ui.add_space(18.0);
                                let entry = TextEdit::singleline(&mut self.api_key_input)
                                    .password(true)
                                    .hint_text("sk-...")
                                    .background_color(input_bg())
                                    .text_color(text_primary());
                                let response = ui.add_sized(Vec2::new(form_width, 40.0), entry);
                                if response.lost_focus()
                                    && ui.input(|input| input.key_pressed(egui::Key::Enter))
                                {
                                    self.validate_key();
                                }
                                ui.add_space(12.0);
                                ui.label(
                                    RichText::new(language.tr("api_base_url"))
                                        .size(13.0)
                                        .color(text_secondary()),
                                );
                                let endpoint_response = ui.add_sized(
                                    Vec2::new(form_width, 34.0),
                                    TextEdit::singleline(&mut self.settings.api_base_url)
                                        .hint_text(DEFAULT_API_BASE_URL)
                                        .background_color(input_bg())
                                        .text_color(text_primary()),
                                );
                                if endpoint_response.changed() {
                                    let _ = save_settings(&self.settings);
                                }
                                if endpoint_response.lost_focus() {
                                    self.settings.api_base_url =
                                        normalize_api_base_url(&self.settings.api_base_url);
                                    let _ = save_settings(&self.settings);
                                }
                                endpoint_response.on_hover_text(language.tr("api_base_url_hint"));
                                ui.add_space(14.0);
                                if primary_button(
                                    ui,
                                    language.tr("load"),
                                    Vec2::new(form_width, 42.0),
                                )
                                .clicked()
                                {
                                    self.validate_key();
                                }
                            }
                            LoginAuthMethod::ChatGpt => {
                                ui.label(
                                    RichText::new(language.tr("chatgpt_account"))
                                        .size(18.0)
                                        .strong(),
                                );
                                ui.add_space(5.0);
                                ui.label(
                                    RichText::new(language.tr("chatgpt_login_help"))
                                        .color(text_secondary()),
                                );
                                ui.add_space(18.0);
                                if primary_button(
                                    ui,
                                    language.tr("chatgpt_login"),
                                    Vec2::new(form_width, 42.0),
                                )
                                .clicked()
                                {
                                    self.start_chatgpt_login();
                                }
                                if let Some(code) = &self.chatgpt_user_code {
                                    ui.add_space(12.0);
                                    context_row(ui, language.tr("auth_code"), code);
                                }
                                if let Some(url) = self.chatgpt_login_url.clone() {
                                    ui.add_space(8.0);
                                    if secondary_button(
                                        ui,
                                        language.tr("open_auth_link"),
                                        Vec2::new(form_width, 34.0),
                                    )
                                    .clicked()
                                    {
                                        open_external_url(&url);
                                    }
                                    ui.label(RichText::new(url).size(12.0).color(text_muted()));
                                }
                            }
                        }
                        if let Some(error) = &self.login_error {
                            ui.add_space(12.0);
                            let is_loading = error == language.tr("logging_in")
                                || error == language.tr("opening_browser")
                                || error == language.tr("chatgpt_login_waiting")
                                || error == language.tr("chatgpt_login_success");
                            ui.label(RichText::new(error).color(if is_loading {
                                text_secondary()
                            } else {
                                danger()
                            }));
                        }
                        ui.add_space(14.0);
                        ui.label(
                            RichText::new(language.tr("key_storage"))
                                .size(12.0)
                                .color(text_muted()),
                        );
                    });
            });
        });
    }

    fn ui_chat(&mut self, root: &mut Ui, ctx: &EguiContext) {
        let full = root.available_size();
        let has_attachments =
            !self.composer_image_paths.is_empty() || !self.composer_file_paths.is_empty();
        let (sidebar_w, topbar_h, min_composer_h) =
            chat_layout_metrics(full.x, has_attachments, false);
        let main_h = (full.y - topbar_h).max(0.0);
        let max_composer_h = composer_max_height(main_h, min_composer_h);
        let composer_h = self
            .settings
            .composer_height
            .max(min_composer_h)
            .clamp(min_composer_h, max_composer_h);
        Frame::NONE.fill(app_bg()).show(root, |ui| {
            ui.set_min_size(full);
            ui.spacing_mut().item_spacing = Vec2::ZERO;
            let layout_rect = egui::Rect::from_min_size(ui.available_rect_before_wrap().min, full);
            ui.advance_cursor_after_rect(layout_rect);
            let sidebar_rect =
                egui::Rect::from_min_size(layout_rect.min, Vec2::new(sidebar_w, full.y));
            let main_rect = egui::Rect::from_min_max(
                egui::pos2(sidebar_rect.right(), layout_rect.top()),
                layout_rect.right_bottom(),
            );
            let topbar_rect =
                egui::Rect::from_min_size(main_rect.min, Vec2::new(main_rect.width(), topbar_h));
            let body_rect = egui::Rect::from_min_max(
                egui::pos2(main_rect.left(), topbar_rect.bottom()),
                main_rect.right_bottom(),
            );
            let floating_w = composer_width_for_main(main_rect.width());
            let composer_rect = egui::Rect::from_min_size(
                egui::pos2(
                    main_rect.center().x - floating_w / 2.0,
                    main_rect.bottom() - composer_h - 14.0,
                ),
                Vec2::new(floating_w, composer_h),
            );

            ui.scope_builder(
                egui::UiBuilder::new()
                    .max_rect(sidebar_rect)
                    .layout(Layout::top_down(Align::Min)),
                |ui| self.ui_sidebar(ui),
            );
            ui.scope_builder(
                egui::UiBuilder::new()
                    .max_rect(topbar_rect)
                    .layout(Layout::top_down(Align::Min)),
                |ui| self.ui_topbar(ui),
            );
            ui.scope_builder(
                egui::UiBuilder::new()
                    .max_rect(body_rect)
                    .layout(Layout::top_down(Align::Min)),
                |ui| self.ui_messages(ui, composer_rect.top()),
            );
            ui.scope_builder(
                egui::UiBuilder::new()
                    .max_rect(composer_rect)
                    .layout(Layout::top_down(Align::Min)),
                |ui| self.ui_composer(ui),
            );
            self.ui_composer_resize_handle(ui, composer_rect, min_composer_h, max_composer_h);
        });
        self.ui_approvals(ctx);
        self.ui_add_context(ctx);
        self.ui_rename(ctx);
        self.ui_review(ctx);
        self.ui_diagnostics(ctx);
        self.ui_diff(ctx);
        self.ui_terminal(ctx);
        self.ui_files(ctx);
        self.ui_realtime(ctx);
        self.ui_settings(ctx);
    }

    }
