impl CodexDesktopApp {
fn merge_wecom_route_threads(&mut self) {
        if self.show_archived {
            return;
        }
        let tasks = self.wecom_routes.all_tasks();
        let mut changed = false;
        for task in tasks {
            if self
                .threads
                .iter()
                .any(|thread| thread.id == task.thread_id)
                || self.optimistic_thread_actions.contains_key(&task.thread_id)
            {
                continue;
            }
            self.threads.push(CodexThread {
                id: task.thread_id,
                title: if task.title.trim().is_empty() {
                    "WeCom chat".to_string()
                } else {
                    task.title
                },
                preview: String::new(),
                cwd: cleaned_cwd(&self.settings.cwd),
                status: "Ready".to_string(),
                updated_at: task.updated_at,
                messages: Vec::new(),
                loaded: false,
                archived: false,
            });
            changed = true;
        }
        if changed {
            self.threads.sort_by(|a, b| b.updated_at.cmp(&a.updated_at));
        }
    }

    fn handle_thread_action_response(
        &mut self,
        thread_id: String,
        action: ThreadAction,
        result: &Value,
    ) {
        match action {
            ThreadAction::Compact => {
                self.status = "Compact started".to_string();
                self.mark_thread_busy(&thread_id, true);
            }
            ThreadAction::Rollback => {
                self.handle_thread_loaded(&thread_id, result);
                self.status = "Rolled back".to_string();
            }
            ThreadAction::Fork => {
                if let Some(raw_thread) = result.get("thread") {
                    if let Some(mut thread) = CodexThread::from_value(raw_thread) {
                        thread.loaded = true;
                        let new_id = thread.id.clone();
                        self.upsert_thread(thread);
                        self.selected_thread_id = Some(new_id);
                    }
                }
                self.status = "Forked".to_string();
            }
            ThreadAction::Archive => {
                self.optimistic_thread_actions.remove(&thread_id);
                let _ = self.wecom_routes.remove_task_by_thread(&thread_id);
                self.wecom_routes_modified_at = file_modified_ms(&self.wecom_routes.path);
                self.status = "Archived".to_string();
            }
            ThreadAction::Unarchive => {
                self.optimistic_thread_actions.remove(&thread_id);
                self.status = "Unarchived".to_string();
            }
            ThreadAction::Rename => {
                self.show_rename = false;
                self.status = "Renamed".to_string();
                self.refresh_thread(thread_id);
            }
        }
    }

    fn handle_turn_action_response(&mut self, thread_id: String, action: TurnAction) {
        match action {
            TurnAction::Interrupt => {
                self.active_turn_ids.remove(&thread_id);
                self.mark_thread_busy(&thread_id, false);
                self.status = "Interrupted".to_string();
                self.run_next_queued_followup(thread_id);
            }
            TurnAction::Steer => {
                self.status = "Steered".to_string();
                self.mark_thread_busy(&thread_id, true);
            }
        }
    }

    fn handle_model_list(&mut self, result: &Value) {
        if self.model_choices_from_api {
            return;
        }
        let models = parse_model_ids(&result.to_string());
        if !models.is_empty() {
            self.model_choices = models;
            normalize_selected_model(&mut self.settings, &self.model_choices);
            let _ = save_settings(&self.settings);
        }
    }

    fn handle_config_read(&mut self, result: &Value) {
        let config = result.get("config").unwrap_or(result);
        self.handle_hooks_from_config(config);
        let model = config
            .get("model")
            .and_then(Value::as_str)
            .unwrap_or("unset");
        let approval = config
            .get("approval_policy")
            .or_else(|| config.get("approvalPolicy"))
            .map(display_json_atom)
            .unwrap_or_else(|| "unset".to_string());
        let sandbox = config
            .get("sandbox_mode")
            .or_else(|| config.get("sandboxMode"))
            .map(display_json_atom)
            .unwrap_or_else(|| "unset".to_string());
        let layer_count = result
            .get("layers")
            .and_then(Value::as_array)
            .map(|layers| layers.len())
            .unwrap_or(0);
        self.config_summary = Some(format!(
            "model: {model}\napproval: {approval}\nsandbox: {sandbox}\nlayers: {layer_count}"
        ));
    }

