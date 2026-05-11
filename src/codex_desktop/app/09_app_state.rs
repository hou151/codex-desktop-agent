impl CodexDesktopApp {
fn handle_mcp_list(&mut self, result: &Value) {
        let mut servers = 0usize;
        let mut tools = 0usize;
        let mut names = Vec::new();
        let mut server_infos = Vec::new();
        if let Some(data) = result.get("data").and_then(Value::as_array) {
            servers = data.len();
            for server in data {
                let name = server
                    .get("name")
                    .and_then(Value::as_str)
                    .unwrap_or("mcp")
                    .to_string();
                if names.len() < 8 {
                    names.push(name.clone());
                }
                let tool_count = server
                    .get("tools")
                    .and_then(Value::as_object)
                    .map(|tools| tools.len())
                    .unwrap_or(0);
                tools += tool_count;
                let tool_infos = server
                    .get("tools")
                    .and_then(Value::as_object)
                    .map(|tools| {
                        tools
                            .iter()
                            .map(|(key, tool)| {
                                let name = tool
                                    .get("name")
                                    .and_then(Value::as_str)
                                    .unwrap_or(key)
                                    .to_string();
                                McpToolInfo {
                                    title: tool
                                        .get("title")
                                        .and_then(Value::as_str)
                                        .unwrap_or(&name)
                                        .to_string(),
                                    description: tool
                                        .get("description")
                                        .and_then(Value::as_str)
                                        .unwrap_or("")
                                        .to_string(),
                                    name,
                                }
                            })
                            .collect::<Vec<_>>()
                    })
                    .unwrap_or_default();
                let resource_infos = server
                    .get("resources")
                    .and_then(Value::as_array)
                    .map(|resources| {
                        resources
                            .iter()
                            .filter_map(|resource| {
                                let uri = resource.get("uri").and_then(Value::as_str)?;
                                Some(McpResourceInfo {
                                    name: resource
                                        .get("name")
                                        .and_then(Value::as_str)
                                        .or_else(|| resource.get("title").and_then(Value::as_str))
                                        .unwrap_or(uri)
                                        .to_string(),
                                    uri: uri.to_string(),
                                    description: resource
                                        .get("description")
                                        .and_then(Value::as_str)
                                        .unwrap_or("")
                                        .to_string(),
                                    mime_type: resource
                                        .get("mimeType")
                                        .and_then(Value::as_str)
                                        .unwrap_or("")
                                        .to_string(),
                                })
                            })
                            .collect::<Vec<_>>()
                    })
                    .unwrap_or_default();
                let auth_status = server
                    .get("authStatus")
                    .map(display_json_atom)
                    .unwrap_or_else(|| "unknown".to_string());
                let enabled = server
                    .get("enabled")
                    .and_then(Value::as_bool)
                    .unwrap_or(true);
                server_infos.push(McpServerInfo {
                    name,
                    auth_status,
                    enabled,
                    tools: tool_infos,
                    resources: resource_infos,
                });
            }
        }
        self.mcp_servers = server_infos;
        self.mcp_summary = Some(format!(
            "{servers} servers, {tools} tools{}",
            if names.is_empty() {
                String::new()
            } else {
                format!("\n{}", names.join(", "))
            }
        ));
    }

    fn handle_mcp_resource(&mut self, server: String, uri: String, result: &Value) {
        let contents = result
            .get("contents")
            .and_then(Value::as_array)
            .map(|items| {
                items
                    .iter()
                    .map(|item| {
                        item.get("text")
                            .and_then(Value::as_str)
                            .map(str::to_string)
                            .or_else(|| {
                                item.get("blob")
                                    .and_then(Value::as_str)
                                    .map(|blob| format!("[base64 blob {} bytes]", blob.len()))
                            })
                            .unwrap_or_else(|| compact_json(item, 800))
                    })
                    .collect::<Vec<_>>()
                    .join("\n\n")
            })
            .unwrap_or_else(|| compact_json(result, 2000));
        self.mcp_result = format!("{server} · {uri}\n\n{contents}");
    }

    fn handle_mcp_tool_result(&mut self, server: String, tool: String, result: &Value) {
        self.mcp_result = format!("{server} · {tool}\n\n{}", compact_json(result, 3000));
    }

    fn handle_experimental_features(&mut self, result: &Value) {
        let mut features = Vec::new();
        if let Some(data) = result.get("data").and_then(Value::as_array) {
            for feature in data {
                let Some(name) = feature.get("name").and_then(Value::as_str) else {
                    continue;
                };
                features.push(ExperimentalFeatureInfo {
                    name: name.to_string(),
                    display_name: feature
                        .get("displayName")
                        .and_then(Value::as_str)
                        .unwrap_or(name)
                        .to_string(),
                    description: feature
                        .get("description")
                        .and_then(Value::as_str)
                        .unwrap_or("")
                        .to_string(),
                    stage: feature
                        .get("stage")
                        .map(display_json_atom)
                        .unwrap_or_else(|| "unknown".to_string()),
                    enabled: feature
                        .get("enabled")
                        .and_then(Value::as_bool)
                        .unwrap_or(false),
                    default_enabled: feature
                        .get("defaultEnabled")
                        .and_then(Value::as_bool)
                        .unwrap_or(false),
                });
            }
        }
        features.sort_by(|a, b| a.display_name.cmp(&b.display_name));
        self.experimental_features = features;
    }

    fn handle_collaboration_modes(&mut self, result: &Value) {
        let mut modes = Vec::new();
        if let Some(data) = result.get("data").and_then(Value::as_array) {
            for mode in data {
                let Some(name) = mode.get("name").and_then(Value::as_str) else {
                    continue;
                };
                modes.push(CollaborationModeInfo {
                    name: name.to_string(),
                    mode: mode.get("mode").and_then(Value::as_str).map(str::to_string),
                    model: mode
                        .get("model")
                        .and_then(Value::as_str)
                        .map(str::to_string),
                    reasoning_effort: mode
                        .get("reasoning_effort")
                        .and_then(Value::as_str)
                        .and_then(ReasoningEffort::from_protocol),
                });
            }
        }
        modes.sort_by(|a, b| a.name.cmp(&b.name));
        self.collaboration_modes = modes;
    }

    fn handle_git_diff_to_remote(&mut self, result: &Value) {
        let sha = result
            .get("sha")
            .and_then(Value::as_str)
            .unwrap_or("remote");
        let diff = result.get("diff").and_then(Value::as_str).unwrap_or("");
        let body = if diff.trim().is_empty() {
            format!("{sha}\nNo diff returned.")
        } else {
            format!("{sha}\n{diff}")
        };
        if let Some(thread_id) = self.selected_thread_id.clone() {
            self.turn_diffs.insert(thread_id, body);
        } else {
            self.turn_diffs.insert("git".to_string(), body);
        }
        self.show_diff = true;
    }

    fn handle_file_search(&mut self, result: &Value) {
        let files = result
            .get("files")
            .or_else(|| result.get("results"))
            .and_then(Value::as_array);
        let Some(files) = files else {
            return;
        };
        self.file_search_results = files
            .iter()
            .filter_map(FileSearchResult::from_value)
            .take(80)
            .collect();
    }

    fn install_plugin(&mut self, plugin: &PluginInfo) {
        self.send_request(
            "plugin/install",
            Some(json!({
                "marketplacePath": plugin.marketplace_path.clone(),
                "remoteMarketplaceName": if plugin.marketplace_path.is_none() {
                    Some(plugin.marketplace_name.clone())
                } else {
                    None
                },
                "pluginName": plugin.name.clone()
            })),
            PendingRequest::PluginInstall {
                plugin_name: plugin.name.clone(),
            },
        );
    }

    fn add_marketplace(&mut self) {
        let source = self.marketplace_source.trim().to_string();
        if source.is_empty() {
            return;
        }
        let ref_name = self.marketplace_ref.trim();
        self.send_request(
            "marketplace/add",
            Some(json!({
                "source": source.clone(),
                "refName": if ref_name.is_empty() {
                    None
                } else {
                    Some(ref_name.to_string())
                },
                "sparsePaths": null
            })),
            PendingRequest::MarketplaceAdd { source },
        );
    }

    fn remove_marketplace(&mut self) {
        let name = self.marketplace_name.trim().to_string();
        if name.is_empty() {
            return;
        }
        self.send_request(
            "marketplace/remove",
            Some(json!({ "marketplaceName": name.clone() })),
            PendingRequest::MarketplaceRemove { name },
        );
    }

    fn upgrade_marketplace(&mut self) {
        let name = self.marketplace_name.trim().to_string();
        let name_value = (!name.is_empty()).then_some(name.clone());
        self.send_request(
            "marketplace/upgrade",
            Some(json!({ "marketplaceName": name_value.clone() })),
            PendingRequest::MarketplaceUpgrade { name: name_value },
        );
    }

    fn read_plugin(&mut self, plugin: &PluginInfo) {
        self.send_request(
            "plugin/read",
            Some(json!({
                "marketplacePath": plugin.marketplace_path.clone(),
                "remoteMarketplaceName": if plugin.marketplace_path.is_none() {
                    Some(plugin.marketplace_name.clone())
                } else {
                    None
                },
                "pluginName": plugin.name.clone()
            })),
            PendingRequest::PluginRead {
                plugin_name: plugin.name.clone(),
            },
        );
    }

    fn uninstall_plugin(&mut self, plugin: &PluginInfo) {
        self.send_request(
            "plugin/uninstall",
            Some(json!({ "pluginId": plugin.id.clone() })),
            PendingRequest::PluginUninstall {
                plugin_id: plugin.id.clone(),
            },
        );
    }

    fn set_skill_enabled(&mut self, skill: &SkillInfo, enabled: bool) {
        for existing in &mut self.skills {
            if existing.name == skill.name {
                existing.enabled = enabled;
            }
        }
        self.send_request(
            "skills/config/write",
            Some(json!({
                "name": skill.name.clone(),
                "enabled": enabled
            })),
            PendingRequest::SkillSet {
                name: skill.name.clone(),
                enabled,
            },
        );
    }

    fn disable_default_skills_once(&mut self) {
        let codex_home =
            isolated_agent_home_for(self.settings.agent_product, self.settings.login_method);
        if skills_settings::default_skills_disable_already_applied(&codex_home) {
            return;
        }
        let skills_to_disable = self
            .skills
            .iter()
            .filter(|skill| skill.enabled)
            .cloned()
            .collect::<Vec<_>>();
        let _ = skills_settings::mark_default_skills_disable_applied(&codex_home);
        if skills_to_disable.is_empty() {
            return;
        }
        for skill in skills_to_disable {
            self.set_skill_enabled(&skill, false);
        }
        self.skills_summary = Some(match self.settings.language {
            Language::Zh => "Skills 默认已全部关闭。".to_string(),
            Language::En => "Skills are disabled by default.".to_string(),
        });
    }

    fn install_default_skills_for_current_auth(&mut self) {
        let codex_home = isolated_agent_home_for(self.settings.agent_product, self.settings.login_method);
        match skills_settings::install_bundled_default_skills(&codex_home) {
            Ok(count) => {
                let _ = fs::remove_file(skills_settings::default_skills_disabled_marker(&codex_home));
                self.custom_skill_result = Some(match self.settings.language {
                    Language::Zh => format!("默认 Skills 已就绪：新增 {count} 个，默认关闭。"),
                    Language::En => format!(
                        "Default skills are ready: {count} newly installed, disabled by default."
                    ),
                });
                self.refresh_skills(true);
            }
            Err(err) => {
                self.custom_skill_result = Some(match self.settings.language {
                    Language::Zh => format!("初始化默认 Skills 失败：{err}"),
                    Language::En => format!("Could not initialize default skills: {err}"),
                });
            }
        }
    }

    fn install_custom_skill_from_md(&mut self) {
        let codex_home = isolated_agent_home_for(self.settings.agent_product, self.settings.login_method);
        match skills_settings::import_custom_skill_from_md_file(
            &self.custom_skill_md_path,
            &self.custom_skill_name,
            Path::new(&self.settings.cwd),
            &codex_home,
        ) {
            Ok(skill) => {
                self.custom_skill_result = Some(match self.settings.language {
                    Language::Zh => format!("已导入 Skill：{}，默认关闭。", skill.name),
                    Language::En => format!("Imported skill: {}, disabled by default.", skill.name),
                });
                self.send_request(
                    "skills/config/write",
                    Some(json!({
                        "name": skill.name.clone(),
                        "enabled": false
                    })),
                    PendingRequest::SkillSet {
                        name: skill.name,
                        enabled: false,
                    },
                );
                self.refresh_skills(true);
            }
            Err(err) => {
                self.custom_skill_result = Some(match self.settings.language {
                    Language::Zh => format!("导入 Skill 失败：{err}"),
                    Language::En => format!("Could not import skill: {err}"),
                });
            }
        }
    }

    fn start_mcp_oauth(&mut self, server: &McpServerInfo) {
        self.send_request(
            "mcpServer/oauth/login",
            Some(json!({
                "name": server.name.clone(),
                "scopes": null,
                "timeoutSecs": 180
            })),
            PendingRequest::McpOauth {
                name: server.name.clone(),
            },
        );
    }

    fn read_mcp_resource(&mut self, server: &str, uri: &str) {
        self.send_request(
            "mcpServer/resource/read",
            Some(json!({
                "threadId": self.selected_thread_id.clone(),
                "server": server,
                "uri": uri
            })),
            PendingRequest::McpResourceRead {
                server: server.to_string(),
                uri: uri.to_string(),
            },
        );
    }

    fn call_mcp_tool(&mut self, server: &str, tool: &str) {
        let Some(thread_id) = self.selected_thread_id.clone() else {
            self.mcp_result = "Select a thread before calling an MCP tool.".to_string();
            return;
        };
        let arguments = match serde_json::from_str::<Value>(self.mcp_tool_args.trim()) {
            Ok(value) => value,
            Err(_) => {
                self.mcp_result = self.settings.language.tr("invalid_json").to_string();
                return;
            }
        };
        self.send_request(
            "mcpServer/tool/call",
            Some(json!({
                "threadId": thread_id,
                "server": server,
                "tool": tool,
                "arguments": arguments,
                "_meta": null
            })),
            PendingRequest::McpToolCall {
                server: server.to_string(),
                tool: tool.to_string(),
            },
        );
    }

    fn reload_mcp_config(&mut self) {
        self.send_request("config/mcpServer/reload", None, PendingRequest::McpReload);
    }

    fn set_mcp_server_enabled(&mut self, name: &str, enabled: bool) {
        self.send_request(
            "config/value/write",
            Some(json!({
                "keyPath": format!("mcp_servers.{name}.enabled"),
                "value": enabled,
                "mergeStrategy": "upsert",
                "filePath": null,
                "expectedVersion": null,
                "reloadUserConfig": true
            })),
            PendingRequest::McpConfigWrite {
                name: name.to_string(),
            },
        );
    }

    fn remove_mcp_server(&mut self, name: &str) {
        self.send_request(
            "config/batchWrite",
            Some(json!({
                "edits": [
                    {
                        "keyPath": format!("mcp_servers.{name}"),
                        "value": null,
                        "mergeStrategy": "replace"
                    }
                ],
                "filePath": null,
                "expectedVersion": null,
                "reloadUserConfig": true
            })),
            PendingRequest::McpConfigWrite {
                name: name.to_string(),
            },
        );
    }

    fn set_hook_enabled(&mut self, key: &str, enabled: bool) {
        self.write_hook_state(key, Some(enabled), None);
    }

    fn trust_hook(&mut self, key: &str, trusted_hash: &str) {
        self.write_hook_state(key, None, Some(trusted_hash.to_string()));
    }

    fn write_hook_state(&mut self, key: &str, enabled: Option<bool>, trusted_hash: Option<String>) {
        let mut state = serde_json::Map::new();
        if let Some(enabled) = enabled {
            state.insert("enabled".to_string(), Value::Bool(enabled));
        }
        if let Some(trusted_hash) = trusted_hash {
            state.insert("trusted_hash".to_string(), Value::String(trusted_hash));
        }
        if state.is_empty() {
            return;
        }
        let mut hook_state = serde_json::Map::new();
        hook_state.insert(key.to_string(), Value::Object(state));
        self.send_request(
            "config/batchWrite",
            Some(json!({
                "edits": [
                    {
                        "keyPath": "hooks.state",
                        "value": Value::Object(hook_state),
                        "mergeStrategy": "upsert"
                    }
                ],
                "filePath": null,
                "expectedVersion": null,
                "reloadUserConfig": true
            })),
            PendingRequest::HookConfigWrite {
                key: key.to_string(),
            },
        );
    }

    fn set_experimental_feature(&mut self, feature: &ExperimentalFeatureInfo, enabled: bool) {
        let mut enablement = serde_json::Map::new();
        enablement.insert(feature.name.clone(), Value::Bool(enabled));
        self.send_request(
            "experimentalFeature/enablement/set",
            Some(Value::Object({
                let mut params = serde_json::Map::new();
                params.insert("enablement".to_string(), Value::Object(enablement));
                params
            })),
            PendingRequest::ExperimentalFeatureSet {
                name: feature.name.clone(),
                enabled,
            },
        );
    }

    fn reset_memory(&mut self) {
        self.send_request("memory/reset", None, PendingRequest::MemoryReset);
    }

    fn set_thread_memory_for(&mut self, thread_id: &str, enabled: bool) {
        self.send_request(
            "thread/memoryMode/set",
            Some(json!({
                "threadId": thread_id,
                "mode": if enabled { "enabled" } else { "disabled" }
            })),
            PendingRequest::ThreadMemoryMode {
                thread_id: thread_id.to_string(),
                enabled,
            },
        );
    }

    fn set_thread_memory(&mut self, enabled: bool) {
        let Some(thread_id) = self.selected_thread_id.clone() else {
            return;
        };
        self.set_thread_memory_for(&thread_id, enabled);
    }

    fn handle_usage_credit_action(&mut self, action: usage_settings::UsageCreditAction) {
        let status_key = match action {
            usage_settings::UsageCreditAction::BuyCredits => "usage_buy_opened",
            usage_settings::UsageCreditAction::ConfigureAutoRecharge => "usage_setup_opened",
        };
        self.usage_action_summary = Some(self.settings.language.tr(status_key).to_string());
        open_external_url("https://chatgpt.com/#settings/Subscription");
        self.send_add_credits_nudge(action.credit_type());
    }

    fn apply_open_on_startup_setting(&mut self) {
        let enabled = self.settings.open_on_startup;
        match set_open_on_startup(enabled) {
            Ok(path) => {
                let key = if enabled {
                    "open_on_startup_enabled"
                } else {
                    "open_on_startup_disabled"
                };
                self.interface_summary = Some(format!(
                    "{} {}",
                    self.settings.language.tr(key),
                    compact_path(&path.display().to_string())
                ));
            }
            Err(err) => {
                self.settings.open_on_startup = !enabled;
                let _ = save_settings(&self.settings);
                self.interface_summary = Some(format!(
                    "{}：{err}",
                    self.settings.language.tr("open_on_startup_failed")
                ));
            }
        }
    }

    fn custom_instructions_payload(&self) -> Option<String> {
        let mut sections = vec![self.settings.persona_tone.instruction().to_string()];
        let custom = self.settings.custom_instructions.trim();
        if !custom.is_empty() {
            sections.push(custom.to_string());
        }
        if self.settings.memory_enabled && self.settings.memory_skip_tool_chats {
            sections.push(
                "Do not create persistent memories from conversations that use MCP tools or web search."
                    .to_string(),
            );
        }
        Some(sections.join("\n\n")).filter(|text| !text.trim().is_empty())
    }

    fn open_current_config_toml(&mut self) {
        match ensure_agent_config_toml(self.settings.agent_product, self.settings.login_method) {
            Ok(path) => open_external_url(&path.display().to_string()),
            Err(err) => self.config_summary = Some(format!("config.toml: {err}")),
        }
    }

    fn open_source_licenses(&mut self) {
        let candidates = [
            app_relative_path(&["..", "share", "doc", "codex-desktop", "copyright"]),
            Some(PathBuf::from("packaging/copyright")),
        ];
        if let Some(path) = candidates.iter().flatten().find(|path| path.exists()) {
            open_external_url(&path.display().to_string());
        } else {
            self.config_summary = Some("license file not found".to_string());
        }
    }

    fn add_mcp_server_to_config(&mut self) {
        let name = sanitize_config_table_name(&self.mcp_add_name);
        let command = self.mcp_add_command.trim();
        if name.is_empty() || command.is_empty() {
            self.mcp_summary = Some("请输入服务器名称和启动命令。".to_string());
            return;
        }
        let path = match ensure_agent_config_toml(self.settings.agent_product, self.settings.login_method) {
            Ok(path) => path,
            Err(err) => {
                self.mcp_summary = Some(format!("config.toml: {err}"));
                return;
            }
        };
        let existing = fs::read_to_string(&path).unwrap_or_default();
        let header = format!("[mcp_servers.{name}]");
        if existing.contains(&header) {
            self.mcp_summary = Some(format!("{name}: MCP 服务器已存在。"));
            return;
        }
        let args = split_mcp_args(&self.mcp_add_args);
        let args_line = args
            .iter()
            .map(|arg| toml_string(arg))
            .collect::<Vec<_>>()
            .join(", ");
        let block = format!(
            "\n{header}\ncommand = {}\nargs = [{}]\n",
            toml_string(command),
            args_line
        );
        match fs::OpenOptions::new().append(true).open(&path) {
            Ok(mut file) => {
                if let Err(err) = file.write_all(block.as_bytes()) {
                    self.mcp_summary = Some(format!("写入 MCP 配置失败：{err}"));
                    return;
                }
                self.mcp_add_name.clear();
                self.mcp_add_command.clear();
                self.mcp_add_args.clear();
                self.mcp_summary = Some(format!("{name}: MCP 服务器已写入 config.toml。"));
                self.reload_mcp_config();
            }
            Err(err) => self.mcp_summary = Some(format!("打开 config.toml 失败：{err}")),
        }
    }

    }
