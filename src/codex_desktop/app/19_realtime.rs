impl CodexDesktopApp {
fn ui_diff(&mut self, ctx: &EguiContext) {
        if !self.show_diff {
            return;
        }
        let language = self.settings.language;
        let mut diff = self
            .selected_thread_id
            .as_ref()
            .and_then(|id| self.turn_diffs.get(id))
            .cloned()
            .unwrap_or_else(|| language.tr("no_patch_details").to_string());
        egui::Window::new(language.tr("diff"))
            .resizable(true)
            .default_width(860.0)
            .default_height(560.0)
            .show(ctx, |ui| {
                ui.horizontal(|ui| {
                    if quiet_button(ui, language.tr("review")).clicked() {
                        self.show_review = true;
                    }
                    if quiet_button(ui, language.tr("cancel")).clicked() {
                        self.show_diff = false;
                    }
                });
                ui.add_space(8.0);
                ScrollArea::vertical()
                    .auto_shrink([false, false])
                    .show(ui, |ui| {
                        ui.add(app_text_edit(
                            TextEdit::multiline(&mut diff)
                                .font(egui::TextStyle::Monospace)
                                .desired_rows(28)
                                .interactive(false)
                                .desired_width(ui.available_width()),
                        ));
                    });
            });
    }

    fn ui_terminal(&mut self, ctx: &EguiContext) {
        if !self.show_terminal {
            return;
        }
        let language = self.settings.language;
        egui::Window::new(language.tr("terminal"))
            .resizable(true)
            .default_width(840.0)
            .default_height(560.0)
            .show(ctx, |ui| {
                ui.horizontal(|ui| {
                    ui.add_sized(
                        Vec2::new((ui.available_width() - 190.0).max(280.0), 34.0),
                        app_text_edit(
                            TextEdit::singleline(&mut self.terminal_command)
                                .hint_text("bash -lc ..."),
                        ),
                    );
                    if primary_button_enabled(
                        ui,
                        language.tr("run"),
                        Vec2::new(70.0, 34.0),
                        !self.terminal_running,
                    )
                    .clicked()
                    {
                        self.run_terminal_command();
                    }
                    if quiet_button(ui, language.tr("thread_shell")).clicked() {
                        self.run_thread_shell_command();
                    }
                    if quiet_button(ui, language.tr("terminate")).clicked() {
                        self.terminate_terminal();
                    }
                    if quiet_button(ui, language.tr("clean_terminals")).clicked() {
                        self.clean_thread_background_terminals();
                    }
                });
                ui.horizontal(|ui| {
                    ui.add_sized(
                        Vec2::new(64.0, 30.0),
                        app_text_edit(
                            TextEdit::singleline(&mut self.terminal_rows).hint_text("rows"),
                        ),
                    );
                    ui.add_sized(
                        Vec2::new(64.0, 30.0),
                        app_text_edit(
                            TextEdit::singleline(&mut self.terminal_cols).hint_text("cols"),
                        ),
                    );
                    if quiet_button(ui, language.tr("resize")).clicked() {
                        self.resize_terminal();
                    }
                });
                ui.add_space(8.0);
                ui.add(app_text_edit(
                    TextEdit::multiline(&mut self.terminal_output)
                        .font(egui::TextStyle::Monospace)
                        .desired_rows(20)
                        .desired_width(ui.available_width()),
                ));
                ui.add_space(8.0);
                ui.horizontal(|ui| {
                    ui.add_sized(
                        Vec2::new((ui.available_width() - 190.0).max(260.0), 34.0),
                        app_text_edit(
                            TextEdit::singleline(&mut self.terminal_input)
                                .hint_text(language.tr("stdin")),
                        ),
                    );
                    if quiet_button(ui, language.tr("stdin")).clicked() {
                        self.write_terminal_input(false);
                    }
                    if quiet_button(ui, language.tr("close_stdin")).clicked() {
                        self.write_terminal_input(true);
                    }
                });
            });
    }

    fn ui_files(&mut self, ctx: &EguiContext) {
        if !self.show_files {
            return;
        }
        let language = self.settings.language;
        let entries = self.file_entries.clone();
        egui::Window::new(language.tr("files"))
            .resizable(true)
            .default_width(940.0)
            .default_height(620.0)
            .show(ctx, |ui| {
                ui.horizontal(|ui| {
                    ui.add_sized(
                        Vec2::new((ui.available_width() - 220.0).max(300.0), 34.0),
                        app_text_edit(TextEdit::singleline(&mut self.file_browser_path)),
                    );
                    if quiet_button(ui, language.tr("parent")).clicked() {
                        let parent = PathBuf::from(&self.file_browser_path)
                            .parent()
                            .map(|path| path.display().to_string())
                            .unwrap_or_else(|| self.file_browser_path.clone());
                        self.read_file_browser_directory(parent);
                    }
                    if primary_button(ui, language.tr("read"), Vec2::new(70.0, 34.0)).clicked() {
                        self.read_file_browser_directory(self.file_browser_path.clone());
                    }
                });
                ui.horizontal(|ui| {
                    ui.add_sized(
                        Vec2::new((ui.available_width() - 112.0).max(260.0), 32.0),
                        app_text_edit(
                            TextEdit::singleline(&mut self.file_new_dir)
                                .hint_text(language.tr("create_dir")),
                        ),
                    );
                    if quiet_button(ui, language.tr("create_dir")).clicked() {
                        self.create_file_browser_directory();
                    }
                });
                ui.add_space(8.0);
                ui.columns(2, |columns| {
                    ScrollArea::vertical()
                        .max_height(460.0)
                        .auto_shrink([false, false])
                        .show(&mut columns[0], |ui| {
                            for entry in entries {
                                let prefix = if entry.is_directory { "[d]" } else { "[f]" };
                                if quiet_button(ui, &format!("{prefix} {}", entry.name)).clicked() {
                                    if entry.is_directory {
                                        self.read_file_browser_directory(entry.path.clone());
                                    } else if entry.is_file {
                                        self.read_file_browser_file(entry.path.clone());
                                    }
                                }
                            }
                        });
                    columns[1].vertical(|ui| {
                        if let Some(path) = &self.file_selected_path {
                            ui.label(RichText::new(path).size(12.0).color(text_muted()));
                        }
                        ui.add(app_text_edit(
                            TextEdit::multiline(&mut self.file_content)
                                .font(egui::TextStyle::Monospace)
                                .desired_rows(22)
                                .desired_width(ui.available_width()),
                        ));
                        ui.horizontal(|ui| {
                            if quiet_button(ui, language.tr("save")).clicked() {
                                self.write_file_browser_file();
                            }
                            if quiet_button(ui, language.tr("inject")).clicked() {
                                if let Some(path) = self.file_selected_path.clone() {
                                    self.inject_context_file(path);
                                }
                            }
                            if quiet_button(ui, language.tr("remove")).clicked() {
                                self.remove_selected_file_browser_path();
                            }
                            if quiet_button(ui, language.tr("metadata")).clicked() {
                                self.read_file_browser_metadata();
                            }
                            if self.file_watch_id.is_some() {
                                if quiet_button(ui, language.tr("unwatch")).clicked() {
                                    self.unwatch_file_browser_path();
                                }
                            } else if quiet_button(ui, language.tr("watch")).clicked() {
                                self.watch_file_browser_path();
                            }
                        });
                        ui.horizontal(|ui| {
                            ui.add_sized(
                                Vec2::new((ui.available_width() - 76.0).max(220.0), 32.0),
                                app_text_edit(
                                    TextEdit::singleline(&mut self.file_copy_destination)
                                        .hint_text(language.tr("copy_to")),
                                ),
                            );
                            if quiet_button(ui, language.tr("copy")).clicked() {
                                self.copy_selected_file_browser_path();
                            }
                        });
                        if let Some(metadata) = &self.file_metadata_summary {
                            diagnostics_section(ui, language.tr("metadata"), metadata);
                        }
                    });
                });
            });
    }

    fn ui_realtime(&mut self, ctx: &EguiContext) {
        if !self.show_realtime {
            return;
        }
        let language = self.settings.language;
        egui::Window::new(language.tr("realtime"))
            .resizable(true)
            .default_width(720.0)
            .default_height(540.0)
            .show(ctx, |ui| {
                ui.horizontal(|ui| {
                    if primary_button_enabled(
                        ui,
                        language.tr("start"),
                        Vec2::new(72.0, 34.0),
                        !self.realtime_active && self.selected_thread_id.is_some(),
                    )
                    .clicked()
                    {
                        self.start_realtime();
                    }
                    if quiet_button(ui, language.tr("stop")).clicked() {
                        self.stop_realtime();
                    }
                    if quiet_button(ui, "voices").clicked() {
                        self.list_realtime_voices();
                    }
                });
                ui.add_sized(
                    Vec2::new(ui.available_width(), 34.0),
                    app_text_edit(
                        TextEdit::singleline(&mut self.realtime_prompt).hint_text("system prompt"),
                    ),
                );
                ui.add_space(8.0);
                ui.add(app_text_edit(
                    TextEdit::multiline(&mut self.realtime_log)
                        .desired_rows(16)
                        .desired_width(ui.available_width()),
                ));
                ui.add_space(8.0);
                ui.horizontal(|ui| {
                    ui.add_sized(
                        Vec2::new((ui.available_width() - 90.0).max(260.0), 34.0),
                        app_text_edit(
                            TextEdit::singleline(&mut self.realtime_text)
                                .hint_text(language.tr("composer_hint")),
                        ),
                    );
                    if primary_button(ui, language.tr("send"), Vec2::new(72.0, 34.0)).clicked() {
                        self.append_realtime_text();
                    }
                });
                if !self.realtime_voices.is_empty() {
                    ui.label(
                        RichText::new(format!("voices: {}", self.realtime_voices.join(", ")))
                            .size(12.0)
                            .color(text_muted()),
                    );
                }
            });
    }

    fn ui_approvals(&mut self, ctx: &EguiContext) {
        let Some(prompt) = self.pending_approvals.first().cloned() else {
            return;
        };
        let language = self.settings.language;
        egui::Window::new(prompt.title.clone())
            .collapsible(false)
            .resizable(true)
            .default_width(620.0)
            .show(ctx, |ui| {
                ui.label(RichText::new(prompt.body).strong());
                if let Some(reason) = &prompt.reason {
                    ui.add_space(8.0);
                    ui.label(RichText::new(reason).color(Color32::from_rgb(90, 94, 99)));
                }
                if let Some(cwd) = &prompt.cwd {
                    ui.add_space(8.0);
                    ui.label(RichText::new(format!("cwd: {cwd}")).size(12.0).weak());
                }
                if !prompt.thread_id.is_empty() || !prompt.item_id.is_empty() {
                    ui.add_space(4.0);
                    ui.label(
                        RichText::new(format!(
                            "thread: {}  item: {}",
                            if prompt.thread_id.is_empty() {
                                "-"
                            } else {
                                &prompt.thread_id
                            },
                            if prompt.item_id.is_empty() {
                                "-"
                            } else {
                                &prompt.item_id
                            }
                        ))
                        .size(11.0)
                        .weak(),
                    );
                }
                if let Some(command) = &prompt.command {
                    ui.add_space(8.0);
                    Frame::NONE
                        .fill(Color32::from_rgb(246, 246, 242))
                        .stroke(Stroke::new(1.0, Color32::from_rgb(222, 222, 216)))
                        .corner_radius(8.0)
                        .inner_margin(Margin::same(12))
                        .show(ui, |ui| {
                            ui.label(RichText::new(command).monospace());
                        });
                }
                ui.add_space(12.0);
                ui.horizontal(|ui| {
                    if quiet_button(ui, language.tr("decline")).clicked() {
                        self.send_response(prompt.id, prompt.kind.decline_result());
                        self.pending_approvals.retain(|item| item.id != prompt.id);
                    }
                    if primary_button(ui, language.tr("allow"), Vec2::new(88.0, 34.0)).clicked() {
                        self.send_response(prompt.id, prompt.kind.accept_result());
                        self.pending_approvals.retain(|item| item.id != prompt.id);
                    }
                });
            });
    }
}
impl App for CodexDesktopApp {
    fn ui(&mut self, ui: &mut Ui, _frame: &mut eframe::Frame) {
        set_current_theme(self.settings.theme_mode);
        let ctx = ui.ctx().clone();
        refresh_app_visuals(&ctx);
        let repaint_ms = if self
            .wecom_config
            .as_ref()
            .is_some_and(|config| config.desktop_gateway)
        {
            33
        } else {
            100
        };
        ctx.request_repaint_after(Duration::from_millis(repaint_ms));
        self.poll_server(&ctx);
        self.poll_api_key_validation(&ctx);
        self.poll_wecom(&ctx);
        self.poll_wecom_history(&ctx);
        self.poll_wecom_timers(&ctx);
        match self.screen {
            Screen::Booting => self.ui_booting(ui),
            Screen::Login => self.ui_login(ui),
            Screen::Chat => self.ui_chat(ui, &ctx),
        }
    }
}