    fn handle_hooks_from_config(&mut self, config: &Value) {
        let hooks = hooks_from_config(config, &cleaned_cwd(&self.settings.cwd));
        let enabled = hooks.iter().filter(|hook| hook.enabled).count();
        let trusted = hooks
            .iter()
            .filter(|hook| hook.trust_status.eq_ignore_ascii_case("trusted"))
            .count();
        self.hooks_summary = Some(format!(
            "{enabled}/{} enabled, {trusted} trusted",
            hooks.len()
        ));
        self.hooks = hooks;
    }

    fn write_config_value(&mut self) {
        let key_path = self.config_key_path.trim().to_string();
        if key_path.is_empty() {
            return;
        }
        let value = match serde_json::from_str::<Value>(self.config_value_json.trim()) {
            Ok(value) => value,
            Err(_) => {
                self.config_summary = Some(self.settings.language.tr("invalid_json").to_string());
                return;
            }
        };
        self.send_request(
            "config/value/write",
            Some(json!({
                "keyPath": key_path.clone(),
                "value": value,
                "mergeStrategy": "upsert",
                "filePath": null,
                "expectedVersion": null
            })),
            PendingRequest::ConfigValueWrite { key_path },
        );
    }

    fn write_current_config_batch(&mut self) {
        let api_base_url = normalize_api_base_url(&self.settings.api_base_url);
        let provider_prefix = format!("model_providers.{DEFAULT_MODEL_PROVIDER_ID}");
        self.send_request(
            "config/batchWrite",
            Some(json!({
                "edits": [
                    {
                        "keyPath": "model_provider",
                        "value": DEFAULT_MODEL_PROVIDER_ID,
                        "mergeStrategy": "upsert"
                    },
                    {
                        "keyPath": format!("{provider_prefix}.name"),
                        "value": model_provider_config_name(&api_base_url),
                        "mergeStrategy": "upsert"
                    },
                    {
                        "keyPath": format!("{provider_prefix}.base_url"),
                        "value": api_base_url,
                        "mergeStrategy": "upsert"
                    },
                    {
                        "keyPath": format!("{provider_prefix}.wire_api"),
                        "value": DEFAULT_WIRE_API,
                        "mergeStrategy": "upsert"
                    },
                    {
                        "keyPath": format!("{provider_prefix}.requires_openai_auth"),
                        "value": true,
                        "mergeStrategy": "upsert"
                    },
                    {
                        "keyPath": "model",
                        "value": self.settings.model,
                        "mergeStrategy": "upsert"
                    },
                    {
                        "keyPath": "model_reasoning_effort",
                        "value": self.settings.reasoning_effort.as_protocol(),
                        "mergeStrategy": "upsert"
                    },
                    {
                        "keyPath": "approval_policy",
                        "value": self.settings.approval_policy.as_protocol(),
                        "mergeStrategy": "upsert"
                    },
                    {
                        "keyPath": "sandbox_mode",
                        "value": self.settings.sandbox_mode.as_protocol(),
                        "mergeStrategy": "upsert"
                    }
                ],
                "filePath": null,
                "expectedVersion": null,
                "reloadUserConfig": true
            })),
            PendingRequest::ConfigBatchWrite,
        );
    }

    fn read_config_requirements(&mut self) {
        self.send_request(
            "configRequirements/read",
            None,
            PendingRequest::ConfigRequirements,
        );
    }

    fn read_auth_status(&mut self) {
        self.send_request(
            "getAuthStatus",
            Some(json!({ "includeToken": false, "refreshToken": true })),
            PendingRequest::AuthStatus,
        );
    }

    fn read_conversation_summary(&mut self) {
        let Some(thread_id) = self.selected_thread_id.clone() else {
            return;
        };
        self.send_request(
            "getConversationSummary",
            Some(json!({ "conversationId": thread_id })),
            PendingRequest::ConversationSummary,
        );
    }

    fn list_loaded_threads(&mut self) {
        self.send_request(
            "thread/loaded/list",
            Some(json!({ "cursor": null, "limit": 100 })),
            PendingRequest::ThreadLoadedList,
        );
    }

    fn list_thread_turns(&mut self) {
        let Some(thread_id) = self.selected_thread_id.clone() else {
            return;
        };
        self.send_request(
            "thread/turns/list",
            Some(json!({
                "threadId": thread_id.clone(),
                "cursor": null,
                "limit": 50,
                "sortDirection": "desc"
            })),
            PendingRequest::ThreadTurnsList { thread_id },
        );
    }

