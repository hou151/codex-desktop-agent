impl CodexDesktopApp {
fn handle_notification(&mut self, method: &str, value: &Value) {
        let raw_params = value.get("params").unwrap_or(&Value::Null);
        let event_method = method.strip_prefix("codex/event/").unwrap_or(method);
        let params = if method.starts_with("codex/event/") {
            codex_event_payload(raw_params)
        } else {
            raw_params
        };
        match event_method {
            "error" => {
                let message = protocol_error(params);
                if let Some(thread_id) = params.get("threadId").and_then(Value::as_str) {
                    self.append_wecom_stream(thread_id, &format!("\n错误：{message}"), true);
                }
                self.last_error = Some(message.clone());
                self.status = "Error".to_string();
            }
            "account/login/completed" => {
                let success = params
                    .get("success")
                    .and_then(Value::as_bool)
                    .unwrap_or(false);
                if success {
                    self.enter_chat_workspace_after_auth();
                } else {
                    let error = params
                        .get("error")
                        .and_then(Value::as_str)
                        .unwrap_or("unknown");
                    let message = format!(
                        "{}: {error}",
                        self.settings.language.tr("chatgpt_login_failed")
                    );
                    self.login_error = Some(message.clone());
                    self.last_error = Some(message);
                    self.status = "Sign in".to_string();
                    self.screen = Screen::Login;
                }
            }
            "account/updated" => {
                self.read_account();
            }
            "thread/started" => {
                if let Some(thread) = params.get("thread").and_then(CodexThread::from_value) {
                    self.upsert_thread(thread);
                }
            }
            "thread/name/updated" => {
                let thread_id = params.get("threadId").and_then(Value::as_str);
                let name = params
                    .get("threadName")
                    .and_then(Value::as_str)
                    .filter(|name| !name.trim().is_empty());
                if let (Some(thread_id), Some(name)) = (thread_id, name) {
                    if let Some(thread) = self.thread_mut(thread_id) {
                        thread.title = name.to_string();
                    }
                }
            }
            "thread/status/changed" => {
                let thread_id = params.get("threadId").and_then(Value::as_str);
                let status = params.get("status").and_then(Value::as_str);
                if let (Some(thread_id), Some(status)) = (thread_id, status) {
                    if let Some(thread) = self.thread_mut(thread_id) {
                        thread.status = status.to_string();
                    }
                }
            }
            "task_started" => {
                if let Some(thread_id) = self.selected_or_busy_thread_id() {
                    self.start_turn_activity(&thread_id);
                    if let Some(turn_id) = params
                        .get("turn_id")
                        .or_else(|| params.get("turnId"))
                        .and_then(Value::as_str)
                    {
                        self.active_turn_ids
                            .insert(thread_id.clone(), turn_id.to_string());
                        self.last_turn_ids
                            .insert(thread_id.clone(), turn_id.to_string());
                    }
                    self.mark_thread_busy(&thread_id, true);
                    self.status = "Thinking".to_string();
                }
            }
            "turn/started" => {
                if let Some(thread_id) = params.get("threadId").and_then(Value::as_str) {
                    self.start_turn_activity(thread_id);
                    if let Some(turn_id) = params
                        .get("turn")
                        .and_then(|turn| turn.get("id"))
                        .and_then(Value::as_str)
                    {
                        self.active_turn_ids
                            .insert(thread_id.to_string(), turn_id.to_string());
                        self.last_turn_ids
                            .insert(thread_id.to_string(), turn_id.to_string());
                    }
                    self.mark_thread_busy(thread_id, true);
                    self.status = "Thinking".to_string();
                }
            }
            "turn/completed" => {
                if let Some(thread_id) = params.get("threadId").and_then(Value::as_str) {
                    let elapsed_ms = self.finish_turn_activity(thread_id);
                    if let Some(turn_id) = params
                        .get("turn")
                        .and_then(|turn| turn.get("id"))
                        .and_then(Value::as_str)
                    {
                        self.last_turn_ids
                            .insert(thread_id.to_string(), turn_id.to_string());
                    }
                    self.active_turn_ids.remove(thread_id);
                    self.mark_thread_busy(thread_id, false);
                    if let Some(elapsed_ms) = elapsed_ms {
                        self.last_turn_elapsed_ms
                            .insert(thread_id.to_string(), elapsed_ms);
                        self.decorate_last_assistant_message(thread_id, elapsed_ms);
                    }
                    self.status = "Ready".to_string();
                    self.refresh_thread(thread_id.to_string());
                    self.list_threads();
                    self.maybe_notify_turn_completed(thread_id);
                    self.finish_wecom_stream(thread_id);
                    self.run_next_queued_followup(thread_id.to_string());
                }
            }
            "task_complete" => {
                if let Some(thread_id) = self
                    .thread_id_for_activity_event(params)
                    .or_else(|| self.selected_or_busy_thread_id())
                {
                    let elapsed_ms = self.finish_turn_activity(&thread_id);
                    if let Some(turn_id) = params
                        .get("turn_id")
                        .or_else(|| params.get("turnId"))
                        .and_then(Value::as_str)
                    {
                        self.last_turn_ids
                            .insert(thread_id.clone(), turn_id.to_string());
                    }
                    self.active_turn_ids.remove(&thread_id);
                    self.mark_thread_busy(&thread_id, false);
                    if let Some(elapsed_ms) = elapsed_ms {
                        self.last_turn_elapsed_ms
                            .insert(thread_id.clone(), elapsed_ms);
                        self.decorate_last_assistant_message(&thread_id, elapsed_ms);
                    }
                    self.status = "Ready".to_string();
                    self.refresh_thread(thread_id.clone());
                    self.list_threads();
                    self.maybe_notify_turn_completed(&thread_id);
                    self.finish_wecom_stream(&thread_id);
                    self.run_next_queued_followup(thread_id);
                }
            }
            "item/started" => self.handle_item(params, false),
            "item/completed" => {
                self.handle_item(params, true);
                self.handle_wecom_item_completed(params);
            }
            "item/agentMessage/delta" => {
                let thread_id = params.get("threadId").and_then(Value::as_str);
                let item_id = params.get("itemId").and_then(Value::as_str);
                let delta = params.get("delta").and_then(Value::as_str);
                if let (Some(thread_id), Some(item_id), Some(delta)) = (thread_id, item_id, delta) {
                    self.append_agent_delta(thread_id, item_id, delta);
                }
            }
            "command/exec/outputDelta" => {
                let process_id = params.get("processId").and_then(Value::as_str);
                let stream = params
                    .get("stream")
                    .and_then(Value::as_str)
                    .unwrap_or("out");
                let delta = params
                    .get("deltaBase64")
                    .and_then(Value::as_str)
                    .map(decode_base64_lossy)
                    .unwrap_or_default();
                if process_id.is_some_and(|id| self.terminal_process_id.as_deref() == Some(id)) {
                    if stream == "stderr" {
                        self.terminal_output.push_str("[stderr] ");
                    }
                    self.terminal_output.push_str(&delta);
                }
            }
            "item/commandExecution/outputDelta" => {
                let _ = params;
            }
            "exec_command_begin" => {
                if let Some(thread_id) = self.thread_id_for_activity_event(params) {
                    let command = event_command_text(params);
                    let item_id = event_activity_item_id(params);
                    self.record_command_activity(&thread_id, &item_id, &command, false);
                }
            }
            "exec_command_end" => {
                if let Some(thread_id) = self.thread_id_for_activity_event(params) {
                    let command = event_command_text(params);
                    let item_id = event_activity_item_id(params);
                    self.record_command_activity(&thread_id, &item_id, &command, true);
                }
            }
            "patch_apply_begin" => {
                if let Some(thread_id) = self.thread_id_for_activity_event(params) {
                    self.record_file_change_activity(&thread_id, params.get("changes"), false);
                }
            }
            "patch_apply_end" => {
                if let Some(thread_id) = self.thread_id_for_activity_event(params) {
                    let completed = !self.activity_event_turn_is_active(params, &thread_id);
                    self.record_file_change_activity(&thread_id, params.get("changes"), completed);
                }
            }
            "item/fileChange/patchUpdated" => {
                if let Some(thread_id) = params.get("threadId").and_then(Value::as_str) {
                    self.record_file_change_activity(thread_id, params.get("changes"), false);
                }
            }
            "item/fileChange/outputDelta" => {
                let _ = params;
            }
            "thread/tokenUsage/updated" => {
                if let Some(thread_id) = params.get("threadId").and_then(Value::as_str) {
                    self.token_usage.insert(
                        thread_id.to_string(),
                        summarize_token_usage(params.get("tokenUsage")),
                    );
                }
            }
            "turn/diff/updated" => {
                let thread_id = params.get("threadId").and_then(Value::as_str);
                let diff = params.get("diff").and_then(Value::as_str).unwrap_or("");
                if let Some(thread_id) = thread_id {
                    self.turn_diffs
                        .insert(thread_id.to_string(), diff.to_string());
                    if let Some(summary) = diff_summary_from_unified_diff(diff) {
                        self.change_summaries.insert(thread_id.to_string(), summary);
                    }
                    if let Some(status) = unified_diff_status(
                        diff,
                        self.busy_threads.contains(thread_id),
                        self.settings.language,
                    ) {
                        self.record_turn_activity(thread_id, status);
                    }
                }
            }
            "turn/plan/updated" => {
                let thread_id = params.get("threadId").and_then(Value::as_str);
                if let Some(thread_id) = thread_id {
                    let text = summarize_plan_update(params);
                    if !text.trim().is_empty() {
                        self.record_turn_activity(
                            thread_id,
                            match self.settings.language {
                                Language::Zh => {
                                    format!("计划更新：{}", compact_activity_text(&text, 140))
                                }
                                Language::En => {
                                    format!("Plan updated: {}", compact_activity_text(&text, 140))
                                }
                            },
                        );
                    }
                }
            }
            "item/plan/delta" => {
                let thread_id = params.get("threadId").and_then(Value::as_str);
                let delta = params.get("delta").and_then(Value::as_str);
                if let (Some(thread_id), Some(delta)) = (thread_id, delta) {
                    self.record_turn_activity(
                        thread_id,
                        match self.settings.language {
                            Language::Zh => {
                                format!("正在规划：{}", compact_activity_text(delta, 120))
                            }
                            Language::En => {
                                format!("Planning: {}", compact_activity_text(delta, 120))
                            }
                        },
                    );
                }
            }
            "item/reasoning/summaryTextDelta" | "item/reasoning/textDelta" => {
                let thread_id = params.get("threadId").and_then(Value::as_str);
                if let Some(thread_id) = thread_id {
                    self.record_turn_activity(thread_id, self.settings.language.tr("thinking"));
                }
            }
            "item/reasoning/summaryPartAdded" => {
                let thread_id = params.get("threadId").and_then(Value::as_str);
                let text = params
                    .get("summaryPart")
                    .or_else(|| params.get("part"))
                    .and_then(Value::as_str);
                if let (Some(thread_id), Some(_text)) = (thread_id, text) {
                    self.record_turn_activity(thread_id, self.settings.language.tr("thinking"));
                }
            }
            "thread/compacted" => {
                if let Some(thread_id) = params.get("threadId").and_then(Value::as_str) {
                    self.record_turn_activity(
                        thread_id,
                        self.settings.language.tr("context_compacted"),
                    );
                    self.mark_thread_busy(thread_id, false);
                    self.status = "Ready".to_string();
                }
            }
            "thread/archived" => {
                if let Some(thread_id) = params.get("threadId").and_then(Value::as_str) {
                    self.threads.retain(|thread| thread.id != thread_id);
                    if self.selected_thread_id.as_deref() == Some(thread_id) {
                        self.selected_thread_id = None;
                    }
                }
            }
            "thread/unarchived" => {
                self.list_threads();
            }
            "skills/changed" => {
                self.refresh_skills(true);
            }
            "mcpServer/startupStatus/updated" => {
                self.mcp_summary = Some(format!("MCP status: {}", compact_json(params, 260)));
            }
            "mcpServer/oauthLogin/completed" => {
                let name = params.get("name").and_then(Value::as_str).unwrap_or("mcp");
                let success = params
                    .get("success")
                    .and_then(Value::as_bool)
                    .unwrap_or(false);
                let error = params.get("error").and_then(Value::as_str).unwrap_or("");
                self.mcp_summary = Some(if success {
                    format!("{name}: OAuth completed")
                } else {
                    format!("{name}: OAuth failed {error}")
                });
                self.refresh_capabilities();
            }
            "account/rateLimits/updated" => {
                if !self.settings.login_method.supports_account_usage() {
                    return;
                }
                let value = params.get("rateLimits").unwrap_or(params);
                let mut windows = Vec::new();
                collect_rate_limit_windows(value, &mut windows);
                self.rate_limit_windows = windows;
                if let Some(display) = rate_limit_display_from_value(value, self.settings.language)
                {
                    self.rate_limit_display = Some(display);
                    self.rate_limits_summary = Some(summarize_rate_limit_snapshot(value));
                }
            }
            "model/rerouted" | "model/verification" => {
                self.append_selected_system_message(compact_json(params, 400));
            }
            "fuzzyFileSearch/sessionUpdated" | "fuzzyFileSearch/sessionCompleted" => {
                self.handle_file_search(params);
            }
            "fs/changed" => {
                self.file_content
                    .push_str(&format!("\n[fs changed] {}\n", compact_json(params, 240)));
            }
            "externalAgentConfig/import/completed" => {
                self.external_agent_summary = Some("import completed".to_string());
                self.refresh_capabilities();
            }
            "windowsSandbox/setupCompleted" => {
                let mode = params
                    .get("mode")
                    .and_then(Value::as_str)
                    .unwrap_or("setup");
                let success = params
                    .get("success")
                    .and_then(Value::as_bool)
                    .unwrap_or(false);
                let error = params.get("error").and_then(Value::as_str).unwrap_or("");
                self.windows_sandbox_summary = Some(if success {
                    format!("{mode}: setup completed")
                } else {
                    format!("{mode}: setup failed {error}")
                });
            }
            "thread/realtime/started" => {
                self.realtime_active = true;
                self.realtime_log.push_str(&format!(
                    "\n[realtime started] {}\n",
                    compact_json(params, 180)
                ));
            }
            "thread/realtime/transcript/delta" => {
                let role = params
                    .get("role")
                    .and_then(Value::as_str)
                    .unwrap_or("agent");
                let delta = params.get("delta").and_then(Value::as_str).unwrap_or("");
                self.realtime_log.push_str(&format!("{role}: {delta}"));
            }
            "thread/realtime/transcript/done" => {
                let role = params
                    .get("role")
                    .and_then(Value::as_str)
                    .unwrap_or("agent");
                let text = params.get("text").and_then(Value::as_str).unwrap_or("");
                self.realtime_log.push_str(&format!("\n{role}: {text}\n"));
            }
            "thread/realtime/itemAdded" => {
                self.realtime_log
                    .push_str(&format!("\n[item] {}\n", compact_json(params, 320)));
            }
            "thread/realtime/sdp" => {
                self.realtime_log.push_str("\n[webrtc sdp received]\n");
            }
            "thread/realtime/error" => {
                let message = params
                    .get("message")
                    .and_then(Value::as_str)
                    .unwrap_or("realtime error");
                self.realtime_log.push_str(&format!("\nerror: {message}\n"));
                self.realtime_active = false;
            }
            "thread/realtime/closed" => {
                self.realtime_log.push_str(&format!(
                    "\n[realtime closed] {}\n",
                    compact_json(params, 160)
                ));
                self.realtime_active = false;
            }
            "warning" | "guardianWarning" | "configWarning" | "deprecationNotice" => {}
            _ => {}
        }
    }

    fn handle_item(&mut self, params: &Value, completed: bool) {
        let thread_id = params.get("threadId").and_then(Value::as_str);
        let item = params.get("item");
        let (Some(thread_id), Some(item)) = (thread_id, item) else {
            return;
        };
        let item_id = item.get("id").and_then(Value::as_str).unwrap_or("");
        match item.get("type").and_then(Value::as_str) {
            Some("userMessage") if completed => {
                let text = user_input_text(item.get("content")).unwrap_or_default();
                if !text.trim().is_empty() {
                    self.upsert_item_message(thread_id, item_id, Role::User, text);
                }
            }
            Some("agentMessage") if completed => {
                if let Some(text) = item.get("text").and_then(Value::as_str) {
                    self.upsert_item_message(thread_id, item_id, Role::Assistant, text.to_string());
                }
            }
            Some("plan") if completed => {
                if let Some(text) = item.get("text").and_then(Value::as_str) {
                    self.record_turn_activity(
                        thread_id,
                        match self.settings.language {
                            Language::Zh => format!("计划：{}", compact_activity_text(text, 140)),
                            Language::En => format!("Plan: {}", compact_activity_text(text, 140)),
                        },
                    );
                }
            }
            Some("reasoning") if completed => {
                if let Some(summary) = string_array(item.get("summary")) {
                    if !summary.is_empty() {
                        self.record_turn_activity(thread_id, self.settings.language.tr("thinking"));
                    }
                }
            }
            Some("commandExecution") => {
                let command = item.get("command").and_then(Value::as_str).unwrap_or("");
                self.record_command_activity(thread_id, item_id, command, completed);
            }
            Some("fileChange") if completed => {
                let completed = !self.busy_threads.contains(thread_id);
                self.record_file_change_activity(thread_id, item.get("changes"), completed);
            }
            Some("mcpToolCall") | Some("dynamicToolCall") if completed => {
                let tool = item
                    .get("tool")
                    .and_then(Value::as_str)
                    .unwrap_or("tool")
                    .to_string();
                let status = item.get("status").and_then(Value::as_str).unwrap_or("done");
                self.record_turn_activity(
                    thread_id,
                    match self.settings.language {
                        Language::Zh => format!("工具：{tool} · {status}"),
                        Language::En => format!("Tool: {tool} · {status}"),
                    },
                );
            }
            _ => {}
        }
    }

    fn validate_key(&mut self) {
        self.set_login_method(LoginAuthMethod::ApiKey);
        let api_key = self.api_key_input.trim().to_string();
        if api_key.is_empty() {
            self.login_error = Some(self.settings.language.tr("empty_key").to_string());
            return;
        }
        self.settings.api_base_url = normalize_api_base_url(&self.settings.api_base_url);
        let _ = save_settings(&self.settings);
        self.restart_app_server_if_endpoint_changed();
        self.api_validation_id += 1;
        let validation_id = self.api_validation_id;
        let tx = self.api_validation_tx.clone();
        let api_base_url = self.settings.api_base_url.clone();
        let model = self.settings.model.clone();
        self.login_error = Some(self.settings.language.tr("validating_key").to_string());
        self.status = "Validating API key".to_string();
        thread::spawn(move || {
            let result = validate_api_key(&api_key, &api_base_url, &model);
            let _ = tx.send(ApiKeyValidationEvent {
                id: validation_id,
                api_key,
                result,
            });
        });
    }

    fn set_login_method(&mut self, method: LoginAuthMethod) {
        if self.settings.login_method != method {
            self.settings.login_method = method;
            normalize_selected_model(&mut self.settings, &self.model_choices);
            if !method.supports_account_usage() {
                self.rate_limit_display = None;
                self.rate_limit_windows.clear();
                self.rate_limits_summary = Some(
                    self.settings
                        .language
                        .tr("quota_api_key_hidden")
                        .to_string(),
                );
            }
            let _ = save_settings(&self.settings);
            self.reload_wecom_routes_for_login_method();
        }
        if self.app_server.login_method != method {
            self.restart_app_server();
        }
    }

    fn reload_wecom_routes_for_login_method(&mut self) {
        let path = wecom_routes_path_for(self.settings.agent_product, self.settings.login_method);
        let _ = migrate_legacy_wecom_routes_if_needed(&path);
        self.wecom_routes_modified_at = file_modified_ms(&path);
        self.wecom_routes = WeComRouteDb::load(path);
        if matches!(self.screen, Screen::Chat) {
            self.merge_wecom_route_threads();
        }
    }

    fn send_api_key_login(&mut self, api_key: String) {
        self.send_request(
            "account/login/start",
            Some(json!({ "type": "apiKey", "apiKey": api_key })),
            PendingRequest::Login,
        );
    }

    fn start_chatgpt_login(&mut self) {
        self.chatgpt_login_url = None;
        self.chatgpt_user_code = None;
        self.login_error = Some(self.settings.language.tr("opening_browser").to_string());
        self.status = "Signing in".to_string();
        if let Err(err) = ensure_isolated_auth_matches_method(
            &isolated_agent_home_for(self.settings.agent_product, LoginAuthMethod::ChatGpt),
            LoginAuthMethod::ChatGpt,
        ) {
            let message = format!("准备独立账号授权目录失败：{err}");
            self.login_error = Some(message.clone());
            self.last_error = Some(message);
            return;
        }
        if self.app_server.login_method != LoginAuthMethod::ChatGpt {
            self.pending_chatgpt_login = true;
            self.set_login_method(LoginAuthMethod::ChatGpt);
        } else {
            self.send_chatgpt_login_request();
        }
    }

    fn send_chatgpt_login_request(&mut self) {
        self.send_request(
            "account/login/start",
            Some(json!({ "type": "chatgpt" })),
            PendingRequest::ChatGptLogin,
        );
    }

    fn restart_app_server_if_endpoint_changed(&mut self) {
        let current = normalize_api_base_url(&self.settings.api_base_url);
        if current == self.app_server.api_base_url
            && self.app_server.agent_product == self.settings.agent_product
            && self.app_server.login_method == self.settings.login_method
            && self.app_server.cli_executable == self.settings.cli_executable.trim()
            && self.app_server.run_codex_in_wsl == self.settings.run_codex_in_wsl
        {
            return;
        }
        self.restart_app_server();
    }

    fn restart_app_server(&mut self) {
        let current = normalize_api_base_url(&self.settings.api_base_url);
        self.app_server.shutdown();
        let (tx, rx) = mpsc::channel();
        self.app_server = AppServer::start(
            tx,
            self.settings.agent_product,
            current,
            self.settings.login_method,
            self.settings.cli_executable.clone(),
            self.settings.run_codex_in_wsl,
        );
        self.rx = rx;
        self.resumed_threads.clear();
        self.resuming_threads.clear();
        self.pending_resume_inputs.clear();
        self.active_turn_ids.clear();
        self.busy_threads.clear();
        self.turn_activity.clear();
        self.model_choices_from_api = false;
        self.server_status = "Starting".to_string();
        self.status = "Connecting".to_string();
        self.initialize_server();
    }

    fn save_wecom_binding(&mut self) {
        let language = self.settings.language;
        let bot_id = self.wecom_bot_id_input.trim().to_string();
        let secret = self.wecom_secret_input.trim().to_string();
        if bot_id.is_empty() || secret.is_empty() {
            self.wecom_bind_status = Some(language.tr("wecom_empty_credentials").to_string());
            return;
        }

        self.wecom_bind_status = Some(language.tr("wecom_saving").to_string());
        match write_wecom_bridge_binding(&self.settings, &bot_id, &secret) {
            Ok(()) => {
                self.wecom_bot_id_input = bot_id;
                self.wecom_secret_input = secret;
                self.wecom_config = load_wecom_bridge_config()
                    .ok()
                    .filter(WeComBridgeConfig::is_ready);
                let _ = self.wecom_tx.send(WeComCommand::Shutdown);
                match restart_wecom_bridge_service() {
                    Ok(()) => {
                        self.wecom_status = "WeCom background bridge".to_string();
                        thread::sleep(Duration::from_millis(1_500));
                        match check_wecom_bridge_health(language) {
                            Ok(message) => {
                                if message == language.tr("wecom_bridge_verified") {
                                    self.wecom_status = "WeCom connected".to_string();
                                }
                                self.wecom_bind_status = Some(message);
                            }
                            Err(err) => {
                                let message = format!("企业微信桥接状态检查失败：{err}");
                                self.wecom_bind_status = Some(message.clone());
                                self.last_error = Some(message);
                            }
                        }
                    }
                    Err(err) => {
                        let message = format!("企业微信桥接重启失败：{err}");
                        self.wecom_status = "WeCom restart failed".to_string();
                        self.wecom_bind_status = Some(message.clone());
                        self.last_error = Some(message);
                    }
                }
            }
            Err(err) => {
                let message = format!("企业微信绑定保存失败：{err}");
                self.wecom_bind_status = Some(message.clone());
                self.last_error = Some(message);
            }
        }
    }

    }
