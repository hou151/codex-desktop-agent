impl CodexDesktopApp {
fn setup_windows_sandbox(&mut self, elevated: bool) {
        let mode = if elevated { "elevated" } else { "unelevated" }.to_string();
        self.send_request(
            "windowsSandbox/setupStart",
            Some(json!({
                "mode": mode,
                "cwd": cleaned_cwd(&self.settings.cwd)
            })),
            PendingRequest::WindowsSandboxSetup {
                mode: if elevated {
                    "elevated".to_string()
                } else {
                    "unelevated".to_string()
                },
            },
        );
    }

    fn git_diff_to_remote(&mut self) {
        self.send_request(
            "gitDiffToRemote",
            Some(json!({ "cwd": cleaned_cwd(&self.settings.cwd) })),
            PendingRequest::GitDiffToRemote,
        );
    }

    fn run_terminal_command(&mut self) {
        let command = self.terminal_command.trim().to_string();
        if command.is_empty() || self.terminal_running {
            return;
        }
        let process_id = format!("codex-desktop-{}-{}", now(), self.request_id + 1);
        self.terminal_process_id = Some(process_id.clone());
        self.terminal_running = true;
        self.terminal_output.push_str(&format!("\n$ {command}\n"));
        let command_args = shell_command_args(&command);
        self.send_request(
            "command/exec",
            Some(json!({
                "command": command_args,
                "processId": process_id.clone(),
                "cwd": cleaned_cwd(&self.settings.cwd),
                "tty": true,
                "size": self.terminal_size_value(),
                "streamStdin": true,
                "streamStdoutStderr": true,
                "disableTimeout": true
            })),
            PendingRequest::CommandExec { process_id },
        );
    }

    fn terminal_size_value(&self) -> Value {
        json!({
            "rows": self.terminal_rows.trim().parse::<u64>().unwrap_or(30).clamp(8, 200),
            "cols": self.terminal_cols.trim().parse::<u64>().unwrap_or(120).clamp(20, 400)
        })
    }

    fn resize_terminal(&mut self) {
        let Some(process_id) = self.terminal_process_id.clone() else {
            return;
        };
        self.send_request(
            "command/exec/resize",
            Some(json!({
                "processId": process_id.clone(),
                "size": self.terminal_size_value()
            })),
            PendingRequest::CommandResize { process_id },
        );
    }

    fn run_thread_shell_command(&mut self) {
        let Some(thread_id) = self.selected_thread_id.clone() else {
            return;
        };
        let command = self.terminal_command.trim().to_string();
        if command.is_empty() {
            return;
        }
        self.terminal_output
            .push_str(&format!("\n[thread shell] $ {command}\n"));
        self.send_request(
            "thread/shellCommand",
            Some(json!({
                "threadId": thread_id.clone(),
                "command": command.clone()
            })),
            PendingRequest::ThreadShellCommand { thread_id, command },
        );
    }

    fn clean_thread_background_terminals(&mut self) {
        let Some(thread_id) = self.selected_thread_id.clone() else {
            return;
        };
        self.send_request(
            "thread/backgroundTerminals/clean",
            Some(json!({ "threadId": thread_id.clone() })),
            PendingRequest::ThreadBackgroundTerminalsClean { thread_id },
        );
    }

    fn write_terminal_input(&mut self, close_stdin: bool) {
        let Some(process_id) = self.terminal_process_id.clone() else {
            return;
        };
        let input = std::mem::take(&mut self.terminal_input);
        let delta = if input.is_empty() {
            None
        } else {
            Some(general_purpose::STANDARD.encode(input.as_bytes()))
        };
        self.send_request(
            "command/exec/write",
            Some(json!({
                "processId": process_id,
                "deltaBase64": delta,
                "closeStdin": close_stdin
            })),
            PendingRequest::CommandWrite,
        );
    }

    fn terminate_terminal(&mut self) {
        let Some(process_id) = self.terminal_process_id.clone() else {
            return;
        };
        self.send_request(
            "command/exec/terminate",
            Some(json!({ "processId": process_id })),
            PendingRequest::CommandTerminate,
        );
    }

    fn handle_command_exec_done(&mut self, process_id: &str, result: &Value) {
        if self.terminal_process_id.as_deref() != Some(process_id) {
            return;
        }
        let stdout = result.get("stdout").and_then(Value::as_str).unwrap_or("");
        let stderr = result.get("stderr").and_then(Value::as_str).unwrap_or("");
        if !stdout.is_empty() {
            self.terminal_output.push_str(stdout);
        }
        if !stderr.is_empty() {
            self.terminal_output.push_str("[stderr] ");
            self.terminal_output.push_str(stderr);
        }
        let exit_code = result.get("exitCode").and_then(Value::as_i64).unwrap_or(-1);
        self.terminal_output
            .push_str(&format!("\n[exit {exit_code}]\n"));
        self.terminal_running = false;
    }

    fn read_file_browser_directory(&mut self, path: String) {
        let absolute = make_absolute_path(&cleaned_cwd(&self.settings.cwd), &path)
            .display()
            .to_string();
        self.send_request(
            "fs/readDirectory",
            Some(json!({ "path": absolute.clone() })),
            PendingRequest::FsReadDirectory { path: absolute },
        );
    }

    fn read_file_browser_file(&mut self, path: String) {
        let absolute = make_absolute_path(&cleaned_cwd(&self.settings.cwd), &path)
            .display()
            .to_string();
        self.send_request(
            "fs/readFile",
            Some(json!({ "path": absolute.clone() })),
            PendingRequest::FsReadFile { path: absolute },
        );
    }

    fn read_file_browser_metadata(&mut self) {
        let path = self
            .file_selected_path
            .clone()
            .unwrap_or_else(|| self.file_browser_path.clone());
        let absolute = make_absolute_path(&cleaned_cwd(&self.settings.cwd), &path)
            .display()
            .to_string();
        self.send_request(
            "fs/getMetadata",
            Some(json!({ "path": absolute.clone() })),
            PendingRequest::FsGetMetadata { path: absolute },
        );
    }

    fn write_file_browser_file(&mut self) {
        let Some(path) = self.file_selected_path.clone() else {
            return;
        };
        let data = general_purpose::STANDARD.encode(self.file_content.as_bytes());
        self.send_request(
            "fs/writeFile",
            Some(json!({ "path": path.clone(), "dataBase64": data })),
            PendingRequest::FsWriteFile { path },
        );
    }

    fn create_file_browser_directory(&mut self) {
        let name = self.file_new_dir.trim().to_string();
        if name.is_empty() {
            return;
        }
        let path = make_absolute_path(&self.file_browser_path, &name)
            .display()
            .to_string();
        self.send_request(
            "fs/createDirectory",
            Some(json!({ "path": path.clone(), "recursive": true })),
            PendingRequest::FsCreateDirectory { path },
        );
    }

    fn remove_selected_file_browser_path(&mut self) {
        let Some(path) = self.file_selected_path.clone() else {
            return;
        };
        self.send_request(
            "fs/remove",
            Some(json!({ "path": path.clone(), "recursive": true, "force": true })),
            PendingRequest::FsRemove { path },
        );
    }

    fn copy_selected_file_browser_path(&mut self) {
        let Some(source) = self.file_selected_path.clone() else {
            return;
        };
        let destination = self.file_copy_destination.trim().to_string();
        if destination.is_empty() {
            return;
        }
        let destination = make_absolute_path(&self.file_browser_path, &destination)
            .display()
            .to_string();
        self.send_request(
            "fs/copy",
            Some(json!({
                "sourcePath": source.clone(),
                "destinationPath": destination.clone(),
                "recursive": true
            })),
            PendingRequest::FsCopy {
                source,
                destination,
            },
        );
    }

    fn watch_file_browser_path(&mut self) {
        if self.file_watch_id.is_some() {
            return;
        }
        let path = self
            .file_selected_path
            .clone()
            .unwrap_or_else(|| self.file_browser_path.clone());
        let watch_id = format!("codex-desktop-watch-{}", now());
        self.send_request(
            "fs/watch",
            Some(json!({ "watchId": watch_id.clone(), "path": path.clone() })),
            PendingRequest::FsWatch { watch_id, path },
        );
    }

    fn unwatch_file_browser_path(&mut self) {
        let Some(watch_id) = self.file_watch_id.clone() else {
            return;
        };
        self.send_request(
            "fs/unwatch",
            Some(json!({ "watchId": watch_id.clone() })),
            PendingRequest::FsUnwatch { watch_id },
        );
    }

    fn start_file_search_session(&mut self) {
        let session_id = format!("codex-desktop-fuzzy-{}", now());
        self.send_request(
            "fuzzyFileSearch/sessionStart",
            Some(json!({
                "sessionId": session_id.clone(),
                "roots": [cleaned_cwd(&self.settings.cwd)]
            })),
            PendingRequest::FuzzySearchSessionStart { session_id },
        );
    }

    fn update_file_search_session(&mut self) {
        let Some(session_id) = self.file_search_session_id.clone() else {
            self.start_file_search_session();
            return;
        };
        self.send_request(
            "fuzzyFileSearch/sessionUpdate",
            Some(json!({
                "sessionId": session_id.clone(),
                "query": self.add_context_query.trim()
            })),
            PendingRequest::FuzzySearchSessionUpdate { session_id },
        );
    }

    fn stop_file_search_session(&mut self) {
        let Some(session_id) = self.file_search_session_id.clone() else {
            return;
        };
        self.send_request(
            "fuzzyFileSearch/sessionStop",
            Some(json!({ "sessionId": session_id.clone() })),
            PendingRequest::FuzzySearchSessionStop { session_id },
        );
    }

    fn handle_fs_directory(&mut self, path: String, result: &Value) {
        self.file_browser_path = path.clone();
        self.file_selected_path = None;
        self.file_content.clear();
        let mut entries = Vec::new();
        if let Some(raw_entries) = result.get("entries").and_then(Value::as_array) {
            for entry in raw_entries {
                let Some(name) = entry.get("fileName").and_then(Value::as_str) else {
                    continue;
                };
                let child = PathBuf::from(&path).join(name).display().to_string();
                entries.push(FileEntryInfo {
                    name: name.to_string(),
                    path: child,
                    is_directory: entry
                        .get("isDirectory")
                        .and_then(Value::as_bool)
                        .unwrap_or(false),
                    is_file: entry
                        .get("isFile")
                        .and_then(Value::as_bool)
                        .unwrap_or(false),
                });
            }
        }
        entries.sort_by(|a, b| {
            b.is_directory
                .cmp(&a.is_directory)
                .then_with(|| a.name.cmp(&b.name))
        });
        self.file_entries = entries;
    }

    fn handle_fs_file(&mut self, path: String, result: &Value) {
        self.file_selected_path = Some(path);
        let raw = result
            .get("dataBase64")
            .and_then(Value::as_str)
            .unwrap_or("");
        self.file_content = decode_base64_lossy(raw);
    }

    fn start_realtime(&mut self) {
        let Some(thread_id) = self.selected_thread_id.clone() else {
            return;
        };
        self.send_request(
            "thread/realtime/start",
            Some(json!({
                "threadId": thread_id.clone(),
                "outputModality": "text",
                "prompt": if self.realtime_prompt.trim().is_empty() {
                    None
                } else {
                    Some(self.realtime_prompt.trim().to_string())
                },
                "transport": { "type": "websocket" },
                "voice": null
            })),
            PendingRequest::RealtimeStart { thread_id },
        );
    }

    fn append_realtime_text(&mut self) {
        let Some(thread_id) = self.selected_thread_id.clone() else {
            return;
        };
        let text = self.realtime_text.trim().to_string();
        if text.is_empty() {
            return;
        }
        self.realtime_text.clear();
        self.send_request(
            "thread/realtime/appendText",
            Some(json!({ "threadId": thread_id.clone(), "text": text })),
            PendingRequest::RealtimeAppend { thread_id },
        );
    }

    fn stop_realtime(&mut self) {
        let Some(thread_id) = self.selected_thread_id.clone() else {
            return;
        };
        self.send_request(
            "thread/realtime/stop",
            Some(json!({ "threadId": thread_id.clone() })),
            PendingRequest::RealtimeStop { thread_id },
        );
    }

    fn list_realtime_voices(&mut self) {
        self.send_request(
            "thread/realtime/listVoices",
            Some(json!({})),
            PendingRequest::RealtimeVoices,
        );
    }

    fn handle_realtime_voices(&mut self, result: &Value) {
        self.realtime_voices = collect_strings(result.get("voices"));
        if self.realtime_voices.is_empty() {
            self.realtime_log
                .push_str(&format!("\nvoices: {}\n", compact_json(result, 240)));
        }
    }

    fn handle_thread_start(
        &mut self,
        result: &Value,
        initial_input: Option<PendingUserInput>,
        wecom: Option<WeComTaskContext>,
    ) {
        let Some(raw_thread) = result.get("thread") else {
            return;
        };
        let Some(mut thread) = CodexThread::from_value(raw_thread) else {
            return;
        };
        thread.loaded = true;
        let thread_id = thread.id.clone();
        self.upsert_thread(thread);
        self.resuming_threads.remove(&thread_id);
        self.resumed_threads.insert(thread_id.clone());
        self.selected_thread_id = Some(thread_id.clone());
        self.status = "New thread".to_string();
        if let Some(ctx) = wecom {
            self.prepare_wecom_turn(&thread_id, &ctx);
            let _ = self
                .wecom_routes
                .add_task(&ctx.route_key, &thread_id, &ctx.title);
        }
        self.set_thread_memory_for(&thread_id, self.settings.memory_enabled);
        if let Some(input) = initial_input {
            self.start_turn(thread_id, input);
        }
    }

    fn handle_thread_loaded(&mut self, thread_id: &str, result: &Value) {
        let raw_thread = result.get("thread").unwrap_or(result);
        let Some(mut thread) = CodexThread::from_value(raw_thread) else {
            return;
        };
        thread.loaded = true;
        self.upsert_thread(thread);
        if let Some(elapsed_ms) = self.last_turn_elapsed_ms.get(thread_id).copied() {
            self.decorate_last_assistant_message(thread_id, elapsed_ms);
        }
        if self.selected_thread_id.as_deref() == Some(thread_id) {
            self.status = "Ready".to_string();
        }
    }

    fn handle_server_request(&mut self, id: u64, method: &str, value: &Value) {
        if let Some(result) = self.wecom_auto_approval_result(method, value) {
            self.send_response(id, result);
            return;
        }

        let language = self.settings.language;
        match method {
            "item/commandExecution/requestApproval" => {
                let params = value.get("params").unwrap_or(&Value::Null);
                let command = params
                    .get("command")
                    .and_then(Value::as_str)
                    .map(str::to_string);
                let cwd = params
                    .get("cwd")
                    .and_then(Value::as_str)
                    .map(str::to_string);
                let reason = params
                    .get("reason")
                    .and_then(Value::as_str)
                    .map(str::to_string);
                let thread_id = params
                    .get("threadId")
                    .and_then(Value::as_str)
                    .unwrap_or("")
                    .to_string();
                let item_id = params
                    .get("itemId")
                    .and_then(Value::as_str)
                    .unwrap_or("")
                    .to_string();
                self.pending_approvals.push(ApprovalPrompt {
                    id,
                    kind: ApprovalKind::Command,
                    thread_id,
                    item_id,
                    title: language.tr("command_approval").to_string(),
                    body: language.tr("command_approval_body").to_string(),
                    command,
                    cwd,
                    reason,
                });
            }
            "item/fileChange/requestApproval" => {
                let params = value.get("params").unwrap_or(&Value::Null);
                let thread_id = params
                    .get("threadId")
                    .and_then(Value::as_str)
                    .unwrap_or("")
                    .to_string();
                let item_id = params
                    .get("itemId")
                    .and_then(Value::as_str)
                    .unwrap_or("")
                    .to_string();
                let reason = params
                    .get("reason")
                    .and_then(Value::as_str)
                    .map(str::to_string);
                let grant_root = params
                    .get("grantRoot")
                    .and_then(Value::as_str)
                    .map(str::to_string);
                self.pending_approvals.push(ApprovalPrompt {
                    id,
                    kind: ApprovalKind::FileChange,
                    thread_id,
                    item_id,
                    title: language.tr("file_approval").to_string(),
                    body: grant_root
                        .map(|root| match language {
                            Language::Zh => format!("Codex 想要在 {root} 下获得写入权限。"),
                            Language::En => format!("Codex wants write access under {root}."),
                        })
                        .unwrap_or_else(|| language.tr("file_approval_body").to_string()),
                    command: None,
                    cwd: None,
                    reason,
                });
            }
            "item/permissions/requestApproval" => {
                self.pending_approvals.push(generic_approval(
                    id,
                    ApprovalKind::Permissions,
                    value,
                    language.tr("permission_approval"),
                    language.tr("permission_approval_body"),
                ));
            }
            "item/tool/requestUserInput" => {
                self.pending_approvals.push(generic_approval(
                    id,
                    ApprovalKind::ToolInput,
                    value,
                    language.tr("input_requested"),
                    language.tr("input_requested_body"),
                ));
            }
            "item/tool/call" => {
                self.pending_approvals.push(generic_approval(
                    id,
                    ApprovalKind::DynamicTool,
                    value,
                    language.tr("tool_call"),
                    language.tr("tool_call_body"),
                ));
            }
            "execCommandApproval" => {
                self.pending_approvals.push(generic_approval(
                    id,
                    ApprovalKind::LegacyCommand,
                    value,
                    language.tr("command_approval"),
                    language.tr("command_approval_body"),
                ));
            }
            "applyPatchApproval" => {
                self.pending_approvals.push(generic_approval(
                    id,
                    ApprovalKind::LegacyPatch,
                    value,
                    language.tr("patch_approval"),
                    language.tr("patch_approval_body"),
                ));
            }
            "mcpServer/elicitation/request" => {
                self.pending_approvals.push(generic_approval(
                    id,
                    ApprovalKind::McpElicitation,
                    value,
                    "MCP",
                    value
                        .get("params")
                        .and_then(|params| params.get("message"))
                        .and_then(Value::as_str)
                        .unwrap_or("MCP server requested user input."),
                ));
            }
            "account/chatgptAuthTokens/refresh" => {
                self.app_server.send(json!({
                    "id": id,
                    "error": {
                        "code": -32603,
                        "message": "Codex Desktop does not handle this request yet."
                    }
                }));
            }
            _ => {
                self.app_server.send(json!({
                    "id": id,
                    "error": {
                        "code": -32601,
                        "message": format!("Unsupported server request: {method}")
                    }
                }));
            }
        }
    }

    }