    #[allow(dead_code)]
    fn update_thread_metadata(&mut self) {
        let Some(thread_id) = self.selected_thread_id.clone() else {
            return;
        };
        self.send_request(
            "thread/metadata/update",
            Some(json!({
                "threadId": thread_id.clone(),
                "gitInfo": {}
            })),
            PendingRequest::ThreadMetadataUpdate { thread_id },
        );
    }

    #[allow(dead_code)]
    fn unsubscribe_thread(&mut self) {
        let Some(thread_id) = self.selected_thread_id.clone() else {
            return;
        };
        self.send_request(
            "thread/unsubscribe",
            Some(json!({ "threadId": thread_id.clone() })),
            PendingRequest::ThreadUnsubscribe { thread_id },
        );
    }

    fn change_thread_elicitation(&mut self, delta: i8) {
        let Some(thread_id) = self.selected_thread_id.clone() else {
            return;
        };
        let method = if delta >= 0 {
            "thread/increment_elicitation"
        } else {
            "thread/decrement_elicitation"
        };
        self.send_request(
            method,
            Some(json!({ "threadId": thread_id.clone() })),
            PendingRequest::ThreadElicitation { thread_id, delta },
        );
    }

    fn upload_feedback(&mut self) {
        let classification = self.feedback_classification.trim().to_string();
        if classification.is_empty() {
            return;
        }
        let reason = self.feedback_reason.trim();
        self.send_request(
            "feedback/upload",
            Some(json!({
                "classification": classification,
                "reason": if reason.is_empty() { None } else { Some(reason.to_string()) },
                "threadId": self.selected_thread_id.clone(),
                "includeLogs": true,
                "extraLogFiles": null,
                "tags": {
                    "client": "codex-desktop"
                }
            })),
            PendingRequest::FeedbackUpload,
        );
    }

    fn send_add_credits_nudge(&mut self, credit_type: &str) {
        self.send_request(
            "account/sendAddCreditsNudgeEmail",
            Some(json!({ "creditType": credit_type })),
            PendingRequest::AddCreditsNudge {
                credit_type: credit_type.to_string(),
            },
        );
    }

    fn detect_external_agent_config(&mut self) {
        self.send_request(
            "externalAgentConfig/detect",
            Some(json!({
                "includeHome": true,
                "cwds": [cleaned_cwd(&self.settings.cwd)]
            })),
            PendingRequest::ExternalAgentDetect,
        );
    }

    fn import_external_agent_config(&mut self) {
        if self.external_agent_items.is_empty() {
            return;
        }
        self.send_request(
            "externalAgentConfig/import",
            Some(json!({
                "migrationItems": self.external_agent_items.clone()
            })),
            PendingRequest::ExternalAgentImport,
        );
    }

    fn handle_external_agent_detect(&mut self, result: &Value) {
        self.external_agent_items = result
            .get("items")
            .and_then(Value::as_array)
            .cloned()
            .unwrap_or_default();
        self.external_agent_summary = Some(format!("{} items", self.external_agent_items.len()));
    }

    fn handle_rate_limits(&mut self, result: &Value) {
        if !self.settings.login_method.supports_account_usage() {
            self.rate_limit_display = None;
            self.rate_limit_windows.clear();
            self.rate_limits_summary = Some(
                self.settings
                    .language
                    .tr("quota_api_key_hidden")
                    .to_string(),
            );
            return;
        }
        let mut windows = Vec::new();
        collect_rate_limit_windows(result, &mut windows);
        self.rate_limit_windows = windows;
        if let Some(display) = rate_limit_display_from_value(result, self.settings.language) {
            self.rate_limit_display = Some(display);
        }
        if let Some(by_id) = result.get("rateLimitsByLimitId").and_then(Value::as_object) {
            let mut lines = Vec::new();
            for (id, snapshot) in by_id {
                lines.push(format!("{id}: {}", summarize_rate_limit_snapshot(snapshot)));
            }
            if !lines.is_empty() {
                self.rate_limits_summary = Some(lines.join("\n"));
                return;
            }
        }
        self.rate_limits_summary = result
            .get("rateLimits")
            .map(summarize_rate_limit_snapshot)
            .or_else(|| Some(summarize_rate_limit_snapshot(result)));
    }

