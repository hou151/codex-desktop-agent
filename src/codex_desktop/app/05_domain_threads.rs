impl CodexDesktopApp {

    fn new(cc: &eframe::CreationContext<'_>) -> Self {
        let (tx, rx) = mpsc::channel();
        let settings = load_settings();
        let app_server = AppServer::start(
            tx,
            settings.agent_product,
            settings.api_base_url.clone(),
            settings.login_method,
            settings.cli_executable.clone(),
            settings.run_codex_in_wsl,
        );
        let (api_validation_tx, api_validation_rx) = mpsc::channel();
        let (wecom_event_tx, wecom_rx) = mpsc::channel();
        let (wecom_tx, wecom_command_rx) = mpsc::channel();
        let loaded_wecom_config = load_wecom_bridge_config().ok();
        let wecom_bot_id_input = loaded_wecom_config
            .as_ref()
            .map(|config| config.bot_id.clone())
            .unwrap_or_default();
        let wecom_secret_input = loaded_wecom_config
            .as_ref()
            .map(|config| config.secret.clone())
            .unwrap_or_default();
        let wecom_config = loaded_wecom_config.filter(WeComBridgeConfig::is_ready);
        let wecom_status = if let Some(config) = wecom_config.clone() {
            if config.desktop_gateway {
                start_wecom_gateway(config, wecom_event_tx, wecom_command_rx);
                "WeCom connecting".to_string()
            } else {
                "WeCom background bridge".to_string()
            }
        } else {
            "WeCom not configured".to_string()
        };
        set_current_theme(settings.theme_mode);
        install_style(&cc.egui_ctx);
        let file_browser_path = cleaned_cwd(&settings.cwd);
        let wecom_routes_path = wecom_routes_path_for(settings.agent_product, settings.login_method);
        let initial_model_choices = default_model_choices_for(&settings);
        let _ = migrate_legacy_wecom_routes_if_needed(&wecom_routes_path);
        let wecom_routes_modified_at = file_modified_ms(&wecom_routes_path);
        let mut app = Self {
            screen: Screen::Booting,
            settings,
            threads: Vec::new(),
            selected_thread_id: None,
            api_key_input: String::new(),
            composer: String::new(),
            login_error: None,
            status: "Starting Codex".to_string(),
            server_status: "Starting".to_string(),
            account_label: None,
            busy_threads: HashSet::new(),
            resumed_threads: HashSet::new(),
            resuming_threads: HashSet::new(),
            pending_resume_inputs: HashMap::new(),
            optimistic_thread_actions: HashMap::new(),
            pending_requests: HashMap::new(),
            pending_approvals: Vec::new(),
            request_id: 0,
            app_server,
            rx,
            api_validation_tx,
            api_validation_rx,
            api_validation_id: 0,
            last_error: None,
            show_archived: false,
            show_add_context: false,
            show_rename: false,
            show_review: false,
            show_diagnostics: false,
            show_diff: false,
            show_terminal: false,
            show_files: false,
            show_realtime: false,
            show_settings: false,
            settings_tab: SettingsTab::General,
            rename_input: String::new(),
            review_instructions: String::new(),
            queued_followups: HashMap::new(),
            add_context_query: String::new(),
            add_context_path: String::new(),
            composer_image_paths: Vec::new(),
            composer_file_paths: Vec::new(),
            file_search_results: Vec::new(),
            active_turn_ids: HashMap::new(),
            last_turn_ids: HashMap::new(),
            turn_activity: HashMap::new(),
            last_turn_elapsed_ms: HashMap::new(),
            model_choices: initial_model_choices,
            model_choices_from_api: false,
            token_usage: HashMap::new(),
            turn_diffs: HashMap::new(),
            change_summaries: HashMap::new(),
            config_summary: None,
            config_requirements_summary: None,
            rate_limits_summary: None,
            usage_action_summary: None,
            rate_limit_display: None,
            rate_limit_windows: Vec::new(),
            auth_status_summary: None,
            conversation_summary: None,
            loaded_threads_summary: None,
            turns_summary: None,
            skills_summary: None,
            apps_summary: None,
            plugins_summary: None,
            hooks_summary: None,
            mcp_summary: None,
            plugin_filter: String::new(),
            plugin_store_filter: PluginStoreFilter::All,
            plugin_detail: None,
            skill_filter: String::new(),
            custom_skill_name: String::new(),
            custom_skill_md_path: String::new(),
            custom_skill_result: None,
            skills: Vec::new(),
            apps: Vec::new(),
            plugins: Vec::new(),
            hooks: Vec::new(),
            mcp_servers: Vec::new(),
            mcp_tool_args: "{}".to_string(),
            mcp_add_name: String::new(),
            mcp_add_command: String::new(),
            mcp_add_args: String::new(),
            mcp_result: String::new(),
            oauth_url: None,
            chatgpt_login_url: None,
            chatgpt_user_code: None,
            pending_chatgpt_login: false,
            pending_api_key_login: None,
            config_key_path: String::new(),
            config_value_json: "null".to_string(),
            feedback_classification: "bug".to_string(),
            feedback_reason: String::new(),
            advanced_method: String::new(),
            advanced_params: "{}".to_string(),
            advanced_result: String::new(),
            external_agent_items: Vec::new(),
            external_agent_summary: None,
            marketplace_source: String::new(),
            marketplace_ref: String::new(),
            marketplace_name: String::new(),
            memory_summary: None,
            interface_summary: None,
            windows_sandbox_summary: None,
            experimental_features: Vec::new(),
            collaboration_modes: Vec::new(),
            terminal_command: String::new(),
            terminal_input: String::new(),
            terminal_output: String::new(),
            terminal_process_id: None,
            terminal_running: false,
            terminal_rows: "30".to_string(),
            terminal_cols: "120".to_string(),
            file_browser_path,
            file_entries: Vec::new(),
            file_content: String::new(),
            file_selected_path: None,
            file_metadata_summary: None,
            file_new_dir: String::new(),
            file_copy_destination: String::new(),
            file_watch_id: None,
            file_search_session_id: None,
            realtime_prompt: String::new(),
            realtime_text: String::new(),
            realtime_log: String::new(),
            realtime_active: false,
            realtime_voices: Vec::new(),
            sleep_inhibitor: None,
            wecom_rx,
            wecom_tx,
            wecom_status,
            wecom_routes: WeComRouteDb::load(wecom_routes_path),
            wecom_routes_modified_at,
            wecom_routes_last_check_at: 0,
            wecom_replies: HashMap::new(),
            wecom_config,
            wecom_bot_id_input,
            wecom_secret_input,
            wecom_secret_visible: false,
            wecom_bind_status: None,
            composer_resize_start_height: None,
            composer_resize_start_pointer_y: None,
        };
        if app.settings.prevent_sleep {
            app.update_sleep_inhibitor();
        }
        app.initialize_server();
        app
    }

    fn initialize_server(&mut self) {
        let params = json!({
            "clientInfo": {
                "name": "codex-desktop",
                "title": APP_NAME,
                "version": APP_VERSION
            },
            "capabilities": {
                "experimentalApi": true,
                "optOutNotificationMethods": [
                    "thread/realtime/outputAudio/delta"
                ]
            }
        });
        self.send_request("initialize", Some(params), PendingRequest::Initialize);
    }

    fn read_account(&mut self) {
        self.send_request(
            "account/read",
            Some(json!({ "refreshToken": false })),
            PendingRequest::AccountRead,
        );
    }

    fn list_threads(&mut self) {
        self.send_request(
            "thread/list",
            Some(json!({
                "cursor": null,
                "limit": DEFAULT_THREAD_LIMIT,
                "sortKey": "updated_at",
                "sortDirection": "desc",
                "archived": self.show_archived
            })),
            PendingRequest::ThreadList,
        );
    }

    fn refresh_capabilities(&mut self) {
        let cwd = cleaned_cwd(&self.settings.cwd);
        self.send_request(
            "model/list",
            Some(json!({ "cursor": null, "limit": 100, "includeHidden": false })),
            PendingRequest::ModelList,
        );
        self.send_request(
            "config/read",
            Some(json!({ "includeLayers": true, "cwd": cwd })),
            PendingRequest::ConfigRead,
        );
        self.send_request(
            "configRequirements/read",
            None,
            PendingRequest::ConfigRequirements,
        );
        self.send_request(
            "getAuthStatus",
            Some(json!({ "includeToken": false, "refreshToken": false })),
            PendingRequest::AuthStatus,
        );
        if self.settings.login_method.supports_account_usage() {
            self.send_request(
                "account/rateLimits/read",
                None,
                PendingRequest::RateLimitsRead,
            );
        } else {
            self.rate_limit_display = None;
            self.rate_limit_windows.clear();
            self.rate_limits_summary = Some(
                self.settings
                    .language
                    .tr("quota_api_key_hidden")
                    .to_string(),
            );
        }
        self.refresh_skills(false);
        self.send_request(
            "plugin/list",
            Some(json!({ "cwds": [cleaned_cwd(&self.settings.cwd)] })),
            PendingRequest::PluginList,
        );
        self.send_request(
            "app/list",
            Some(json!({
                "cursor": null,
                "limit": 100,
                "threadId": self.selected_thread_id.clone(),
                "forceRefetch": false
            })),
            PendingRequest::AppsList,
        );
        self.send_request(
            "mcpServerStatus/list",
            Some(json!({ "cursor": null, "limit": 100, "detail": "full" })),
            PendingRequest::McpList,
        );
        self.send_request(
            "experimentalFeature/list",
            Some(json!({ "cursor": null, "limit": 100 })),
            PendingRequest::ExperimentalFeatureList,
        );
        self.send_request(
            "collaborationMode/list",
            Some(json!({})),
            PendingRequest::CollaborationModes,
        );
    }

    fn refresh_skills(&mut self, force_reload: bool) {
        self.send_request(
            "skills/list",
            Some(json!({ "cwds": [cleaned_cwd(&self.settings.cwd)], "forceReload": force_reload })),
            PendingRequest::SkillsList,
        );
    }

    fn send_request(
        &mut self,
        method: &str,
        params: Option<Value>,
        pending: PendingRequest,
    ) -> u64 {
        self.request_id += 1;
        let id = self.request_id;
        self.pending_requests.insert(id, pending);
        let mut request = json!({ "id": id, "method": method });
        if let Some(params) = params {
            request["params"] = params;
        }
        self.app_server.send(request);
        id
    }

    fn send_advanced_protocol_request(&mut self) {
        let method = self.advanced_method.trim().to_string();
        if method.is_empty() {
            return;
        }
        let params = match serde_json::from_str::<Value>(self.advanced_params.trim()) {
            Ok(Value::Null) => None,
            Ok(value) => Some(value),
            Err(_) => {
                self.advanced_result = self.settings.language.tr("invalid_json").to_string();
                return;
            }
        };
        self.send_request(
            &method,
            params,
            PendingRequest::AdvancedProtocol {
                method: method.clone(),
            },
        );
    }

    fn send_response(&self, id: u64, result: Value) {
        self.app_server.send(json!({ "id": id, "result": result }));
    }

    fn poll_server(&mut self, ctx: &EguiContext) {
        while let Ok(event) = self.rx.try_recv() {
            match event {
                ServerEvent::Started(path) => {
                    self.server_status = format!("Using {path}");
                    self.status = "Connecting".to_string();
                }
                ServerEvent::Json(value) => self.handle_protocol_value(value),
                ServerEvent::Stderr(line) => {
                    if line.contains(" ERROR ") || line.starts_with("ERROR") {
                        self.last_error = Some(line);
                    }
                }
                ServerEvent::Exited(message) => {
                    self.server_status = message.clone();
                    self.status = "Codex stopped".to_string();
                    self.last_error = Some(message);
                    self.screen = Screen::Booting;
                }
                ServerEvent::Failed(message) => {
                    self.server_status = "Failed to start".to_string();
                    self.status = "Codex unavailable".to_string();
                    self.last_error = Some(message);
                    self.screen = Screen::Booting;
                }
            }
            ctx.request_repaint();
        }
    }

    fn poll_api_key_validation(&mut self, ctx: &EguiContext) {
        while let Ok(event) = self.api_validation_rx.try_recv() {
            if event.id != self.api_validation_id {
                continue;
            }
            match event.result {
                Ok(success) => {
                    if let Err(err) = write_api_key_auth_file(
                        &isolated_agent_home_for(self.settings.agent_product, LoginAuthMethod::ApiKey),
                        &event.api_key,
                    ) {
                        let message = format!("保存独立 API Key 失败：{err}");
                        self.status = "Sign in".to_string();
                        self.last_error = Some(message.clone());
                        self.login_error = Some(message);
                        self.screen = Screen::Login;
                        continue;
                    }
                    if !success.models.is_empty() {
                        self.model_choices = success.models;
                        self.model_choices_from_api = true;
                    }
                    normalize_selected_model(&mut self.settings, &self.model_choices);
                    if self.settings.model != success.selected_model {
                        self.settings.model = success.selected_model;
                        normalize_selected_model(&mut self.settings, &self.model_choices);
                        let _ = save_settings(&self.settings);
                    }
                    self.login_error =
                        Some(self.settings.language.tr("key_valid_login").to_string());
                    self.status = "Signing in".to_string();
                    if self.app_server.login_method != LoginAuthMethod::ApiKey {
                        self.pending_api_key_login = Some(event.api_key);
                        self.set_login_method(LoginAuthMethod::ApiKey);
                    } else {
                        self.send_api_key_login(event.api_key);
                    }
                }
                Err(error) => {
                    let message = api_key_validation_error_message(self.settings.language, &error);
                    self.status = "Sign in".to_string();
                    self.last_error = Some(message.clone());
                    self.login_error = Some(message);
                    self.screen = Screen::Login;
                }
            }
            ctx.request_repaint();
        }
    }

    fn poll_wecom(&mut self, ctx: &EguiContext) {
        while let Ok(event) = self.wecom_rx.try_recv() {
            match event {
                WeComEvent::Status(status) => {
                    self.wecom_status = status;
                }
                WeComEvent::Text(incoming) => {
                    self.handle_wecom_text(incoming);
                }
                WeComEvent::Error(error) => {
                    self.wecom_status = format!("WeCom error: {error}");
                    self.last_error = Some(error);
                }
            }
            ctx.request_repaint();
        }
    }

    fn poll_wecom_history(&mut self, ctx: &EguiContext) {
        let now = now_ms();
        if now.saturating_sub(self.wecom_routes_last_check_at) < 1_000 {
            return;
        }
        self.wecom_routes_last_check_at = now;
        let path = self.wecom_routes.path.clone();
        let modified_at = file_modified_ms(&path);
        if modified_at.is_none() || modified_at == self.wecom_routes_modified_at {
            return;
        }
        self.wecom_routes_modified_at = modified_at;
        self.wecom_routes = WeComRouteDb::load(path);
        if matches!(self.screen, Screen::Chat) {
            self.merge_wecom_route_threads();
            self.list_threads();
        }
        ctx.request_repaint();
    }

    fn poll_wecom_timers(&mut self, ctx: &EguiContext) {
        let now = now_ms();
        let mut updates = Vec::new();
        for reply in self.wecom_replies.values_mut() {
            if reply.final_started {
                continue;
            }
            let elapsed_second = now.saturating_sub(reply.started_at_ms) / 1_000;
            if elapsed_second == reply.last_status_second && !reply.content.trim().is_empty() {
                continue;
            }
            reply.last_status_second = elapsed_second;
            reply.last_sent_at = now;
            reply.content = wecom_thinking_status(elapsed_second);
            updates.push((
                reply.frame_req_id.clone(),
                reply.stream_id.clone(),
                reply.content.clone(),
            ));
        }
        for (frame_req_id, stream_id, content) in updates {
            self.reply_wecom_stream(&frame_req_id, &stream_id, &content, false);
        }
        if !self.wecom_replies.is_empty() {
            ctx.request_repaint_after(Duration::from_millis(250));
        }
    }

    fn handle_wecom_text(&mut self, incoming: WeComIncomingText) {
        if !self
            .wecom_config
            .as_ref()
            .is_some_and(|config| config.allows(&incoming.sender, &incoming.chat))
        {
            self.reply_wecom_text(&incoming.frame_req_id, "此用户/会话未在 allowlist 中。");
            return;
        }
        let text = incoming.text.trim().to_string();
        if text.is_empty() {
            return;
        }
        if text.starts_with('/') {
            self.handle_wecom_command(incoming, &text);
        } else {
            self.handle_wecom_task(incoming, &text, false);
        }
    }

    fn handle_wecom_command(&mut self, incoming: WeComIncomingText, text: &str) {
        let (cmd, rest) = text
            .split_once(char::is_whitespace)
            .map(|(cmd, rest)| (cmd.trim().to_ascii_lowercase(), rest.trim().to_string()))
            .unwrap_or_else(|| (text.trim().to_ascii_lowercase(), String::new()));
        match cmd.as_str() {
            "/help" | "/?" => self.reply_wecom_text(
                &incoming.frame_req_id,
                "Codex Desktop 企微同步命令：\n/new <任务>  新建 Codex 会话并执行\n/list       查看当前聊天的会话\n/use <序号或thread_id>  切换默认会话\n/status     查看当前会话\n/stop       中断当前运行轮次\n普通文本会发送到当前会话；没有当前会话时会自动新建。",
            ),
            "/new" => {
                if rest.is_empty() {
                    self.reply_wecom_text(&incoming.frame_req_id, "请使用：/new <任务>");
                } else {
                    self.handle_wecom_task(incoming, &rest, true);
                }
            }
            "/list" => {
                let active = self.wecom_routes.active_thread(&incoming.route_key);
                let tasks = self.wecom_routes.tasks(&incoming.route_key);
                if tasks.is_empty() {
                    self.reply_wecom_text(
                        &incoming.frame_req_id,
                        "当前聊天还没有 Codex 会话。发送 /new <任务> 创建。",
                    );
                    return;
                }
                let mut lines = vec!["当前聊天的 Codex 会话：".to_string()];
                for (index, task) in tasks.iter().enumerate() {
                    let marker = if Some(task.thread_id.clone()) == active {
                        "*"
                    } else {
                        " "
                    };
                    lines.push(format!(
                        "{marker} {}. {}\n   {}",
                        index + 1,
                        task.title,
                        task.thread_id
                    ));
                }
                self.reply_wecom_text(&incoming.frame_req_id, &lines.join("\n"));
            }
            "/use" => {
                let Some(thread_id) = self.wecom_routes.resolve_task(&incoming.route_key, &rest)
                else {
                    self.reply_wecom_text(&incoming.frame_req_id, "没有找到这个会话。用 /list 查看可选项。");
                    return;
                };
                let _ = self.wecom_routes.set_active(&incoming.route_key, &thread_id);
                self.selected_thread_id = Some(thread_id.clone());
                self.reply_wecom_text(&incoming.frame_req_id, &format!("已切换到：{thread_id}"));
            }
            "/status" => {
                let active = self.wecom_routes.active_thread(&incoming.route_key);
                let Some(active) = active else {
                    self.reply_wecom_text(&incoming.frame_req_id, "当前没有活动会话。");
                    return;
                };
                let state = if self.busy_threads.contains(&active) {
                    "运行中"
                } else {
                    "空闲"
                };
                self.reply_wecom_text(
                    &incoming.frame_req_id,
                    &format!(
                        "当前会话：{active}\n状态：{state}\n工作目录：{}",
                        self.settings.cwd
                    ),
                );
            }
            "/stop" => {
                let active = self.wecom_routes.active_thread(&incoming.route_key);
                let Some(thread_id) = active else {
                    self.reply_wecom_text(&incoming.frame_req_id, "当前没有活动会话。");
                    return;
                };
                let Some(turn_id) = self.active_turn_ids.get(&thread_id).cloned() else {
                    self.reply_wecom_text(&incoming.frame_req_id, "当前没有可中断的运行轮次。");
                    return;
                };
                self.send_request(
                    "turn/interrupt",
                    Some(json!({ "threadId": thread_id.clone(), "turnId": turn_id })),
                    PendingRequest::TurnAction {
                        thread_id,
                        action: TurnAction::Interrupt,
                    },
                );
                self.reply_wecom_text(&incoming.frame_req_id, "已发送中断。");
            }
            _ => self.reply_wecom_text(&incoming.frame_req_id, "未知命令。发送 /help 查看命令。"),
        }
    }

    fn handle_wecom_task(&mut self, incoming: WeComIncomingText, text: &str, force_new: bool) {
        let input = PendingUserInput::new(text.to_string(), Vec::new(), Vec::new(), None)
            .with_custom_instructions(self.custom_instructions_payload());
        let ctx = WeComTaskContext {
            frame_req_id: incoming.frame_req_id,
            route_key: incoming.route_key.clone(),
            title: compact_title(text),
        };
        let thread_id = if force_new {
            None
        } else {
            self.wecom_routes.active_thread(&incoming.route_key)
        };
        let Some(thread_id) = thread_id else {
            self.start_thread_with_wecom(Some(input), Some(ctx));
            return;
        };
        if self.busy_threads.contains(&thread_id) {
            self.reply_wecom_text(
                &ctx.frame_req_id,
                "当前 Codex 会话还在运行。请稍后继续，或用 /new <任务> 开新会话。",
            );
            return;
        }
        let should_resume = self
            .threads
            .iter()
            .any(|thread| thread.id == thread_id && !thread.loaded);
        if should_resume || !self.threads.iter().any(|thread| thread.id == thread_id) {
            self.resume_thread_with_wecom(thread_id, Some(input), Some(ctx));
            return;
        }
        self.prepare_wecom_turn(&thread_id, &ctx);
        let _ = self
            .wecom_routes
            .set_active(&incoming.route_key, &thread_id);
        self.selected_thread_id = Some(thread_id.clone());
        self.start_turn(thread_id, input);
    }

    fn prepare_wecom_turn(&mut self, thread_id: &str, ctx: &WeComTaskContext) {
        let stream_id = wecom_req_id("stream");
        let started_at_ms = now_ms();
        let content = wecom_thinking_status(0);
        self.wecom_replies.insert(
            thread_id.to_string(),
            WeComReply {
                frame_req_id: ctx.frame_req_id.clone(),
                stream_id: stream_id.clone(),
                content: content.clone(),
                last_sent_at: started_at_ms,
                started_at_ms,
                last_status_second: 0,
                final_started: false,
            },
        );
        self.reply_wecom_stream(&ctx.frame_req_id, &stream_id, &content, false);
    }

    }
