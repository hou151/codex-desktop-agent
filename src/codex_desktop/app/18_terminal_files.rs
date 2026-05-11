impl CodexDesktopApp {
fn ui_diagnostics(&mut self, ctx: &EguiContext) {
        if !self.show_diagnostics {
            return;
        }
        let language = self.settings.language;
        egui::Window::new(language.tr("capability_center"))
            .resizable(true)
            .default_width(720.0)
            .default_height(520.0)
            .show(ctx, |ui| {
                ui.horizontal(|ui| {
                    if quiet_button(ui, language.tr("refresh")).clicked() {
                        self.refresh_capabilities();
                    }
                    if quiet_button(ui, language.tr("cancel")).clicked() {
                        self.show_diagnostics = false;
                    }
                });
                ui.add_space(8.0);
                diagnostics_section(ui, language.tr("model"), &self.model_choices.join(", "));
                diagnostics_section(
                    ui,
                    language.tr("rate_limits"),
                    self.rate_limits_summary.as_deref().unwrap_or("unknown"),
                );
                diagnostics_section(
                    ui,
                    language.tr("skills"),
                    self.skills_summary.as_deref().unwrap_or("unknown"),
                );
                diagnostics_section(
                    ui,
                    language.tr("apps"),
                    self.apps_summary.as_deref().unwrap_or("unknown"),
                );
                diagnostics_section(
                    ui,
                    language.tr("plugins"),
                    self.plugins_summary.as_deref().unwrap_or("unknown"),
                );
                diagnostics_section(
                    ui,
                    language.tr("mcp"),
                    self.mcp_summary.as_deref().unwrap_or("unknown"),
                );
                diagnostics_section(
                    ui,
                    language.tr("config"),
                    self.config_summary.as_deref().unwrap_or("unknown"),
                );
                ui.horizontal(|ui| {
                    ui.label(RichText::new(language.tr("desktop_notifications")).strong());
                    let notify_label = if self.settings.desktop_notifications {
                        language.tr("enabled")
                    } else {
                        language.tr("disabled")
                    };
                    if quiet_button(ui, notify_label).clicked() {
                        self.toggle_desktop_notifications();
                    }
                    ui.label(RichText::new(language.tr("prevent_sleep")).strong());
                    let sleep_label = if self.settings.prevent_sleep {
                        language.tr("enabled")
                    } else {
                        language.tr("disabled")
                    };
                    if quiet_button(ui, sleep_label).clicked() {
                        self.toggle_prevent_sleep();
                    }
                });
                ui.horizontal(|ui| {
                    ui.label(RichText::new(language.tr("enter_behavior")).strong());
                    ComboBox::from_id_salt("composer_enter_behavior")
                        .selected_text(self.settings.composer_enter_behavior.label(language))
                        .show_ui(ui, |ui| {
                            for behavior in [
                                ComposerEnterBehavior::Enter,
                                ComposerEnterBehavior::CmdIfMultiline,
                            ] {
                                if ui
                                    .selectable_value(
                                        &mut self.settings.composer_enter_behavior,
                                        behavior,
                                        behavior.label(language),
                                    )
                                    .clicked()
                                {
                                    let _ = save_settings(&self.settings);
                                }
                            }
                        });
                });
                ui.separator();
                ui.label(RichText::new(language.tr("write_config")).strong());
                ui.horizontal(|ui| {
                    ui.add_sized(
                        Vec2::new((ui.available_width() * 0.38).max(180.0), 32.0),
                        app_text_edit(
                            TextEdit::singleline(&mut self.config_key_path)
                                .hint_text(language.tr("config_key")),
                        ),
                    );
                    ui.add_sized(
                        Vec2::new((ui.available_width() - 120.0).max(220.0), 32.0),
                        app_text_edit(
                            TextEdit::singleline(&mut self.config_value_json)
                                .hint_text(language.tr("config_value_json")),
                        ),
                    );
                    if quiet_button(ui, language.tr("write_config")).clicked() {
                        self.write_config_value();
                    }
                });
                ui.horizontal_wrapped(|ui| {
                    if quiet_button(ui, language.tr("batch_config")).clicked() {
                        self.write_current_config_batch();
                    }
                    if quiet_button(ui, language.tr("config_requirements")).clicked() {
                        self.read_config_requirements();
                    }
                    if quiet_button(ui, language.tr("auth_status")).clicked() {
                        self.read_auth_status();
                    }
                    if quiet_button(ui, language.tr("conversation_summary")).clicked() {
                        self.read_conversation_summary();
                    }
                    if quiet_button(ui, language.tr("loaded_threads")).clicked() {
                        self.list_loaded_threads();
                    }
                    if quiet_button(ui, language.tr("turns")).clicked() {
                        self.list_thread_turns();
                    }
                    if quiet_button(ui, language.tr("add_credits_email")).clicked() {
                        self.send_add_credits_nudge("credits");
                    }
                    if quiet_button(ui, language.tr("usage_limit_email")).clicked() {
                        self.send_add_credits_nudge("usage_limit");
                    }
                });
                diagnostics_section(
                    ui,
                    language.tr("config_requirements"),
                    self.config_requirements_summary
                        .as_deref()
                        .unwrap_or("unknown"),
                );
                diagnostics_section(
                    ui,
                    language.tr("auth_status"),
                    self.auth_status_summary.as_deref().unwrap_or("unknown"),
                );
                diagnostics_section(
                    ui,
                    language.tr("conversation_summary"),
                    self.conversation_summary.as_deref().unwrap_or("unknown"),
                );
                diagnostics_section(
                    ui,
                    language.tr("loaded_threads"),
                    self.loaded_threads_summary.as_deref().unwrap_or("unknown"),
                );
                diagnostics_section(
                    ui,
                    language.tr("turns"),
                    self.turns_summary.as_deref().unwrap_or("unknown"),
                );
                ui.separator();
                ui.label(RichText::new(language.tr("send_feedback")).strong());
                ui.horizontal(|ui| {
                    ui.add_sized(
                        Vec2::new(120.0, 32.0),
                        app_text_edit(
                            TextEdit::singleline(&mut self.feedback_classification)
                                .hint_text(language.tr("classification")),
                        ),
                    );
                    ui.add_sized(
                        Vec2::new((ui.available_width() - 116.0).max(260.0), 32.0),
                        app_text_edit(
                            TextEdit::singleline(&mut self.feedback_reason)
                                .hint_text(language.tr("reason")),
                        ),
                    );
                    if quiet_button(ui, language.tr("send_feedback")).clicked() {
                        self.upload_feedback();
                    }
                });
                ui.separator();
                ui.label(RichText::new(language.tr("advanced_protocol")).strong());
                ui.horizontal(|ui| {
                    ui.add_sized(
                        Vec2::new((ui.available_width() * 0.32).max(160.0), 32.0),
                        app_text_edit(
                            TextEdit::singleline(&mut self.advanced_method)
                                .hint_text(language.tr("method")),
                        ),
                    );
                    ui.add_sized(
                        Vec2::new((ui.available_width() - 100.0).max(220.0), 32.0),
                        app_text_edit(
                            TextEdit::singleline(&mut self.advanced_params)
                                .hint_text(language.tr("params")),
                        ),
                    );
                    if quiet_button(ui, language.tr("execute")).clicked() {
                        self.send_advanced_protocol_request();
                    }
                });
                if !self.advanced_result.trim().is_empty() {
                    diagnostics_section(
                        ui,
                        language.tr("advanced_protocol"),
                        &self.advanced_result,
                    );
                }
                ui.separator();
                ui.label(RichText::new(language.tr("external_agent_config")).strong());
                ui.horizontal(|ui| {
                    if quiet_button(ui, language.tr("detect")).clicked() {
                        self.detect_external_agent_config();
                    }
                    if quiet_button(ui, language.tr("import_all")).clicked() {
                        self.import_external_agent_config();
                    }
                    if let Some(summary) = &self.external_agent_summary {
                        ui.label(RichText::new(summary).size(12.0).color(text_muted()));
                    }
                });
                let external_items = self.external_agent_items.iter().take(8).collect::<Vec<_>>();
                for item in external_items {
                    ui.label(
                        RichText::new(format!(
                            "{} · {}",
                            item.get("itemType")
                                .and_then(Value::as_str)
                                .unwrap_or("item"),
                            item.get("description")
                                .and_then(Value::as_str)
                                .unwrap_or("")
                        ))
                        .size(12.0)
                        .color(text_secondary()),
                    );
                }
                ui.separator();
                ui.label(RichText::new(language.tr("memory")).strong());
                ui.horizontal(|ui| {
                    if quiet_button(ui, language.tr("memory_enabled")).clicked() {
                        self.set_thread_memory(true);
                    }
                    if quiet_button(ui, language.tr("memory_disabled")).clicked() {
                        self.set_thread_memory(false);
                    }
                    if quiet_button(ui, language.tr("reset_memory")).clicked() {
                        self.reset_memory();
                    }
                    if let Some(memory) = &self.memory_summary {
                        ui.label(RichText::new(memory).size(12.0).color(text_muted()));
                    }
                });

                ui.separator();
                ui.label(RichText::new(language.tr("windows_sandbox")).strong());
                ui.horizontal(|ui| {
                    if quiet_button(ui, language.tr("setup_unelevated")).clicked() {
                        self.setup_windows_sandbox(false);
                    }
                    if quiet_button(ui, language.tr("setup_elevated")).clicked() {
                        self.setup_windows_sandbox(true);
                    }
                    if let Some(summary) = &self.windows_sandbox_summary {
                        ui.label(RichText::new(summary).size(12.0).color(text_muted()));
                    }
                });

                ui.separator();
                ui.horizontal(|ui| {
                    ui.label(RichText::new(language.tr("diff")).strong());
                    if quiet_button(ui, language.tr("git_diff_remote")).clicked() {
                        self.git_diff_to_remote();
                    }
                    if quiet_button(ui, language.tr("conversation_summary")).clicked() {
                        self.read_conversation_summary();
                    }
                    if quiet_button(ui, language.tr("elicitation_up")).clicked() {
                        self.change_thread_elicitation(1);
                    }
                    if quiet_button(ui, language.tr("elicitation_down")).clicked() {
                        self.change_thread_elicitation(-1);
                    }
                });

                ui.separator();
                ui.label(RichText::new(language.tr("collaboration")).strong());
                let modes = self.collaboration_modes.clone();
                if modes.is_empty() {
                    ui.label(RichText::new(language.tr("no_results")).color(text_muted()));
                } else {
                    ui.horizontal_wrapped(|ui| {
                        for mode in modes {
                            let selected = self.settings.collaboration_mode.as_deref()
                                == Some(mode.name.as_str());
                            let label = format!(
                                "{} · {} · {}",
                                mode.name,
                                mode.mode.as_deref().unwrap_or("default"),
                                mode.reasoning_effort
                                    .map(|effort| effort.label(language))
                                    .unwrap_or("-")
                            );
                            if ui.selectable_label(selected, label).clicked() {
                                self.settings.collaboration_mode = Some(mode.name.clone());
                                let _ = save_settings(&self.settings);
                            }
                        }
                    });
                }

                ui.separator();
                ui.label(RichText::new(language.tr("apps")).strong());
                let apps = self.apps.iter().take(80).cloned().collect::<Vec<_>>();
                ScrollArea::vertical()
                    .max_height(180.0)
                    .auto_shrink([false, false])
                    .show(ui, |ui| {
                        if apps.is_empty() {
                            ui.label(RichText::new(language.tr("no_results")).color(text_muted()));
                            return;
                        }
                        for app in apps {
                            Frame::NONE
                                .fill(surface())
                                .stroke(Stroke::new(1.0, border_soft()))
                                .corner_radius(8.0)
                                .inner_margin(Margin::symmetric(10, 8))
                                .show(ui, |ui| {
                                    ui.horizontal(|ui| {
                                        ui.vertical(|ui| {
                                            ui.label(
                                                RichText::new(format!(
                                                    "{} · {} · {}",
                                                    app.name,
                                                    if app.is_enabled {
                                                        language.tr("enabled")
                                                    } else {
                                                        language.tr("disabled")
                                                    },
                                                    if app.is_accessible {
                                                        language.tr("accessible")
                                                    } else {
                                                        language.tr("inaccessible")
                                                    }
                                                ))
                                                .strong(),
                                            );
                                            ui.label(
                                                RichText::new(&app.id)
                                                    .size(12.0)
                                                    .color(text_muted()),
                                            );
                                            if !app.description.trim().is_empty() {
                                                ui.label(
                                                    RichText::new(&app.description)
                                                        .size(12.0)
                                                        .color(text_secondary()),
                                                );
                                            }
                                            if !app.plugin_display_names.is_empty() {
                                                ui.label(
                                                    RichText::new(
                                                        app.plugin_display_names.join(", "),
                                                    )
                                                    .size(12.0)
                                                    .color(active_text()),
                                                );
                                            }
                                        });
                                        ui.with_layout(
                                            Layout::right_to_left(Align::Center),
                                            |ui| {
                                                if let Some(url) = &app.install_url {
                                                    if quiet_button(ui, language.tr("install_url"))
                                                        .clicked()
                                                    {
                                                        open_external_url(url);
                                                    }
                                                }
                                            },
                                        );
                                    });
                                });
                            ui.add_space(6.0);
                        }
                    });

                ui.separator();
                ui.label(RichText::new(language.tr("marketplace")).strong());
                ui.horizontal(|ui| {
                    ui.add_sized(
                        Vec2::new((ui.available_width() * 0.58).max(240.0), 32.0),
                        app_text_edit(
                            TextEdit::singleline(&mut self.marketplace_source)
                                .hint_text(language.tr("source_url")),
                        ),
                    );
                    ui.add_sized(
                        Vec2::new((ui.available_width() - 210.0).max(100.0), 32.0),
                        app_text_edit(
                            TextEdit::singleline(&mut self.marketplace_ref)
                                .hint_text(language.tr("ref_name")),
                        ),
                    );
                    if quiet_button(ui, language.tr("add_marketplace")).clicked() {
                        self.add_marketplace();
                    }
                });
                ui.horizontal(|ui| {
                    ui.add_sized(
                        Vec2::new((ui.available_width() - 220.0).max(220.0), 32.0),
                        app_text_edit(
                            TextEdit::singleline(&mut self.marketplace_name)
                                .hint_text(language.tr("marketplace")),
                        ),
                    );
                    if quiet_button(ui, language.tr("remove_marketplace")).clicked() {
                        self.remove_marketplace();
                    }
                    if quiet_button(ui, language.tr("upgrade_marketplace")).clicked() {
                        self.upgrade_marketplace();
                    }
                });

                ui.separator();
                ui.label(RichText::new(language.tr("plugins")).strong());
                ui.add_sized(
                    Vec2::new(ui.available_width(), 32.0),
                    app_text_edit(
                        TextEdit::singleline(&mut self.plugin_filter)
                            .hint_text(language.tr("filter")),
                    ),
                );
                let filter = self.plugin_filter.to_lowercase();
                let plugins = self
                    .plugins
                    .iter()
                    .filter(|plugin| {
                        filter.is_empty()
                            || plugin.display_name.to_lowercase().contains(&filter)
                            || plugin.name.to_lowercase().contains(&filter)
                            || plugin.description.to_lowercase().contains(&filter)
                    })
                    .take(80)
                    .cloned()
                    .collect::<Vec<_>>();
                ScrollArea::vertical()
                    .max_height(210.0)
                    .auto_shrink([false, false])
                    .show(ui, |ui| {
                        if plugins.is_empty() {
                            ui.label(RichText::new(language.tr("no_results")).color(text_muted()));
                            return;
                        }
                        for plugin in plugins {
                            Frame::NONE
                                .fill(surface())
                                .stroke(Stroke::new(1.0, border_soft()))
                                .corner_radius(8.0)
                                .inner_margin(Margin::symmetric(10, 8))
                                .show(ui, |ui| {
                                    ui.horizontal(|ui| {
                                        ui.vertical(|ui| {
                                            let mut badges = Vec::new();
                                            if plugin.featured {
                                                badges.push(language.tr("featured"));
                                            }
                                            badges.push(if plugin.installed {
                                                language.tr("installed")
                                            } else {
                                                language.tr("available")
                                            });
                                            badges.push(if plugin.enabled {
                                                language.tr("enabled")
                                            } else {
                                                language.tr("disabled")
                                            });
                                            ui.label(
                                                RichText::new(format!(
                                                    "{}  {}",
                                                    plugin.display_name,
                                                    badges.join(" · ")
                                                ))
                                                .strong()
                                                .color(text_primary()),
                                            );
                                            ui.label(
                                                RichText::new(format!(
                                                    "{} · {} · {} · {}",
                                                    plugin.marketplace_name,
                                                    plugin.install_policy,
                                                    plugin.auth_policy,
                                                    plugin.source
                                                ))
                                                .size(12.0)
                                                .color(text_muted()),
                                            );
                                            if !plugin.description.trim().is_empty() {
                                                ui.label(
                                                    RichText::new(&plugin.description)
                                                        .size(12.0)
                                                        .color(text_secondary()),
                                                );
                                            }
                                            if !plugin.capabilities.is_empty() {
                                                ui.label(
                                                    RichText::new(plugin.capabilities.join(", "))
                                                        .size(12.0)
                                                        .color(active_text()),
                                                );
                                            }
                                        });
                                        ui.with_layout(
                                            Layout::right_to_left(Align::Center),
                                            |ui| {
                                                if quiet_button(ui, language.tr("details"))
                                                    .clicked()
                                                {
                                                    self.read_plugin(&plugin);
                                                }
                                                if plugin.installed {
                                                    if quiet_button(ui, language.tr("uninstall"))
                                                        .clicked()
                                                    {
                                                        self.uninstall_plugin(&plugin);
                                                    }
                                                } else if quiet_button(ui, language.tr("install"))
                                                    .clicked()
                                                {
                                                    self.install_plugin(&plugin);
                                                }
                                            },
                                        );
                                    });
                                });
                            ui.add_space(6.0);
                        }
                    });
                if let Some(detail) = &self.plugin_detail {
                    diagnostics_section(ui, language.tr("details"), detail);
                }

                ui.separator();
                ui.label(RichText::new(language.tr("skills")).strong());
                let skills = self.skills.iter().take(80).cloned().collect::<Vec<_>>();
                ScrollArea::vertical()
                    .max_height(160.0)
                    .auto_shrink([false, false])
                    .show(ui, |ui| {
                        if skills.is_empty() {
                            ui.label(RichText::new(language.tr("no_results")).color(text_muted()));
                            return;
                        }
                        for skill in skills {
                            ui.horizontal(|ui| {
                                ui.label(format!(
                                    "{} · {} · {}",
                                    skill.name,
                                    if skill.enabled {
                                        language.tr("enabled")
                                    } else {
                                        language.tr("disabled")
                                    },
                                    skill.scope
                                ));
                                if !skill.description.trim().is_empty() {
                                    ui.label(
                                        RichText::new(&skill.description)
                                            .size(12.0)
                                            .color(text_muted()),
                                    );
                                }
                                ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                                    let label = if skill.enabled {
                                        language.tr("disable")
                                    } else {
                                        language.tr("enable")
                                    };
                                    if quiet_button(ui, label).clicked() {
                                        self.set_skill_enabled(&skill, !skill.enabled);
                                    }
                                });
                            });
                        }
                    });

                ui.separator();
                ui.horizontal(|ui| {
                    ui.label(RichText::new(language.tr("mcp")).strong());
                    if quiet_button(ui, language.tr("refresh")).clicked() {
                        self.reload_mcp_config();
                    }
                });
                ui.add_sized(
                    Vec2::new(ui.available_width(), 52.0),
                    app_text_edit(
                        TextEdit::multiline(&mut self.mcp_tool_args)
                            .desired_rows(2)
                            .hint_text("{\"key\":\"value\"}"),
                    ),
                );
                let servers = self.mcp_servers.clone();
                for server in servers {
                    Frame::NONE
                        .fill(surface())
                        .stroke(Stroke::new(1.0, border_soft()))
                        .corner_radius(8.0)
                        .inner_margin(Margin::symmetric(10, 8))
                        .show(ui, |ui| {
                            ui.horizontal(|ui| {
                                ui.label(
                                    RichText::new(format!(
                                        "{} · {} {} · {} {} · {}",
                                        server.name,
                                        server.tools.len(),
                                        language.tr("tools"),
                                        server.resources.len(),
                                        language.tr("resources"),
                                        server.auth_status
                                    ))
                                    .strong(),
                                );
                                ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                                    if quiet_button(ui, language.tr("oauth_login")).clicked() {
                                        self.start_mcp_oauth(&server);
                                    }
                                });
                            });
                            for resource in server.resources.iter().take(5) {
                                ui.horizontal(|ui| {
                                    ui.label(
                                        RichText::new(format!(
                                            "{} · {}",
                                            resource.name, resource.uri
                                        ))
                                        .size(12.0)
                                        .color(text_secondary()),
                                    );
                                    if !resource.description.is_empty() {
                                        ui.label(
                                            RichText::new(&resource.description)
                                                .size(12.0)
                                                .color(text_muted()),
                                        );
                                    }
                                    if !resource.mime_type.is_empty() {
                                        ui.label(
                                            RichText::new(&resource.mime_type)
                                                .size(11.0)
                                                .color(text_muted()),
                                        );
                                    }
                                    ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                                        if quiet_button(ui, language.tr("read")).clicked() {
                                            self.read_mcp_resource(&server.name, &resource.uri);
                                        }
                                    });
                                });
                            }
                            for tool in server.tools.iter().take(5) {
                                ui.horizontal(|ui| {
                                    ui.label(
                                        RichText::new(format!("{} · {}", tool.title, tool.name))
                                            .size(12.0)
                                            .color(active_text()),
                                    );
                                    if !tool.description.is_empty() {
                                        ui.label(
                                            RichText::new(&tool.description)
                                                .size(12.0)
                                                .color(text_muted()),
                                        );
                                    }
                                    ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                                        if quiet_button(ui, language.tr("run")).clicked() {
                                            self.call_mcp_tool(&server.name, &tool.name);
                                        }
                                    });
                                });
                            }
                        });
                    ui.add_space(6.0);
                }
                if let Some(url) = &self.oauth_url {
                    ui.add_space(6.0);
                    ui.label(RichText::new(url).size(12.0).color(active_text()));
                }
                if !self.mcp_result.trim().is_empty() {
                    diagnostics_section(ui, language.tr("result"), &self.mcp_result);
                }

                ui.separator();
                ui.label(RichText::new(language.tr("experimental")).strong());
                let features = self.experimental_features.clone();
                if features.is_empty() {
                    ui.label(RichText::new(language.tr("no_results")).color(text_muted()));
                } else {
                    ScrollArea::vertical()
                        .max_height(180.0)
                        .auto_shrink([false, false])
                        .show(ui, |ui| {
                            for feature in features {
                                ui.horizontal(|ui| {
                                    ui.label(format!(
                                        "{} · {} · default {}",
                                        feature.display_name,
                                        feature.stage,
                                        feature.default_enabled
                                    ));
                                    if !feature.description.trim().is_empty() {
                                        ui.label(
                                            RichText::new(&feature.description)
                                                .size(12.0)
                                                .color(text_muted()),
                                        );
                                    }
                                    ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                                        let label = if feature.enabled {
                                            language.tr("disable")
                                        } else {
                                            language.tr("enable")
                                        };
                                        if quiet_button(ui, label).clicked() {
                                            self.set_experimental_feature(
                                                &feature,
                                                !feature.enabled,
                                            );
                                        }
                                    });
                                });
                            }
                        });
                }
            });
    }

    }