    fn handle_skills_list(&mut self, result: &Value) {
        let (skills, summary) = skills_settings::parse_skills_list(result);
        self.skills = skills;
        self.skills_summary = Some(summary);
        self.disable_default_skills_once();
    }

    fn handle_apps_list(&mut self, result: &Value) {
        let mut apps = Vec::new();
        if let Some(data) = result.get("data").and_then(Value::as_array) {
            for app in data {
                let Some(id) = app.get("id").and_then(Value::as_str) else {
                    continue;
                };
                apps.push(AppInfo {
                    id: id.to_string(),
                    name: app
                        .get("name")
                        .and_then(Value::as_str)
                        .unwrap_or(id)
                        .to_string(),
                    description: app
                        .get("description")
                        .and_then(Value::as_str)
                        .unwrap_or("")
                        .to_string(),
                    install_url: app
                        .get("installUrl")
                        .and_then(Value::as_str)
                        .map(str::to_string),
                    is_accessible: app
                        .get("isAccessible")
                        .and_then(Value::as_bool)
                        .unwrap_or(false),
                    is_enabled: app
                        .get("isEnabled")
                        .and_then(Value::as_bool)
                        .unwrap_or(false),
                    plugin_display_names: app
                        .get("pluginDisplayNames")
                        .and_then(Value::as_array)
                        .map(|items| {
                            items
                                .iter()
                                .filter_map(Value::as_str)
                                .map(str::to_string)
                                .collect::<Vec<_>>()
                        })
                        .unwrap_or_default(),
                });
            }
        }
        apps.sort_by(|a, b| a.name.cmp(&b.name));
        let accessible = apps.iter().filter(|app| app.is_accessible).count();
        let enabled = apps.iter().filter(|app| app.is_enabled).count();
        self.apps_summary = Some(format!(
            "{enabled}/{} enabled, {accessible} accessible",
            apps.len()
        ));
        self.apps = apps;
    }

    fn handle_plugin_list(&mut self, result: &Value) {
        let (plugins, summary) = plugins_settings::parse_plugin_list(result);
        self.plugins = plugins;
        self.plugins_summary = Some(summary);
    }

    fn handle_plugin_read(&mut self, plugin_name: String, result: &Value) {
        let plugin = result.get("plugin").unwrap_or(result);
        let summary = plugin.get("summary").unwrap_or(&Value::Null);
        let interface = summary.get("interface").or_else(|| plugin.get("interface"));
        let display_name = interface
            .and_then(|value| value.get("displayName"))
            .and_then(Value::as_str)
            .filter(|value| !value.trim().is_empty())
            .or_else(|| summary.get("name").and_then(Value::as_str))
            .unwrap_or(&plugin_name);
        let description = plugin
            .get("description")
            .and_then(Value::as_str)
            .or_else(|| {
                interface
                    .and_then(|value| value.get("longDescription"))
                    .and_then(Value::as_str)
            })
            .or_else(|| {
                interface
                    .and_then(|value| value.get("shortDescription"))
                    .and_then(Value::as_str)
            })
            .unwrap_or("");
        let skills = plugin
            .get("skills")
            .and_then(Value::as_array)
            .map(|items| {
                items
                    .iter()
                    .filter_map(|item| item.get("name").and_then(Value::as_str))
                    .collect::<Vec<_>>()
                    .join(", ")
            })
            .unwrap_or_default();
        let apps = plugin
            .get("apps")
            .and_then(Value::as_array)
            .map(|items| {
                items
                    .iter()
                    .filter_map(|item| item.get("name").and_then(Value::as_str))
                    .collect::<Vec<_>>()
                    .join(", ")
            })
            .unwrap_or_default();
        let mcp = plugin
            .get("mcpServers")
            .and_then(Value::as_array)
            .map(|items| {
                items
                    .iter()
                    .filter_map(Value::as_str)
                    .collect::<Vec<_>>()
                    .join(", ")
            })
            .unwrap_or_default();

        self.plugin_detail = Some(format!(
            "{display_name}\n\n{description}\n\nskills: {skills}\napps: {apps}\nmcp: {mcp}"
        ));
    }

    }
