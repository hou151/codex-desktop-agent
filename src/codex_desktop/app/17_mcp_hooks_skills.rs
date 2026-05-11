impl CodexDesktopApp {
fn ui_settings_hooks(&mut self, ui: &mut Ui, language: Language) {
        let workspace_label = workspace_name(&self.settings.cwd);
        let action = hooks_settings::render_settings(
            ui,
            language,
            hooks_settings::HooksSettingsState {
                workspace_label: &workspace_label,
                hooks: &self.hooks,
                hooks_summary: self.hooks_summary.as_deref(),
            },
        );
        if action.learn_more {
            open_external_url("https://developers.openai.com/codex/");
        }
        if action.refresh {
            self.refresh_capabilities();
        }
        if action.open_config {
            self.open_current_config_toml();
        }
        if let Some((key, enabled)) = action.set_enabled {
            self.set_hook_enabled(&key, enabled);
        }
        if let Some((key, hash)) = action.trust {
            self.trust_hook(&key, &hash);
        }
    }

    fn ui_settings_computer_use(&mut self, ui: &mut Ui, language: Language) {
        ui.label(RichText::new(language.tr("computer_control_desc")).color(text_muted()));
        ui.add_space(20.0);
        ui.label(
            RichText::new(language.tr("control"))
                .size(14.0)
                .strong()
                .color(text_primary()),
        );
        ui.add_space(8.0);
        settings_group(ui, "", |ui| {
            ui.vertical_centered(|ui| {
                ui.add_space(12.0);
                ui.label(
                    RichText::new(language.tr("computer_use_unavailable")).color(text_muted()),
                );
                ui.add_space(12.0);
            });
        });
    }

    fn ui_settings_usage(&mut self, ui: &mut Ui, language: Language) {
        let action = usage_settings::render_settings(
            ui,
            language,
            usage_settings::UsageSettingsState {
                supports_account_usage: self.settings.login_method.supports_account_usage(),
                windows: &self.rate_limit_windows,
                action_summary: self.usage_action_summary.as_deref(),
            },
        );
        if action.refresh {
            self.refresh_capabilities();
        }
        if let Some(credit_action) = action.credit_action {
            self.handle_usage_credit_action(credit_action);
        }
    }

    fn ui_settings_plugins(&mut self, ui: &mut Ui, language: Language) {
        let action = plugins_settings::render_settings(
            ui,
            language,
            plugins_settings::PluginSettingsState {
                filter: &mut self.plugin_filter,
                store_filter: &mut self.plugin_store_filter,
                plugins: &self.plugins,
                plugin_detail: self.plugin_detail.as_deref(),
            },
        );
        if action.refresh {
            self.refresh_capabilities();
        }
        if let Some(plugin_action) = action.plugin_action {
            match plugin_action {
                plugins_settings::PluginSettingsActionKind::Install(plugin) => {
                    self.install_plugin(&plugin);
                }
                plugins_settings::PluginSettingsActionKind::Uninstall(plugin) => {
                    self.uninstall_plugin(&plugin);
                }
                plugins_settings::PluginSettingsActionKind::Details(plugin) => {
                    self.read_plugin(&plugin);
                }
            }
        }
    }

    }
