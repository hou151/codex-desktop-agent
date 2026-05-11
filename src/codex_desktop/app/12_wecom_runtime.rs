impl CodexDesktopApp {
fn logout(&mut self) {
        self.send_request("account/logout", None, PendingRequest::Logout);
    }

    fn start_thread(&mut self, initial_input: Option<PendingUserInput>) {
        self.start_thread_with_wecom(initial_input, None);
    }

    fn start_thread_with_wecom(
        &mut self,
        initial_input: Option<PendingUserInput>,
        wecom: Option<WeComTaskContext>,
    ) {
        let mut params = json!({
            "model": self.settings.model,
            "cwd": cleaned_cwd(&self.settings.cwd),
            "approvalPolicy": self.settings.approval_policy.as_protocol(),
            "approvalsReviewer": "user",
            "sandbox": self.settings.sandbox_mode.as_protocol(),
            "config": {
                "model_reasoning_effort": self.settings.reasoning_effort.as_protocol()
            },
            "experimentalRawEvents": false,
            "persistExtendedHistory": true,
            "sessionStartSource": "clear"
        });
        insert_service_tier(&mut params, &self.settings);
        self.status = "Starting thread".to_string();
        self.send_request(
            "thread/start",
            Some(params),
            PendingRequest::ThreadStart {
                initial_input,
                wecom,
            },
        );
    }

    fn resume_thread(&mut self, thread_id: String, queued_input: Option<PendingUserInput>) {
        self.resume_thread_with_wecom(thread_id, queued_input, None);
    }

    fn resume_thread_with_wecom(
        &mut self,
        thread_id: String,
        queued_input: Option<PendingUserInput>,
        wecom: Option<WeComTaskContext>,
    ) {
        if self.resuming_threads.contains(&thread_id) {
            if let Some(input) = queued_input {
                self.queue_input_until_resume(&thread_id, input);
            }
            self.status = "Opening thread".to_string();
            return;
        }
        self.resuming_threads.insert(thread_id.clone());
        let mut params = json!({
            "threadId": thread_id,
            "model": self.settings.model,
            "cwd": cleaned_cwd(&self.settings.cwd),
            "approvalPolicy": self.settings.approval_policy.as_protocol(),
            "approvalsReviewer": "user",
            "sandbox": self.settings.sandbox_mode.as_protocol(),
            "config": {
                "model_reasoning_effort": self.settings.reasoning_effort.as_protocol()
            },
            "excludeTurns": false,
            "persistExtendedHistory": true
        });
        insert_service_tier(&mut params, &self.settings);
        self.status = "Opening thread".to_string();
        self.send_request(
            "thread/resume",
            Some(params),
            PendingRequest::ThreadResume {
                thread_id,
                queued_input,
                wecom,
            },
        );
    }

    fn refresh_thread(&mut self, thread_id: String) {
        self.send_request(
            "thread/read",
            Some(json!({ "threadId": thread_id, "includeTurns": true })),
            PendingRequest::ThreadRead { thread_id },
        );
    }

    fn send_message(&mut self) {
        let prompt = self.composer.trim().to_string();
        let image_paths = std::mem::take(&mut self.composer_image_paths);
        let file_paths = std::mem::take(&mut self.composer_file_paths);
        if prompt.is_empty() && image_paths.is_empty() && file_paths.is_empty() {
            return;
        }
        self.composer.clear();
        let workspace_context = if self.settings.auto_context_on {
            self.workspace_context_snapshot()
        } else {
            None
        };
        let input = PendingUserInput::new(prompt, image_paths, file_paths, workspace_context)
            .with_custom_instructions(self.custom_instructions_payload());
        if let Some(thread_id) = self.selected_thread_id.clone() {
            if self.busy_threads.contains(&thread_id) {
                self.handle_busy_followup(thread_id, input);
                return;
            }
            let thread_loaded = self
                .threads
                .iter()
                .find(|thread| thread.id == thread_id)
                .map(|thread| thread.loaded);
            if selected_thread_needs_resume(&thread_id, thread_loaded, &self.resumed_threads) {
                if self.resuming_threads.contains(&thread_id) {
                    self.queue_input_until_resume(&thread_id, input);
                    self.status = "Opening thread".to_string();
                    return;
                }
                self.resume_thread(thread_id, Some(input));
                return;
            }
            self.start_turn(thread_id, input);
        } else {
            self.start_thread(Some(input));
        }
    }

    fn handle_busy_followup(&mut self, thread_id: String, input: PendingUserInput) {
        match self.settings.follow_up_mode {
            FollowUpMode::Queue => {
                self.queued_followups
                    .entry(thread_id.clone())
                    .or_default()
                    .push(input);
                self.append_message(
                    &thread_id,
                    Message::new(Role::System, self.settings.language.tr("queued_followup")),
                );
            }
            FollowUpMode::Steer => self.steer_turn(thread_id, input),
            FollowUpMode::Interrupt => {
                self.queued_followups
                    .entry(thread_id.clone())
                    .or_default()
                    .insert(0, input);
                self.interrupt_turn();
            }
        }
    }

    fn start_turn(&mut self, thread_id: String, input: PendingUserInput) {
        let mut params = json!({
            "threadId": thread_id,
            "input": user_input_items(&input, &self.settings.cwd),
            "cwd": cleaned_cwd(&self.settings.cwd),
            "model": self.settings.model,
            "approvalPolicy": self.settings.approval_policy.as_protocol(),
            "approvalsReviewer": "user",
            "sandboxPolicy": self.settings.sandbox_mode.as_turn_policy(&self.settings.cwd),
            "effort": self.settings.reasoning_effort.as_protocol()
        });
        insert_service_tier(&mut params, &self.settings);
        if let Some(collaboration_mode) = self.selected_collaboration_mode_value() {
            params["collaborationMode"] = collaboration_mode;
        }
        self.append_user_input_once(&thread_id, &input);
        self.mark_thread_busy(&thread_id, true);
        self.status = "Thinking".to_string();
        self.start_turn_activity(&thread_id);
        self.send_request(
            "turn/start",
            Some(params),
            PendingRequest::TurnStart { thread_id, input },
        );
    }

    fn selected_collaboration_mode_value(&self) -> Option<Value> {
        let selected = self.settings.collaboration_mode.as_deref()?;
        let mode = self
            .collaboration_modes
            .iter()
            .find(|mode| mode.name == selected)?;
        let mode_kind = mode.mode.as_deref().unwrap_or("default");
        Some(json!({
            "mode": mode_kind,
            "settings": {
                "model": mode.model.as_deref().unwrap_or(&self.settings.model),
                "reasoning_effort": mode
                    .reasoning_effort
                    .unwrap_or(self.settings.reasoning_effort)
                    .as_protocol(),
                "developer_instructions": null
            }
        }))
    }

    fn plan_mode_name(&self) -> Option<String> {
        self.collaboration_modes
            .iter()
            .find(|mode| mode.mode.as_deref() == Some("plan"))
            .or_else(|| {
                self.collaboration_modes.iter().find(|mode| {
                    let name = mode.name.to_ascii_lowercase();
                    name.contains("plan") || name.contains("计划")
                })
            })
            .map(|mode| mode.name.clone())
    }

    fn is_plan_mode_enabled(&self) -> bool {
        let Some(selected) = self.settings.collaboration_mode.as_deref() else {
            return false;
        };
        self.collaboration_modes
            .iter()
            .find(|mode| mode.name == selected)
            .map(|mode| {
                mode.mode.as_deref() == Some("plan")
                    || mode.name.to_ascii_lowercase().contains("plan")
                    || mode.name.contains("计划")
            })
            .unwrap_or_else(|| {
                let selected = selected.to_ascii_lowercase();
                selected.contains("plan")
            })
    }

    fn set_plan_mode_enabled(&mut self, enabled: bool) {
        if enabled {
            if let Some(plan_mode) = self.plan_mode_name() {
                self.settings.collaboration_mode = Some(plan_mode);
                let _ = save_settings(&self.settings);
            } else {
                self.status = "Plan mode unavailable".to_string();
            }
        } else if self.is_plan_mode_enabled() {
            self.settings.collaboration_mode = None;
            let _ = save_settings(&self.settings);
        }
    }

    fn attach_composer_path(&mut self, path: String) {
        let trimmed = path.trim().trim_matches('"').trim_matches('\'').to_string();
        if trimmed.is_empty() {
            return;
        }
        let absolute = make_absolute_path(&cleaned_cwd(&self.settings.cwd), &trimmed);
        if !absolute.exists() {
            self.last_error = Some(match self.settings.language {
                Language::Zh => format!("找不到文件: {}", absolute.display()),
                Language::En => format!("File not found: {}", absolute.display()),
            });
            self.status = "Error".to_string();
            return;
        }
        let display_path = absolute.display().to_string();
        self.last_error = None;
        if is_image_path(&absolute) {
            if !self.composer_image_paths.contains(&display_path) {
                self.composer_image_paths.push(display_path);
            }
        } else if !self.composer_file_paths.contains(&display_path) {
            self.composer_file_paths.push(display_path);
        }
    }

    fn pick_and_attach_files(&mut self) {
        match pick_attachment_paths(self.settings.language) {
            Ok(paths) => {
                if !paths.is_empty() {
                    self.last_error = None;
                }
                for path in paths {
                    self.attach_composer_path(path);
                }
            }
            Err(err) => {
                self.last_error = Some(err);
                self.status = "Error".to_string();
            }
        }
    }

    fn workspace_context_snapshot(&self) -> Option<String> {
        let cwd = cleaned_cwd(&self.settings.cwd);
        let mut lines = vec![
            "Workspace context from Codex Desktop".to_string(),
            format!("cwd: {cwd}"),
            format!("model: {}", self.settings.model),
            format!(
                "reasoning_effort: {}",
                self.settings.reasoning_effort.as_protocol()
            ),
            format!("sandbox: {}", self.settings.sandbox_mode.as_protocol()),
        ];
        if let Some(thread) = self.current_thread() {
            lines.push(format!("thread: {}", thread.title));
            lines.push(format!("messages_loaded: {}", thread.messages.len()));
        }
        if let Ok(entries) = fs::read_dir(&cwd) {
            let mut names: Vec<String> = entries
                .filter_map(|entry| entry.ok())
                .filter_map(|entry| {
                    let name = entry.file_name().to_string_lossy().to_string();
                    if matches!(
                        name.as_str(),
                        ".git" | "target" | "node_modules" | "dist" | ".cache"
                    ) {
                        return None;
                    }
                    let suffix = if entry.file_type().ok()?.is_dir() {
                        "/"
                    } else {
                        ""
                    };
                    Some(format!("{name}{suffix}"))
                })
                .collect();
            names.sort();
            if !names.is_empty() {
                lines.push("top_level_files:".to_string());
                for name in names.into_iter().take(40) {
                    lines.push(format!("- {name}"));
                }
            }
        }
        if let Ok(output) = Command::new("git")
            .arg("-C")
            .arg(&cwd)
            .arg("status")
            .arg("--short")
            .output()
        {
            if output.status.success() {
                let status = String::from_utf8_lossy(&output.stdout);
                if status.trim().is_empty() {
                    lines.push("git_status: clean".to_string());
                } else {
                    lines.push("git_status:".to_string());
                    for line in status.lines().take(60) {
                        lines.push(line.to_string());
                    }
                }
            }
        }
        Some(lines.join("\n"))
    }

    fn compact_thread(&mut self) {
        let Some(thread_id) = self.selected_thread_id.clone() else {
            return;
        };
        self.status = "Compacting".to_string();
        self.send_request(
            "thread/compact/start",
            Some(json!({ "threadId": thread_id })),
            PendingRequest::ThreadAction {
                thread_id,
                action: ThreadAction::Compact,
            },
        );
    }

    #[allow(dead_code)]
    fn rollback_thread(&mut self) {
        let Some(thread_id) = self.selected_thread_id.clone() else {
            return;
        };
        self.status = "Rolling back".to_string();
        self.send_request(
            "thread/rollback",
            Some(json!({ "threadId": thread_id, "numTurns": 1 })),
            PendingRequest::ThreadAction {
                thread_id,
                action: ThreadAction::Rollback,
            },
        );
    }

    #[allow(dead_code)]
    fn fork_thread(&mut self) {
        let Some(thread_id) = self.selected_thread_id.clone() else {
            return;
        };
        let mut params = json!({
            "threadId": thread_id,
            "model": self.settings.model,
            "cwd": cleaned_cwd(&self.settings.cwd),
            "approvalPolicy": self.settings.approval_policy.as_protocol(),
            "approvalsReviewer": "user",
            "sandbox": self.settings.sandbox_mode.as_protocol(),
            "config": {
                "model_reasoning_effort": self.settings.reasoning_effort.as_protocol()
            },
            "excludeTurns": false,
            "persistExtendedHistory": true
        });
        insert_service_tier(&mut params, &self.settings);
        self.status = "Forking".to_string();
        self.send_request(
            "thread/fork",
            Some(params),
            PendingRequest::ThreadAction {
                thread_id,
                action: ThreadAction::Fork,
            },
        );
    }

    fn archive_selected_thread(&mut self) {
        let Some(thread_id) = self.selected_thread_id.clone() else {
            return;
        };
        self.archive_thread(thread_id);
    }

    fn archive_thread(&mut self, thread_id: String) {
        let method = if self.show_archived {
            "thread/unarchive"
        } else {
            "thread/archive"
        };
        let action = if self.show_archived {
            ThreadAction::Unarchive
        } else {
            ThreadAction::Archive
        };
        if let Some(thread) = self
            .threads
            .iter()
            .find(|thread| thread.id == thread_id)
            .cloned()
        {
            self.optimistic_thread_actions
                .insert(thread_id.clone(), thread);
        }
        self.threads.retain(|thread| thread.id != thread_id);
        if self.selected_thread_id.as_deref() == Some(thread_id.as_str()) {
            self.selected_thread_id = None;
        }
        self.status = match action {
            ThreadAction::Archive => "Archived".to_string(),
            ThreadAction::Unarchive => "Unarchived".to_string(),
            _ => self.status.clone(),
        };
        self.send_request(
            method,
            Some(json!({ "threadId": thread_id })),
            PendingRequest::ThreadAction { thread_id, action },
        );
    }

    fn remove_local_thread_references(&mut self, thread_id: &str) {
        self.optimistic_thread_actions.remove(thread_id);
        self.threads.retain(|thread| thread.id != thread_id);
        self.busy_threads.remove(thread_id);
        self.active_turn_ids.remove(thread_id);
        self.last_turn_ids.remove(thread_id);
        self.turn_activity.remove(thread_id);
        self.turn_diffs.remove(thread_id);
        self.change_summaries.remove(thread_id);
        self.token_usage.remove(thread_id);
        self.last_turn_elapsed_ms.remove(thread_id);
        self.pending_resume_inputs.remove(thread_id);
        self.queued_followups.remove(thread_id);
        self.wecom_replies.remove(thread_id);
        if self.selected_thread_id.as_deref() == Some(thread_id) {
            self.selected_thread_id = None;
        }
        if self.wecom_routes.contains_thread(thread_id) {
            let _ = self.wecom_routes.remove_task_by_thread(thread_id);
            self.wecom_routes_modified_at = file_modified_ms(&self.wecom_routes.path);
        }
    }

    fn restore_optimistic_thread_action(&mut self, thread_id: &str) {
        let Some(thread) = self.optimistic_thread_actions.remove(thread_id) else {
            return;
        };
        self.upsert_thread(thread);
        self.selected_thread_id = Some(thread_id.to_string());
    }

    #[allow(dead_code)]
    fn open_rename_dialog(&mut self) {
        if let Some(thread) = self.current_thread() {
            self.rename_input = thread.title.clone();
            self.show_rename = true;
        }
    }

    fn rename_thread(&mut self) {
        let Some(thread_id) = self.selected_thread_id.clone() else {
            return;
        };
        let name = self.rename_input.trim().to_string();
        if name.is_empty() {
            return;
        }
        self.send_request(
            "thread/name/set",
            Some(json!({ "threadId": thread_id, "name": name })),
            PendingRequest::ThreadAction {
                thread_id,
                action: ThreadAction::Rename,
            },
        );
    }

    fn interrupt_turn(&mut self) {
        let Some(thread_id) = self.selected_thread_id.clone() else {
            return;
        };
        let Some(turn_id) = self.active_turn_ids.get(&thread_id).cloned() else {
            return;
        };
        self.send_request(
            "turn/interrupt",
            Some(json!({ "threadId": thread_id, "turnId": turn_id })),
            PendingRequest::TurnAction {
                thread_id,
                action: TurnAction::Interrupt,
            },
        );
    }

    fn steer_turn(&mut self, thread_id: String, input: PendingUserInput) {
        let Some(turn_id) = self.active_turn_ids.get(&thread_id).cloned() else {
            self.start_turn(thread_id, input);
            return;
        };
        let user_input = user_input_items(&input, &self.settings.cwd);
        self.send_request(
            "turn/steer",
            Some(json!({
                "threadId": thread_id,
                "input": user_input,
                "expectedTurnId": turn_id
            })),
            PendingRequest::TurnAction {
                thread_id,
                action: TurnAction::Steer,
            },
        );
    }

    fn start_review(&mut self) {
        let Some(thread_id) = self.selected_thread_id.clone() else {
            return;
        };
        let instructions = self.review_instructions.trim();
        let target = if instructions.is_empty() {
            json!({ "type": "uncommittedChanges" })
        } else {
            json!({ "type": "custom", "instructions": instructions })
        };
        self.send_request(
            "review/start",
            Some(json!({
                "threadId": thread_id,
                "target": target,
                "delivery": self.settings.review_delivery.as_protocol()
            })),
            PendingRequest::ReviewStart { thread_id },
        );
    }

    fn search_context_files(&mut self) {
        let query = self.add_context_query.trim().to_string();
        if query.is_empty() {
            return;
        }
        self.send_request(
            "fuzzyFileSearch",
            Some(json!({
                "query": query,
                "roots": [cleaned_cwd(&self.settings.cwd)],
                "cancellationToken": null
            })),
            PendingRequest::FuzzyFileSearch,
        );
    }

    fn inject_context_file(&mut self, path: String) {
        let Some(thread_id) = self.selected_thread_id.clone() else {
            return;
        };
        let absolute = make_absolute_path(&cleaned_cwd(&self.settings.cwd), &path);
        let display_path = absolute.display().to_string();
        let content = match fs::read_to_string(&absolute) {
            Ok(content) => content,
            Err(err) => {
                self.last_error = Some(format!("Could not read {display_path}: {err}"));
                self.status = "Error".to_string();
                return;
            }
        };
        let text = format!(
            "Context file: {display_path}\n\n```text\n{}\n```",
            truncate_chars(&content, 120_000)
        );
        self.send_request(
            "thread/inject_items",
            Some(json!({
                "threadId": thread_id,
                "items": [{
                    "type": "message",
                    "role": "user",
                    "content": [{
                        "type": "input_text",
                        "text": text
                    }]
                }]
            })),
            PendingRequest::InjectItems {
                thread_id,
                path: display_path,
            },
        );
    }

    fn current_thread(&self) -> Option<&CodexThread> {
        let selected = self.selected_thread_id.as_deref()?;
        self.threads.iter().find(|thread| thread.id == selected)
    }

    fn current_permission_preset(&self) -> PermissionPreset {
        match (self.settings.approval_policy, self.settings.sandbox_mode) {
            (ApprovalPolicy::Never, SandboxMode::DangerFullAccess) => PermissionPreset::FullAccess,
            (ApprovalPolicy::OnFailure, _) => PermissionPreset::AutoReview,
            _ => PermissionPreset::Default,
        }
    }

    fn permission_preset_label(&self, language: Language) -> &'static str {
        self.current_permission_preset().label(language)
    }

    fn apply_permission_preset(&mut self, preset: PermissionPreset) {
        let (approval_policy, sandbox_mode) = preset.policies();
        self.settings.approval_policy = approval_policy;
        self.settings.sandbox_mode = sandbox_mode;
        let _ = save_settings(&self.settings);
    }

    fn thread_mut(&mut self, thread_id: &str) -> Option<&mut CodexThread> {
        self.threads
            .iter_mut()
            .find(|thread| thread.id == thread_id)
    }

    fn upsert_thread(&mut self, thread: CodexThread) {
        if let Some(existing) = self.thread_mut(&thread.id) {
            existing.merge_metadata(thread);
        } else {
            self.threads.push(thread);
        }
        self.threads.sort_by(|a, b| b.updated_at.cmp(&a.updated_at));
    }

    }