impl Drop for CodexDesktopApp {
    fn drop(&mut self) {
        let _ = self.wecom_tx.send(WeComCommand::Shutdown);
        if let Some(mut child) = self.sleep_inhibitor.take() {
            let _ = child.kill();
            let _ = child.wait();
        }
    }
}

pub(crate) fn wecom_config_path() -> PathBuf {
    config_dir().join("wecom-bridge.json")
}

pub(crate) fn wecom_routes_path_for(
    product: AgentProduct,
    login_method: LoginAuthMethod,
) -> PathBuf {
    product
        .route_store_root(&data_dir())
        .join(login_method.route_state_file_name())
}

pub(crate) fn legacy_wecom_routes_paths(target: &Path) -> Vec<PathBuf> {
    let mut paths = Vec::new();
    for path in [
        data_dir().join("wecom-routes.json"),
        config_dir().join("wecom-routes.json"),
    ] {
        if path != target && !paths.iter().any(|existing| existing == &path) {
            paths.push(path);
        }
    }
    paths
}

pub(crate) fn migrate_legacy_wecom_routes_if_needed(target: &Path) -> Result<()> {
    if target.exists() {
        return Ok(());
    }
    if login_specific_wecom_route_exists(target) {
        return Ok(());
    }
    let mut migrated = WeComRouteStore::default();
    for path in legacy_wecom_routes_paths(target) {
        let Some(store) = fs::read_to_string(path)
            .ok()
            .and_then(|text| serde_json::from_str::<WeComRouteStore>(&text).ok())
        else {
            continue;
        };
        merge_wecom_route_store(&mut migrated, store);
    }
    if migrated.routes.is_empty() {
        return Ok(());
    }
    if let Some(parent) = target.parent() {
        fs::create_dir_all(parent)?;
    }
    fs::write(target, serde_json::to_vec_pretty(&migrated)?)?;
    Ok(())
}

