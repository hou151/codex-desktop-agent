impl CodexDesktopApp {
fn handle_response(&mut self, id: u64, value: &Value) {
        let pending = self.pending_requests.remove(&id);
        if let Some(error) = value.get("error") {
            let message = protocol_error(error);
            match pending {
                Some(PendingRequest::Login) | Some(PendingRequest::ChatGptLogin) => {
                    self.status = "Error".to_string();
                    self.last_error = Some(message.clone());
                    self.login_error = Some(message);
                    self.screen = Screen::Login;
                }
                Some(PendingRequest::TurnStart { thread_id, input }) => {
                    self.busy_threads.remove(&thread_id);
                    self.turn_activity.remove(&thread_id);
                    if message.contains("thread not found") {
                        if self.wecom_replies.contains_key(&thread_id) {
                            self.append_wecom_stream(
                                &thread_id,
                                "\n原会话不存在，正在为你新建一个 Codex 会话。",
                                false,
                            );
                        }
                        self.resumed_threads.remove(&thread_id);
                        self.resume_thread(thread_id, Some(input));
                    } else {
                        self.status = "Error".to_string();
                        self.last_error = Some(message.clone());
                        if self.wecom_replies.contains_key(&thread_id) {
                            self.append_wecom_stream(
                                &thread_id,
                                &format!("启动 Codex 任务失败：{message}"),
                                true,
                            );
                        }
                        self.append_message(&thread_id, Message::new(Role::System, message));
                    }
                }
                Some(PendingRequest::ThreadResume {
                    thread_id, wecom, ..
                }) => {
                    self.resuming_threads.remove(&thread_id);
                    self.resumed_threads.remove(&thread_id);
                    self.pending_resume_inputs.remove(&thread_id);
                    self.status = "Error".to_string();
                    self.last_error = Some(message.clone());
                    if let Some(ctx) = wecom {
                        self.wecom_replies.remove(&thread_id);
                        self.reply_wecom_text(
                            &ctx.frame_req_id,
                            &format!("打开 Codex 会话失败：{message}"),
                        );
                    } else {
                        self.append_message(
                            &thread_id,
                            Message::new(Role::System, format!("打开会话失败：{message}")),
                        );
                    }
                }
                Some(PendingRequest::ThreadStart {
                    wecom: Some(ctx), ..
                }) => {
                    self.status = "Error".to_string();
                    self.last_error = Some(message.clone());
                    self.reply_wecom_text(
                        &ctx.frame_req_id,
                        &format!("启动 Codex 会话失败：{message}"),
                    );
                }
                Some(PendingRequest::RateLimitsRead) => {
                    self.rate_limits_summary = Some(message);
                }
                Some(PendingRequest::PluginList) => {
                    self.plugins_summary = Some(message);
                }
                Some(PendingRequest::HookConfigWrite { .. }) => {
                    self.hooks_summary = Some(message);
                }
                Some(PendingRequest::McpList) => {
                    self.mcp_summary = Some(message);
                }
                Some(PendingRequest::SkillsList) => {
                    self.skills_summary = Some(message);
                }
                Some(PendingRequest::SkillSet { .. }) => {
                    self.skills_summary = Some(message);
                }
                Some(PendingRequest::AppsList) => {
                    self.apps_summary = Some(message);
                }
                Some(PendingRequest::ModelList) => {
                    self.config_summary = Some(format!("model/list: {message}"));
                }
                Some(PendingRequest::ConfigRead) => {
                    self.config_summary = Some(message);
                }
                Some(PendingRequest::ConfigBatchWrite) => {
                    self.config_summary = Some(message);
                }
                Some(PendingRequest::ConfigRequirements) => {
                    self.config_requirements_summary = Some(message);
                }
                Some(PendingRequest::AuthStatus) => {
                    self.auth_status_summary = Some(message);
                }
                Some(PendingRequest::ConversationSummary) => {
                    self.conversation_summary = Some(message);
                }
                Some(PendingRequest::ThreadLoadedList) => {
                    self.loaded_threads_summary = Some(message);
                }
                Some(PendingRequest::ThreadTurnsList { .. }) => {
                    self.turns_summary = Some(message);
                }
                Some(PendingRequest::ThreadMetadataUpdate { thread_id })
                | Some(PendingRequest::ThreadUnsubscribe { thread_id })
                | Some(PendingRequest::ThreadElicitation { thread_id, .. }) => {
                    self.append_message(&thread_id, Message::new(Role::System, message));
                }
                Some(PendingRequest::FuzzyFileSearch)
                | Some(PendingRequest::FuzzySearchSessionStart { .. })
                | Some(PendingRequest::FuzzySearchSessionUpdate { .. })
                | Some(PendingRequest::FuzzySearchSessionStop { .. }) => {
                    self.last_error = Some(message);
                }
                Some(PendingRequest::PluginInstall { .. })
                | Some(PendingRequest::PluginUninstall { .. })
                | Some(PendingRequest::PluginRead { .. })
                | Some(PendingRequest::MarketplaceAdd { .. })
                | Some(PendingRequest::MarketplaceRemove { .. })
                | Some(PendingRequest::MarketplaceUpgrade { .. }) => {
                    self.plugins_summary = Some(message);
                }
                Some(PendingRequest::McpOauth { .. })
                | Some(PendingRequest::McpResourceRead { .. })
                | Some(PendingRequest::McpToolCall { .. })
                | Some(PendingRequest::McpReload)
                | Some(PendingRequest::McpConfigWrite { .. }) => {
                    self.mcp_summary = Some(message);
                }
                Some(PendingRequest::ExperimentalFeatureList)
                | Some(PendingRequest::ExperimentalFeatureSet { .. }) => {
                    self.config_summary = Some(message);
                }
                Some(PendingRequest::CollaborationModes) => {
                    self.config_summary = Some(message);
                }
                Some(PendingRequest::ConfigValueWrite { .. }) => {
                    self.config_summary = Some(message);
                }
                Some(PendingRequest::ExternalAgentDetect)
                | Some(PendingRequest::ExternalAgentImport) => {
                    self.external_agent_summary = Some(message);
                }
                Some(PendingRequest::FeedbackUpload)
                | Some(PendingRequest::AddCreditsNudge { .. }) => {
                    self.rate_limits_summary = Some(message);
                    self.usage_action_summary = self.rate_limits_summary.clone();
                }
                Some(PendingRequest::MemoryReset)
                | Some(PendingRequest::ThreadMemoryMode { .. }) => {
                    self.memory_summary = Some(message);
                }
                Some(PendingRequest::WindowsSandboxSetup { .. }) => {
                    self.windows_sandbox_summary = Some(message);
                }
                Some(PendingRequest::GitDiffToRemote) => {
                    self.turn_diffs.insert("git".to_string(), message.clone());
                    self.last_error = Some(message);
                }
                Some(PendingRequest::CommandExec { .. })
                | Some(PendingRequest::CommandResize { .. })
                | Some(PendingRequest::ThreadShellCommand { .. })
                | Some(PendingRequest::ThreadBackgroundTerminalsClean { .. })
                | Some(PendingRequest::CommandWrite)
                | Some(PendingRequest::CommandTerminate) => {
                    self.terminal_output
                        .push_str(&format!("\nerror: {message}\n"));
                    self.terminal_running = false;
                }
                Some(PendingRequest::FsReadDirectory { .. })
                | Some(PendingRequest::FsReadFile { .. })
                | Some(PendingRequest::FsGetMetadata { .. })
                | Some(PendingRequest::FsWriteFile { .. })
                | Some(PendingRequest::FsCreateDirectory { .. })
                | Some(PendingRequest::FsRemove { .. })
                | Some(PendingRequest::FsCopy { .. })
                | Some(PendingRequest::FsWatch { .. })
                | Some(PendingRequest::FsUnwatch { .. }) => {
                    self.file_content = format!("error: {message}");
                }
                Some(PendingRequest::RealtimeStart { .. })
                | Some(PendingRequest::RealtimeAppend { .. })
                | Some(PendingRequest::RealtimeStop { .. })
                | Some(PendingRequest::RealtimeVoices) => {
                    self.realtime_log.push_str(&format!("\nerror: {message}\n"));
                    self.realtime_active = false;
                }
                Some(PendingRequest::ThreadAction { thread_id, action }) => {
                    if action == ThreadAction::Archive && thread_not_found_error(&message) {
                        self.remove_local_thread_references(&thread_id);
                        self.status = "Archived".to_string();
                        return;
                    }
                    if matches!(action, ThreadAction::Archive | ThreadAction::Unarchive) {
                        self.restore_optimistic_thread_action(&thread_id);
                    }
                    self.mark_thread_busy(&thread_id, false);
                    self.status = "Error".to_string();
                    self.last_error = Some(message.clone());
                    self.append_message(&thread_id, Message::new(Role::System, message));
                }
                Some(PendingRequest::TurnAction { thread_id, .. })
                | Some(PendingRequest::ReviewStart { thread_id })
                | Some(PendingRequest::InjectItems { thread_id, .. }) => {
                    self.mark_thread_busy(&thread_id, false);
                    self.status = "Error".to_string();
                    self.last_error = Some(message.clone());
                    self.append_message(&thread_id, Message::new(Role::System, message));
                }
                Some(PendingRequest::AdvancedProtocol { method }) => {
                    self.advanced_result = format!("{method}\nerror: {message}");
                }
                _ => {
                    self.status = "Error".to_string();
                    self.last_error = Some(message);
                }
            }
            return;
        }

        let result = value.get("result").unwrap_or(&Value::Null);
        match pending {
            Some(PendingRequest::Initialize) => {
                self.app_server.send(json!({ "method": "initialized" }));
                self.read_account();
                if let Some(api_key) = self.pending_api_key_login.take() {
                    self.send_api_key_login(api_key);
                } else if self.pending_chatgpt_login {
                    self.pending_chatgpt_login = false;
                    self.send_chatgpt_login_request();
                }
            }
            Some(PendingRequest::AccountRead) => self.handle_account_read(result),
            Some(PendingRequest::Login) => {
                self.api_key_input.clear();
                self.enter_chat_workspace_after_auth();
            }
            Some(PendingRequest::ChatGptLogin) => self.handle_chatgpt_login_start(result),
            Some(PendingRequest::Logout) => {
                self.account_label = None;
                self.screen = Screen::Login;
                self.status = "Signed out".to_string();
                self.threads.clear();
                self.selected_thread_id = None;
            }
            Some(PendingRequest::ThreadList) => self.handle_thread_list(result),
            Some(PendingRequest::ThreadStart {
                initial_input,
                wecom,
            }) => {
                self.handle_thread_start(result, initial_input, wecom);
            }
            Some(PendingRequest::ThreadResume {
                thread_id,
                queued_input,
                wecom,
            }) => {
                self.handle_thread_loaded(&thread_id, result);
                self.resuming_threads.remove(&thread_id);
                self.resumed_threads.insert(thread_id.clone());
                if let Some(ctx) = wecom {
                    self.prepare_wecom_turn(&thread_id, &ctx);
                    let _ = self
                        .wecom_routes
                        .add_task(&ctx.route_key, &thread_id, &ctx.title);
                    self.selected_thread_id = Some(thread_id.clone());
                }
                self.start_resume_inputs(thread_id, queued_input);
            }
            Some(PendingRequest::ThreadRead { thread_id }) => {
                self.handle_thread_loaded(&thread_id, result);
            }
            Some(PendingRequest::TurnStart { thread_id, input }) => {
                self.append_user_input_once(&thread_id, &input);
                self.mark_thread_busy(&thread_id, true);
                if let Some(turn_id) = turn_id_from_result(result) {
                    self.active_turn_ids
                        .insert(thread_id.clone(), turn_id.clone());
                    self.last_turn_ids.insert(thread_id, turn_id);
                }
            }
            Some(PendingRequest::ThreadAction { thread_id, action }) => {
                self.handle_thread_action_response(thread_id, action, result);
            }
            Some(PendingRequest::TurnAction { thread_id, action }) => {
                self.handle_turn_action_response(thread_id, action);
            }
            Some(PendingRequest::ModelList) => self.handle_model_list(result),
            Some(PendingRequest::ConfigRead) => self.handle_config_read(result),
            Some(PendingRequest::RateLimitsRead) => self.handle_rate_limits(result),
            Some(PendingRequest::SkillsList) => self.handle_skills_list(result),
            Some(PendingRequest::SkillSet { name, enabled }) => {
                self.skills_summary = Some(format!(
                    "{name}: {}",
                    if enabled { "enabled" } else { "disabled" }
                ));
                for skill in &mut self.skills {
                    if skill.name == name {
                        skill.enabled = enabled;
                    }
                }
                self.refresh_skills(true);
            }
            Some(PendingRequest::AppsList) => self.handle_apps_list(result),
            Some(PendingRequest::PluginList) => self.handle_plugin_list(result),
            Some(PendingRequest::PluginRead { plugin_name }) => {
                self.handle_plugin_read(plugin_name, result)
            }
            Some(PendingRequest::HookConfigWrite { key }) => {
                self.hooks_summary = Some(format!("{key}: updated"));
                self.refresh_capabilities();
            }
            Some(PendingRequest::McpList) => self.handle_mcp_list(result),
            Some(PendingRequest::McpResourceRead { server, uri }) => {
                self.handle_mcp_resource(server, uri, result)
            }
            Some(PendingRequest::McpToolCall { server, tool }) => {
                self.handle_mcp_tool_result(server, tool, result)
            }
            Some(PendingRequest::ExperimentalFeatureList) => {
                self.handle_experimental_features(result)
            }
            Some(PendingRequest::ExperimentalFeatureSet { name, enabled }) => {
                self.config_summary = Some(format!(
                    "{name}: {}",
                    if enabled { "enabled" } else { "disabled" }
                ));
                self.refresh_capabilities();
            }
            Some(PendingRequest::CollaborationModes) => self.handle_collaboration_modes(result),
            Some(PendingRequest::ConfigValueWrite { key_path }) => {
                self.config_summary = Some(format!("{key_path}: written"));
                self.refresh_capabilities();
            }
            Some(PendingRequest::ConfigBatchWrite) => {
                self.config_summary = Some("config batch written".to_string());
                self.refresh_capabilities();
            }
            Some(PendingRequest::ConfigRequirements) => {
                self.config_requirements_summary = Some(compact_json(result, 2000));
            }
            Some(PendingRequest::AuthStatus) => {
                self.auth_status_summary = Some(compact_json(result, 1200));
            }
            Some(PendingRequest::ConversationSummary) => {
                self.conversation_summary = Some(compact_json(result, 2400));
            }
            Some(PendingRequest::ThreadLoadedList) => {
                self.loaded_threads_summary = Some(compact_json(result, 2000));
            }
            Some(PendingRequest::ThreadTurnsList { thread_id }) => {
                self.turns_summary = Some(format!("{thread_id}\n{}", compact_json(result, 2600)));
            }
            Some(PendingRequest::ThreadMetadataUpdate { thread_id }) => {
                self.append_message(&thread_id, Message::new(Role::System, "Metadata updated"));
                self.refresh_thread(thread_id);
            }
            Some(PendingRequest::ThreadUnsubscribe { thread_id }) => {
                self.threads.retain(|thread| thread.id != thread_id);
                if self.selected_thread_id.as_deref() == Some(&thread_id) {
                    self.selected_thread_id = None;
                }
                self.status = "Unsubscribed".to_string();
            }
            Some(PendingRequest::ThreadElicitation { thread_id, delta }) => {
                self.append_message(
                    &thread_id,
                    Message::new(Role::System, format!("Elicitation counter delta {delta}")),
                );
            }
            Some(PendingRequest::ExternalAgentDetect) => self.handle_external_agent_detect(result),
            Some(PendingRequest::ExternalAgentImport) => {
                self.external_agent_summary = Some("import completed".to_string());
                self.external_agent_items.clear();
                self.refresh_capabilities();
            }
            Some(PendingRequest::FeedbackUpload) => {
                self.rate_limits_summary =
                    Some(format!("feedback uploaded: {}", compact_json(result, 600)));
            }
            Some(PendingRequest::AddCreditsNudge { credit_type }) => {
                let message = match credit_type.as_str() {
                    "add_credits" => "已请求额度购买邮件，并已打开账户管理页。",
                    "usage_limit" => "已请求用量设置邮件，并已打开账户管理页。",
                    _ => "已请求账户额度邮件，并已打开账户管理页。",
                }
                .to_string();
                self.rate_limits_summary = Some(message.clone());
                self.usage_action_summary = Some(message);
            }
            Some(PendingRequest::McpReload) => {
                self.mcp_summary = Some("MCP config reloaded".to_string());
                self.refresh_capabilities();
            }
            Some(PendingRequest::McpConfigWrite { name }) => {
                self.mcp_summary = Some(format!("{name}: updated"));
                self.refresh_capabilities();
            }
            Some(PendingRequest::MarketplaceAdd { source }) => {
                self.plugins_summary = Some(format!("marketplace added: {source}"));
                self.refresh_capabilities();
            }
            Some(PendingRequest::MarketplaceRemove { name }) => {
                self.plugins_summary = Some(format!("marketplace removed: {name}"));
                self.refresh_capabilities();
            }
            Some(PendingRequest::MarketplaceUpgrade { name }) => {
                self.plugins_summary = Some(format!(
                    "marketplace upgraded: {}",
                    name.unwrap_or_else(|| "all".to_string())
                ));
                self.refresh_capabilities();
            }
            Some(PendingRequest::MemoryReset) => {
                self.memory_summary = Some("memory reset".to_string());
            }
            Some(PendingRequest::ThreadMemoryMode { thread_id, enabled }) => {
                self.memory_summary = Some(format!(
                    "{thread_id}: memory {}",
                    if enabled { "enabled" } else { "disabled" }
                ));
            }
            Some(PendingRequest::WindowsSandboxSetup { mode }) => {
                self.windows_sandbox_summary =
                    Some(format!("{mode}: {}", compact_json(result, 600)));
            }
            Some(PendingRequest::GitDiffToRemote) => self.handle_git_diff_to_remote(result),
            Some(PendingRequest::FuzzyFileSearch) => self.handle_file_search(result),
            Some(PendingRequest::ReviewStart { thread_id }) => {
                self.show_review = false;
                self.mark_thread_busy(&thread_id, true);
                if let Some(review_thread_id) = result
                    .get("reviewThreadId")
                    .and_then(Value::as_str)
                    .map(str::to_string)
                {
                    self.selected_thread_id = Some(review_thread_id);
                }
                self.status = "Review started".to_string();
            }
            Some(PendingRequest::InjectItems { thread_id, path }) => {
                self.append_message(
                    &thread_id,
                    Message::new(
                        Role::System,
                        format!("Context added\n{}", compact_path(&path)),
                    ),
                );
                self.show_add_context = false;
                self.status = "Context added".to_string();
            }
            Some(PendingRequest::PluginInstall { plugin_name }) => {
                self.plugins_summary = Some(format!("installed: {plugin_name}"));
                self.refresh_capabilities();
            }
            Some(PendingRequest::PluginUninstall { plugin_id }) => {
                self.plugins_summary = Some(format!("uninstalled: {plugin_id}"));
                self.refresh_capabilities();
            }
            Some(PendingRequest::McpOauth { name }) => {
                if let Some(url) = result.get("authorizationUrl").and_then(Value::as_str) {
                    self.oauth_url = Some(url.to_string());
                    open_external_url(url);
                    self.mcp_summary = Some(format!("{name}: OAuth URL opened"));
                }
            }
            Some(PendingRequest::CommandExec { process_id }) => {
                self.handle_command_exec_done(&process_id, result);
            }
            Some(PendingRequest::CommandResize { process_id }) => {
                self.terminal_output
                    .push_str(&format!("\n[resized] {process_id}\n"));
            }
            Some(PendingRequest::ThreadShellCommand { thread_id, command }) => {
                self.append_message(
                    &thread_id,
                    Message::new(
                        Role::Tool,
                        format!("$ {command}\n{}", compact_json(result, 600)),
                    ),
                );
                self.terminal_output
                    .push_str(&format!("\n[thread shell] {command}\n"));
                self.refresh_thread(thread_id);
            }
            Some(PendingRequest::ThreadBackgroundTerminalsClean { thread_id }) => {
                self.terminal_output
                    .push_str(&format!("\n[cleaned background terminals] {thread_id}\n"));
            }
            Some(PendingRequest::CommandWrite) => {}
            Some(PendingRequest::CommandTerminate) => {
                self.terminal_running = false;
                self.terminal_output.push_str("\n[terminated]\n");
            }
            Some(PendingRequest::FsReadDirectory { path }) => {
                self.handle_fs_directory(path, result)
            }
            Some(PendingRequest::FsReadFile { path }) => self.handle_fs_file(path, result),
            Some(PendingRequest::FsGetMetadata { path }) => {
                self.file_metadata_summary =
                    Some(format!("{path}\n{}", compact_json(result, 1000)));
            }
            Some(PendingRequest::FsWriteFile { path }) => {
                self.file_content.push_str(&format!("\n[saved] {path}\n"));
            }
            Some(PendingRequest::FsCreateDirectory { path }) => {
                self.file_content.push_str(&format!("\n[created] {path}\n"));
                self.read_file_browser_directory(self.file_browser_path.clone());
            }
            Some(PendingRequest::FsRemove { path }) => {
                self.file_content.push_str(&format!("\n[removed] {path}\n"));
                self.file_selected_path = None;
                self.read_file_browser_directory(self.file_browser_path.clone());
            }
            Some(PendingRequest::FsCopy {
                source,
                destination,
            }) => {
                self.file_content
                    .push_str(&format!("\n[copied] {source} -> {destination}\n"));
                self.read_file_browser_directory(self.file_browser_path.clone());
            }
            Some(PendingRequest::FsWatch { watch_id, path }) => {
                self.file_watch_id = Some(watch_id.clone());
                self.file_content
                    .push_str(&format!("\n[watching] {path} ({watch_id})\n"));
            }
            Some(PendingRequest::FsUnwatch { watch_id }) => {
                if self.file_watch_id.as_deref() == Some(&watch_id) {
                    self.file_watch_id = None;
                }
                self.file_content
                    .push_str(&format!("\n[unwatched] {watch_id}\n"));
            }
            Some(PendingRequest::FuzzySearchSessionStart { session_id }) => {
                self.file_search_session_id = Some(session_id.clone());
                self.status = format!("Search session {session_id}");
            }
            Some(PendingRequest::FuzzySearchSessionUpdate { session_id }) => {
                self.status = format!("Search session {session_id}");
                self.handle_file_search(result);
            }
            Some(PendingRequest::FuzzySearchSessionStop { session_id }) => {
                if self.file_search_session_id.as_deref() == Some(&session_id) {
                    self.file_search_session_id = None;
                }
            }
            Some(PendingRequest::RealtimeStart { thread_id }) => {
                self.realtime_active = true;
                self.realtime_log
                    .push_str(&format!("\n[started] {thread_id}\n"));
            }
            Some(PendingRequest::RealtimeAppend { thread_id }) => {
                self.realtime_log
                    .push_str(&format!("\n[sent] {thread_id}\n"));
            }
            Some(PendingRequest::RealtimeStop { thread_id }) => {
                self.realtime_active = false;
                self.realtime_log
                    .push_str(&format!("\n[stopped] {thread_id}\n"));
            }
            Some(PendingRequest::RealtimeVoices) => self.handle_realtime_voices(result),
            Some(PendingRequest::AdvancedProtocol { method }) => {
                self.advanced_result = format!("{method}\n{}", compact_json(result, 4000));
            }
            None => {}
        }
    }

    fn handle_account_read(&mut self, result: &Value) {
        let account = result.get("account");
        if account.is_some_and(|value| !value.is_null()) {
            self.account_label = account_label(account.unwrap());
            self.login_error = None;
            self.chatgpt_login_url = None;
            self.chatgpt_user_code = None;
            let already_in_chat = matches!(self.screen, Screen::Chat);
            self.screen = Screen::Chat;
            self.status = "Ready".to_string();
            if !already_in_chat {
                self.list_threads();
                self.refresh_capabilities();
            }
        } else {
            self.account_label = None;
            if !matches!(self.screen, Screen::Chat) {
                self.screen = Screen::Login;
                self.status = "Sign in".to_string();
            }
        }
    }

    fn enter_chat_workspace_after_auth(&mut self) {
        self.login_error = None;
        self.chatgpt_login_url = None;
        self.chatgpt_user_code = None;
        self.screen = Screen::Chat;
        self.status = "Connected".to_string();
        self.read_account();
        self.list_threads();
        self.refresh_capabilities();
    }

    fn handle_chatgpt_login_start(&mut self, result: &Value) {
        self.chatgpt_login_url = result
            .get("authUrl")
            .or_else(|| result.get("authorizationUrl"))
            .or_else(|| result.get("verificationUrl"))
            .and_then(Value::as_str)
            .map(str::to_string);
        self.chatgpt_user_code = result
            .get("userCode")
            .and_then(Value::as_str)
            .map(str::to_string);
        if let Some(url) = &self.chatgpt_login_url {
            open_external_url(url);
        }
        self.login_error = Some(
            self.settings
                .language
                .tr("chatgpt_login_waiting")
                .to_string(),
        );
        self.status = "Signing in".to_string();
    }

    fn handle_thread_list(&mut self, result: &Value) {
        let Some(data) = result.get("data").and_then(Value::as_array) else {
            return;
        };

        let mut next_threads = Vec::new();
        for raw_thread in data {
            if let Some(mut next) = CodexThread::from_value(raw_thread) {
                if let Some(existing) = self.threads.iter().find(|thread| thread.id == next.id) {
                    next.messages = existing.messages.clone();
                    next.loaded = existing.loaded;
                }
                next_threads.push(next);
            }
        }
        next_threads.sort_by(|a, b| b.updated_at.cmp(&a.updated_at));
        self.threads = next_threads;
        self.merge_wecom_route_threads();

        if let Some(selected) = self.selected_thread_id.clone() {
            let selected_known = self.threads.iter().any(|thread| thread.id == selected)
                || self.resuming_threads.contains(&selected)
                || self.busy_threads.contains(&selected)
                || self
                    .wecom_routes
                    .all_tasks()
                    .iter()
                    .any(|task| task.thread_id == selected);
            if !selected_known {
                self.selected_thread_id = None;
            }
        }
        self.status = if self.threads.is_empty() {
            "Ready".to_string()
        } else {
            format!("{} threads", self.threads.len())
        };
    }

    }
