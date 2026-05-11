impl CodexDesktopApp {
fn ui_settings_general(&mut self, ui: &mut Ui, language: Language) {
        settings_group(ui, language.tr("settings_general"), |ui| {
            settings_row(
                ui,
                language.tr("language"),
                language.tr("settings_language_desc"),
                |ui| {
                    let mut locale = self.settings.locale_override;
                    ComboBox::from_id_salt("settings_general_language")
                        .width(190.0)
                        .selected_text(locale.label(language))
                        .show_ui(ui, |ui| {
                            for option in
                                [LocaleOverride::Auto, LocaleOverride::Zh, LocaleOverride::En]
                            {
                                ui.selectable_value(&mut locale, option, option.label(language))
                                    .on_hover_text(option.vscode_value());
                            }
                        });
                    if locale != self.settings.locale_override {
                        self.settings.locale_override = locale;
                        self.settings.language = locale.resolved_language();
                        let _ = save_settings(&self.settings);
                    }
                },
            );
            settings_row_separator(ui);
            settings_row(
                ui,
                language.tr("require_ctrl_enter_long_text"),
                language.tr("require_ctrl_enter_long_text_desc"),
                |ui| {
                    let mut require_ctrl_enter = self.settings.composer_enter_behavior
                        == ComposerEnterBehavior::CmdIfMultiline;
                    if settings_toggle(ui, &mut require_ctrl_enter).changed() {
                        self.settings.composer_enter_behavior = if require_ctrl_enter {
                            ComposerEnterBehavior::CmdIfMultiline
                        } else {
                            ComposerEnterBehavior::Enter
                        };
                        let _ = save_settings(&self.settings);
                    }
                },
            );
            settings_row_separator(ui);
            settings_row(ui, language.tr("speed"), language.tr("speed_desc"), |ui| {
                ComboBox::from_id_salt("settings_general_service_tier")
                    .width(190.0)
                    .selected_text(self.settings.service_tier.label(language))
                    .show_ui(ui, |ui| {
                        for tier in [ServiceTier::Standard, ServiceTier::Fast] {
                            if ui
                                .selectable_value(
                                    &mut self.settings.service_tier,
                                    tier,
                                    tier.label(language),
                                )
                                .on_hover_text(tier.description(language))
                                .clicked()
                            {
                                let _ = save_settings(&self.settings);
                            }
                        }
                    });
            });
            settings_row_separator(ui);
            settings_row(
                ui,
                language.tr("follow_up_behavior"),
                language.tr("follow_up_desc"),
                |ui| {
                    ui.horizontal(|ui| {
                        if settings_segment_button(
                            ui,
                            self.settings.follow_up_mode == FollowUpMode::Queue,
                            FollowUpMode::Queue.label(language),
                        )
                        .clicked()
                        {
                            self.settings.follow_up_mode = FollowUpMode::Queue;
                            let _ = save_settings(&self.settings);
                        }
                        if settings_segment_button(
                            ui,
                            self.settings.follow_up_mode == FollowUpMode::Steer,
                            language.tr("guide"),
                        )
                        .clicked()
                        {
                            self.settings.follow_up_mode = FollowUpMode::Steer;
                            let _ = save_settings(&self.settings);
                        }
                    });
                },
            );
            settings_row_separator(ui);
            settings_row(
                ui,
                language.tr("code_review"),
                language.tr("review_delivery_desc"),
                |ui| {
                    ui.horizontal(|ui| {
                        for (delivery, label) in [
                            (ReviewDeliveryMode::Inline, language.tr("inline_view")),
                            (ReviewDeliveryMode::Detached, language.tr("split_view")),
                        ] {
                            if settings_segment_button(
                                ui,
                                self.settings.review_delivery == delivery,
                                label,
                            )
                            .clicked()
                            {
                                self.settings.review_delivery = delivery;
                                let _ = save_settings(&self.settings);
                            }
                        }
                    });
                },
            );
        });
    }

    fn ui_settings_configuration(
        &mut self,
        ui: &mut Ui,
        language: Language,
        close_requested: &mut bool,
    ) {
        ui.horizontal_wrapped(|ui| {
            ui.label(RichText::new(language.tr("config_policy_sandbox")).color(text_muted()));
            if quiet_button(ui, language.tr("learn_more")).clicked() {
                open_external_url("https://developers.openai.com/codex/");
            }
        });
        ui.add_space(20.0);
        ui.label(
            RichText::new(language.tr("custom_config_toml"))
                .size(14.0)
                .strong()
                .color(text_primary()),
        );
        ui.add_space(8.0);
        settings_group(ui, "", |ui| {
            settings_row(ui, "config.toml", language.tr("config_toml_desc"), |ui| {
                if secondary_button(ui, language.tr("open_config_toml"), Vec2::new(158.0, 32.0))
                    .clicked()
                {
                    self.open_current_config_toml();
                }
            });
            ui.add_space(3.0);
            ui.label(
                RichText::new(language.tr("config_restart_hint"))
                    .size(12.0)
                    .color(text_muted()),
            );
            settings_row_separator(ui);
            settings_row(
                ui,
                language.tr("open_source_license"),
                language.tr("third_party_notice"),
                |ui| {
                    if secondary_button(ui, language.tr("view"), Vec2::new(82.0, 32.0)).clicked() {
                        self.open_source_licenses();
                    }
                },
            );
            if let Some(summary) = &self.config_summary {
                ui.add_space(8.0);
                ui.label(RichText::new(summary).size(12.0).color(text_muted()));
            }
        });

        settings_group(ui, language.tr("model_and_workspace"), |ui| {
            let model_choices =
                visible_model_choices(&self.model_choices, self.settings.login_method);
            settings_row(ui, language.tr("model"), "", |ui| {
                ComboBox::from_id_salt("settings_config_model")
                    .width(190.0)
                    .selected_text(&self.settings.model)
                    .show_ui(ui, |ui| {
                        for model in &model_choices {
                            if ui
                                .selectable_value(&mut self.settings.model, model.clone(), model)
                                .clicked()
                            {
                                let _ = save_settings(&self.settings);
                            }
                        }
                    });
            });
            settings_row_separator(ui);
            settings_row(ui, language.tr("reasoning_effort"), "", |ui| {
                ComboBox::from_id_salt("settings_config_reasoning")
                    .width(190.0)
                    .selected_text(self.settings.reasoning_effort.label(language))
                    .show_ui(ui, |ui| {
                        for effort in [
                            ReasoningEffort::Low,
                            ReasoningEffort::Medium,
                            ReasoningEffort::High,
                            ReasoningEffort::XHigh,
                        ] {
                            if ui
                                .selectable_value(
                                    &mut self.settings.reasoning_effort,
                                    effort,
                                    effort.label(language),
                                )
                                .clicked()
                            {
                                let _ = save_settings(&self.settings);
                            }
                        }
                    });
            });
            if self.settings.login_method == LoginAuthMethod::ApiKey {
                settings_row_separator(ui);
                ui.label(RichText::new(language.tr("api_base_url")).strong());
                ui.label(RichText::new(language.tr("api_base_url_hint")).color(text_muted()));
                let endpoint_response = ui.add_sized(
                    Vec2::new(ui.available_width(), 34.0),
                    app_text_edit(
                        TextEdit::singleline(&mut self.settings.api_base_url)
                            .hint_text(DEFAULT_API_BASE_URL),
                    ),
                );
                if endpoint_response.changed() {
                    let _ = save_settings(&self.settings);
                }
                if endpoint_response.lost_focus() {
                    self.settings.api_base_url =
                        normalize_api_base_url(&self.settings.api_base_url);
                    let _ = save_settings(&self.settings);
                    self.restart_app_server_if_endpoint_changed();
                }
            }
            settings_row_separator(ui);
            settings_row(ui, language.tr("collaboration"), "", |ui| {
                ComboBox::from_id_salt("settings_config_collaboration")
                    .width(210.0)
                    .selected_text(
                        self.settings
                            .collaboration_mode
                            .as_deref()
                            .unwrap_or(language.tr("default_mode")),
                    )
                    .show_ui(ui, |ui| {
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
                    });
            });
            settings_row_separator(ui);
            ui.label(RichText::new(language.tr("workspace")).strong());
            ui.label(RichText::new(language.tr("workspace_desc")).color(text_muted()));
            if ui
                .add_sized(
                    Vec2::new(ui.available_width(), 34.0),
                    app_text_edit(
                        TextEdit::singleline(&mut self.settings.cwd)
                            .hint_text(language.tr("workspace")),
                    ),
                )
                .changed()
            {
                self.file_browser_path = cleaned_cwd(&self.settings.cwd);
                let _ = save_settings(&self.settings);
            }
        });

        settings_group(ui, language.tr("permissions"), |ui| {
            ui.label(RichText::new(language.tr("permission_desc")).color(text_muted()));
            ui.add_space(8.0);
            settings_row(ui, language.tr("approval"), "", |ui| {
                ComboBox::from_id_salt("settings_config_approval")
                    .width(190.0)
                    .selected_text(self.settings.approval_policy.label(language))
                    .show_ui(ui, |ui| {
                        for policy in [
                            ApprovalPolicy::OnRequest,
                            ApprovalPolicy::OnFailure,
                            ApprovalPolicy::Never,
                        ] {
                            if ui
                                .selectable_value(
                                    &mut self.settings.approval_policy,
                                    policy,
                                    policy.label(language),
                                )
                                .clicked()
                            {
                                let _ = save_settings(&self.settings);
                            }
                        }
                    });
            });
            settings_row_separator(ui);
            settings_row(ui, language.tr("sandbox"), "", |ui| {
                ComboBox::from_id_salt("settings_config_sandbox")
                    .width(190.0)
                    .selected_text(self.settings.sandbox_mode.label(language))
                    .show_ui(ui, |ui| {
                        for mode in [
                            SandboxMode::WorkspaceWrite,
                            SandboxMode::ReadOnly,
                            SandboxMode::DangerFullAccess,
                        ] {
                            if ui
                                .selectable_value(
                                    &mut self.settings.sandbox_mode,
                                    mode,
                                    mode.label(language),
                                )
                                .clicked()
                            {
                                let _ = save_settings(&self.settings);
                            }
                        }
                    });
            });
            ui.add_space(8.0);
            if secondary_button(ui, language.tr("full_access"), Vec2::new(136.0, 32.0)).clicked() {
                self.settings.approval_policy = ApprovalPolicy::Never;
                self.settings.sandbox_mode = SandboxMode::DangerFullAccess;
                let _ = save_settings(&self.settings);
            }
        });

        settings_group(ui, language.tr("auth_and_bridge"), |ui| {
            let account = self
                .account_label
                .as_deref()
                .map(|label| {
                    if label == "API key account" {
                        language.tr("api_key_account")
                    } else {
                        label
                    }
                })
                .unwrap_or(language.tr("signed_out"));
            context_row(ui, language.tr("account_status"), account);
            context_row(ui, language.tr("app_server"), &self.server_status);
            context_row(ui, "WeCom", &self.wecom_status);
            ui.horizontal_wrapped(|ui| {
                if secondary_button(ui, language.tr("auth_status"), Vec2::new(124.0, 32.0))
                    .clicked()
                {
                    self.read_auth_status();
                }
                if secondary_button(ui, language.tr("sign_out_account"), Vec2::new(162.0, 32.0))
                    .clicked()
                {
                    self.logout();
                    *close_requested = true;
                }
            });
            if let Some(summary) = &self.auth_status_summary {
                ui.add_space(6.0);
                ui.label(RichText::new(summary).size(12.0).color(text_muted()));
            }
        });

        self.ui_wecom_binding_settings(ui, language);

        settings_group(ui, language.tr("advanced_runtime"), |ui| {
            ui.label(RichText::new(language.tr("cli_executable_hint")).color(text_muted()));
            ui.horizontal(|ui| {
                let edit_response = ui.add_sized(
                    Vec2::new((ui.available_width() - 148.0).max(260.0), 34.0),
                    app_text_edit(
                        TextEdit::singleline(&mut self.settings.cli_executable)
                            .hint_text("CODEX_APP_SERVER_BIN / /path/to/codex"),
                    ),
                );
                let mut apply_runtime = false;
                if edit_response.changed() {
                    let _ = save_settings(&self.settings);
                }
                if edit_response.lost_focus() {
                    self.settings.cli_executable = self.settings.cli_executable.trim().to_string();
                    let _ = save_settings(&self.settings);
                    apply_runtime = true;
                }
                if secondary_button(ui, language.tr("apply_restart"), Vec2::new(132.0, 32.0))
                    .clicked()
                {
                    self.settings.cli_executable = self.settings.cli_executable.trim().to_string();
                    let _ = save_settings(&self.settings);
                    apply_runtime = true;
                }
                if apply_runtime {
                    self.restart_app_server_if_endpoint_changed();
                }
            });
        });
    }

    fn ui_settings_personalization(&mut self, ui: &mut Ui, ctx: &EguiContext, language: Language) {
        settings_group(ui, language.tr("settings_personalization"), |ui| {
            settings_row(
                ui,
                language.tr("personality"),
                language.tr("personality_desc"),
                |ui| {
                    ComboBox::from_id_salt("settings_persona_tone")
                        .width(190.0)
                        .selected_text(self.settings.persona_tone.label(language))
                        .show_ui(ui, |ui| {
                            for tone in [
                                PersonaTone::Friendly,
                                PersonaTone::Concise,
                                PersonaTone::Professional,
                                PersonaTone::Direct,
                            ] {
                                if ui
                                    .selectable_value(
                                        &mut self.settings.persona_tone,
                                        tone,
                                        tone.label(language),
                                    )
                                    .clicked()
                                {
                                    let _ = save_settings(&self.settings);
                                }
                            }
                        });
                },
            );
        });

        ui.add_space(12.0);
        ui.horizontal_wrapped(|ui| {
            ui.label(
                RichText::new(language.tr("custom_instructions"))
                    .size(14.0)
                    .strong()
                    .color(text_primary()),
            );
            ui.label(RichText::new(language.tr("custom_instructions_desc")).color(text_muted()));
            if quiet_button(ui, language.tr("learn_more")).clicked() {
                open_external_url("https://developers.openai.com/codex/");
            }
        });
        ui.add_space(8.0);
        let edit_response = ui.add_sized(
            Vec2::new(ui.available_width(), 210.0),
            app_text_edit(
                TextEdit::multiline(&mut self.settings.custom_instructions)
                    .desired_rows(9)
                    .hint_text(language.tr("custom_instructions_hint")),
            ),
        );
        if edit_response.changed() {
            let _ = save_settings(&self.settings);
        }
        ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
            if secondary_button(ui, language.tr("save"), Vec2::new(76.0, 32.0)).clicked() {
                let _ = save_settings(&self.settings);
            }
        });

        ui.add_space(20.0);
        ui.horizontal_wrapped(|ui| {
            ui.label(
                RichText::new(language.tr("memory_experimental"))
                    .size(14.0)
                    .strong()
                    .color(text_primary()),
            );
            ui.label(RichText::new(language.tr("memory_desc")).color(text_muted()));
            if quiet_button(ui, language.tr("learn_more")).clicked() {
                open_external_url("https://developers.openai.com/codex/");
            }
        });
        ui.add_space(8.0);
        settings_group(ui, "", |ui| {
            settings_row(
                ui,
                language.tr("enable_memory"),
                language.tr("enable_memory_desc"),
                |ui| {
                    if settings_toggle(ui, &mut self.settings.memory_enabled).changed() {
                        let _ = save_settings(&self.settings);
                        self.set_thread_memory(self.settings.memory_enabled);
                    }
                },
            );
            settings_row_separator(ui);
            settings_row(
                ui,
                language.tr("skip_tool_memory"),
                language.tr("skip_tool_memory_desc"),
                |ui| {
                    if settings_toggle(ui, &mut self.settings.memory_skip_tool_chats).changed() {
                        let _ = save_settings(&self.settings);
                    }
                },
            );
            settings_row_separator(ui);
            settings_row(
                ui,
                language.tr("reset_memory"),
                language.tr("reset_memory_desc"),
                |ui| {
                    if danger_button(ui, language.tr("reset_memory"), Vec2::new(78.0, 32.0))
                        .clicked()
                    {
                        self.reset_memory();
                    }
                },
            );
            if let Some(memory) = &self.memory_summary {
                ui.add_space(8.0);
                ui.label(RichText::new(memory).size(12.0).color(text_muted()));
            }
        });

        settings_group(ui, language.tr("interface"), |ui| {
            settings_row(
                ui,
                language.tr("theme"),
                language.tr("interface_desc"),
                |ui| {
                    ComboBox::from_id_salt("settings_personal_theme")
                        .width(190.0)
                        .selected_text(self.settings.theme_mode.label(language))
                        .show_ui(ui, |ui| {
                            for theme_mode in [ThemeMode::Dark, ThemeMode::Light] {
                                if ui
                                    .selectable_value(
                                        &mut self.settings.theme_mode,
                                        theme_mode,
                                        theme_mode.label(language),
                                    )
                                    .clicked()
                                {
                                    set_current_theme(self.settings.theme_mode);
                                    install_style(ctx);
                                    let _ = save_settings(&self.settings);
                                }
                            }
                        });
                },
            );
            settings_row_separator(ui);
            settings_row(ui, language.tr("desktop_notifications"), "", |ui| {
                if settings_toggle(ui, &mut self.settings.desktop_notifications).changed() {
                    let _ = save_settings(&self.settings);
                    if self.settings.desktop_notifications {
                        send_desktop_notification(APP_NAME, "Notifications enabled");
                    }
                    self.interface_summary = Some(if self.settings.desktop_notifications {
                        language.tr("desktop_notifications_enabled")
                    } else {
                        language.tr("desktop_notifications_disabled")
                    }
                    .to_string());
                }
            });
            settings_row_separator(ui);
            settings_row(ui, language.tr("prevent_sleep"), "", |ui| {
                if settings_toggle(ui, &mut self.settings.prevent_sleep).changed() {
                    let _ = save_settings(&self.settings);
                    self.update_sleep_inhibitor();
                }
            });
            settings_row_separator(ui);
            settings_row(
                ui,
                language.tr("open_on_startup"),
                language.tr("open_on_startup_hint"),
                |ui| {
                    if settings_toggle(ui, &mut self.settings.open_on_startup).changed() {
                        let _ = save_settings(&self.settings);
                        self.apply_open_on_startup_setting();
                    }
                },
            );
            settings_row_separator(ui);
            ui.label(RichText::new(language.tr("composer_size")).strong());
            if ui
                .add(
                    egui::Slider::new(&mut self.settings.composer_height, 136.0..=560.0)
                        .show_value(false),
                )
                .changed()
            {
                let _ = save_settings(&self.settings);
            }
            if let Some(summary) = &self.interface_summary {
                ui.add_space(8.0);
                status_banner(ui, summary);
            }
        });
    }

    fn ui_settings_skills(&mut self, ui: &mut Ui, language: Language) {
        let action = skills_settings::render_settings(
            ui,
            language,
            skills_settings::SkillsSettingsState {
                filter: &mut self.skill_filter,
                custom_skill_name: &mut self.custom_skill_name,
                custom_skill_md_path: &mut self.custom_skill_md_path,
                custom_skill_result: self.custom_skill_result.as_deref(),
                skills: &self.skills,
            },
        );
        if action.refresh {
            self.refresh_skills(true);
        }
        if action.open_folder {
            let path =
                isolated_skills_dir_for_product(self.settings.agent_product, self.settings.login_method);
            let _ = fs::create_dir_all(&path);
            open_external_url(&path.display().to_string());
        }
        if action.import_custom {
            self.install_custom_skill_from_md();
        }
        if action.initialize_defaults {
            self.install_default_skills_for_current_auth();
        }
        if let Some((skill, enabled)) = action.set_enabled {
            self.set_skill_enabled(&skill, enabled);
        }
    }

    fn ui_settings_mcp(&mut self, ui: &mut Ui, language: Language) {
        let action = mcp_settings::render_settings(
            ui,
            language,
            mcp_settings::McpSettingsState {
                servers: &self.mcp_servers,
                add_name: &mut self.mcp_add_name,
                add_command: &mut self.mcp_add_command,
                add_args: &mut self.mcp_add_args,
                summary: self.mcp_summary.as_deref(),
                result: &self.mcp_result,
            },
        );
        if action.learn_more {
            open_external_url("https://modelcontextprotocol.io/");
        }
        if action.add_server {
            self.add_mcp_server_to_config();
        }
        if let Some(server) = action.oauth {
            self.start_mcp_oauth(&server);
        }
        if let Some((name, enabled)) = action.set_enabled {
            self.set_mcp_server_enabled(&name, enabled);
        }
        if let Some(name) = action.remove {
            self.remove_mcp_server(&name);
        }
        if action.open_config {
            self.open_current_config_toml();
        }
        if action.reload {
            self.reload_mcp_config();
        }
        if action.refresh {
            self.refresh_capabilities();
        }
    }

    }