pub(crate) fn login_specific_wecom_route_exists(target: &Path) -> bool {
    [LoginAuthMethod::ApiKey, LoginAuthMethod::ChatGpt]
        .iter()
        .map(|method| wecom_routes_path_for(AgentProduct::Codex, *method))
        .any(|path| path != target && path.exists())
}

pub(crate) fn merge_wecom_route_store(target: &mut WeComRouteStore, source: WeComRouteStore) {
    for (key, mut source_route) in source.routes {
        let route = target.routes.entry(key).or_default();
        if route.active_thread_id.is_none() {
            route.active_thread_id = source_route.active_thread_id.take();
        }
        let mut seen = route
            .tasks
            .iter()
            .map(|task| task.thread_id.clone())
            .collect::<HashSet<_>>();
        for task in source_route.tasks {
            if seen.insert(task.thread_id.clone()) {
                route.tasks.push(task);
            }
        }
        route.tasks.sort_by(|a, b| b.updated_at.cmp(&a.updated_at));
    }
}

pub(crate) fn load_wecom_bridge_config() -> Result<WeComBridgeConfig> {
    let text = fs::read_to_string(wecom_config_path())?;
    let mut config = serde_json::from_str::<WeComBridgeConfig>(&text)?;
    config.bot_id = config.bot_id.trim().to_string();
    config.secret = config.secret.trim().to_string();
    config.remote_approval = config.remote_approval.trim().to_string();
    if config.remote_approval.is_empty() {
        config.remote_approval = "deny".to_string();
    }
    if config.stream_interval_ms == 0 || config.stream_interval_ms == 900 {
        config.stream_interval_ms = DEFAULT_WECOM_STREAM_INTERVAL_MS;
    }
    config.stream_interval_ms = config.stream_interval_ms.max(MIN_WECOM_STREAM_INTERVAL_MS);
    config.allow_users = config
        .allow_users
        .into_iter()
        .map(|item| item.trim().to_string())
        .filter(|item| !item.is_empty())
        .collect();
    config.allow_chats = config
        .allow_chats
        .into_iter()
        .map(|item| item.trim().to_string())
        .filter(|item| !item.is_empty())
        .collect();
    Ok(config)
}

pub(crate) fn write_wecom_bridge_binding(settings: &Settings, bot_id: &str, secret: &str) -> Result<()> {
    fs::create_dir_all(config_dir())?;
    let path = wecom_config_path();
    let mut value = fs::read_to_string(&path)
        .ok()
        .and_then(|text| serde_json::from_str::<Value>(&text).ok())
        .filter(Value::is_object)
        .unwrap_or_else(|| json!({}));
    let object = value
        .as_object_mut()
        .ok_or_else(|| anyhow!("企业微信配置格式不是 JSON 对象"))?;

    object.insert(
        "bot_id".to_string(),
        Value::String(bot_id.trim().to_string()),
    );
    object.insert(
        "secret".to_string(),
        Value::String(secret.trim().to_string()),
    );
    object.insert("cwd".to_string(), Value::String(cleaned_cwd(&settings.cwd)));
    object.insert("model".to_string(), Value::String(settings.model.clone()));
    object.insert(
        "reasoning_effort".to_string(),
        Value::String(settings.reasoning_effort.as_protocol().to_string()),
    );
    object.insert(
        "service_tier".to_string(),
        Value::String(settings.service_tier.as_config().to_string()),
    );
    object.insert(
        "approval_policy".to_string(),
        Value::String(settings.approval_policy.as_protocol().to_string()),
    );
    object.insert(
        "sandbox".to_string(),
        Value::String(settings.sandbox_mode.as_protocol().to_string()),
    );
    object.insert(
        "api_base_url".to_string(),
        Value::String(normalize_api_base_url(&settings.api_base_url)),
    );
    object.insert(
        "login_method".to_string(),
        Value::String(
            match settings.login_method {
                LoginAuthMethod::ApiKey => "apiKey",
                LoginAuthMethod::ChatGpt => "chatGpt",
            }
            .to_string(),
        ),
    );
    object.insert("desktop_gateway".to_string(), Value::Bool(false));

    if !object.get("allow_users").is_some_and(Value::is_array) {
        object.insert("allow_users".to_string(), json!([]));
    }
    if !object.get("allow_chats").is_some_and(Value::is_array) {
        object.insert("allow_chats".to_string(), json!([]));
    }
    if object
        .get("remote_approval")
        .and_then(Value::as_str)
        .is_none_or(|value| value.trim().is_empty())
    {
        object.insert(
            "remote_approval".to_string(),
            Value::String("accept".to_string()),
        );
    }
    if object
        .get("stream_interval_ms")
        .and_then(Value::as_u64)
        .is_none_or(|value| value < MIN_WECOM_STREAM_INTERVAL_MS)
    {
        object.insert(
            "stream_interval_ms".to_string(),
            Value::from(DEFAULT_WECOM_STREAM_INTERVAL_MS),
        );
    }
    if settings.login_method == LoginAuthMethod::ChatGpt
        || !object.get("openai_api_key").is_some_and(Value::is_string)
    {
        object.insert("openai_api_key".to_string(), Value::String(String::new()));
    }

    fs::write(&path, serde_json::to_vec_pretty(&value)?)?;
    #[cfg(unix)]
    fs::set_permissions(&path, fs::Permissions::from_mode(0o600))?;
    Ok(())
}

pub(crate) fn restart_wecom_bridge_service() -> Result<()> {
    run_systemctl_user(&["daemon-reload"])?;
    run_systemctl_user(&["enable", "--now", "codex-desktop-wecom.service"])?;
    run_systemctl_user(&["restart", "codex-desktop-wecom.service"])?;
    Ok(())
}

pub(crate) fn check_wecom_bridge_health(language: Language) -> Result<String> {
    let active = Command::new("systemctl")
        .arg("--user")
        .args(["is-active", "codex-desktop-wecom.service"])
        .output()?;
    if !active.status.success() {
        let detail = String::from_utf8_lossy(&active.stdout).trim().to_string();
        return Ok(if detail.is_empty() {
            language.tr("wecom_service_inactive").to_string()
        } else {
            format!("{} ({detail})", language.tr("wecom_service_inactive"))
        });
    }

    let logs = Command::new("journalctl")
        .arg("--user")
        .args([
            "-u",
            "codex-desktop-wecom.service",
            "-n",
            "80",
            "--no-pager",
        ])
        .output()?;
    let logs = String::from_utf8_lossy(&logs.stdout);
    let mut saw_connected = false;
    for line in logs.lines().rev() {
        let lower = line.to_ascii_lowercase();
        if line.contains("[wecom] authenticated") {
            return Ok(language.tr("wecom_bridge_verified").to_string());
        }
        if lower.contains("authentication failed") || line.contains("企业微信认证失败") {
            return Ok(language.tr("wecom_auth_failed").to_string());
        }
        if lower.contains("401 unauthorized") {
            return Ok(language.tr("wecom_model_auth_failed").to_string());
        }
        if line.contains("[wecom] connected") {
            saw_connected = true;
        }
        if line.contains("[wecom]")
            && (lower.contains("failed") || line.contains("失败") || line.contains("错误"))
        {
            return Ok(format!("桥接失败：{line}"));
        }
    }

    if saw_connected {
        Ok(language.tr("wecom_bridge_pending").to_string())
    } else {
        Ok(language.tr("wecom_restart_ok").to_string())
    }
}

pub(crate) fn run_systemctl_user(args: &[&str]) -> Result<()> {
    let status = Command::new("systemctl")
        .arg("--user")
        .args(args)
        .status()?;
    if status.success() {
        Ok(())
    } else {
        Err(anyhow!(
            "systemctl --user {} 退出状态 {}",
            args.join(" "),
            status
        ))
    }
}

pub(crate) fn start_wecom_gateway(
    config: WeComBridgeConfig,
    event_tx: Sender<WeComEvent>,
    command_rx: Receiver<WeComCommand>,
) {
    thread::spawn(move || {
        let runtime = tokio::runtime::Builder::new_multi_thread()
            .enable_all()
            .thread_name("codex-desktop-wecom")
            .build();
        match runtime {
            Ok(runtime) => runtime.block_on(run_wecom_gateway(config, event_tx, command_rx)),
            Err(err) => {
                let _ = event_tx.send(WeComEvent::Error(format!("无法启动企业微信运行时：{err}")));
            }
        }
    });
}
