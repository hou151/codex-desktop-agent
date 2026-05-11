use eframe::egui::{Align, Layout, RichText, TextEdit, Ui, Vec2};

use super::controls::{settings_group, settings_row, settings_row_separator, settings_toggle};
use crate::{
    app_text_edit, diagnostics_section, primary_button, quiet_button, secondary_button,
    status_banner, text_muted, text_primary, Language, McpServerInfo,
};

pub(crate) struct McpSettingsState<'a> {
    pub(crate) servers: &'a [McpServerInfo],
    pub(crate) add_name: &'a mut String,
    pub(crate) add_command: &'a mut String,
    pub(crate) add_args: &'a mut String,
    pub(crate) summary: Option<&'a str>,
    pub(crate) result: &'a str,
}

#[derive(Debug, Default)]
pub(crate) struct McpSettingsAction {
    pub(crate) learn_more: bool,
    pub(crate) add_server: bool,
    pub(crate) oauth: Option<McpServerInfo>,
    pub(crate) set_enabled: Option<(String, bool)>,
    pub(crate) remove: Option<String>,
    pub(crate) open_config: bool,
    pub(crate) reload: bool,
    pub(crate) refresh: bool,
}

pub(crate) fn render_settings(
    ui: &mut Ui,
    language: Language,
    state: McpSettingsState<'_>,
) -> McpSettingsAction {
    let mut action = McpSettingsAction::default();
    ui.horizontal_wrapped(|ui| {
        ui.label(RichText::new(language.tr("mcp_desc")).color(text_muted()));
        if quiet_button(ui, language.tr("learn_more")).clicked() {
            action.learn_more = true;
        }
    });
    ui.add_space(20.0);
    ui.label(
        RichText::new(language.tr("server"))
            .size(14.0)
            .strong()
            .color(text_primary()),
    );
    ui.add_space(8.0);
    settings_group(ui, "", |ui| {
        if state.servers.is_empty() {
            settings_row(ui, language.tr("no_mcp_servers"), "", |ui| {
                if primary_button(ui, language.tr("add_server"), Vec2::new(132.0, 32.0)).clicked() {
                    action.add_server = true;
                }
            });
        } else {
            for server in state.servers {
                settings_row_separator(ui);
                ui.horizontal_wrapped(|ui| {
                    ui.label(RichText::new(&server.name).strong().color(text_primary()));
                    if !server.auth_status.is_empty() {
                        ui.label(
                            RichText::new(&server.auth_status)
                                .size(12.0)
                                .color(text_muted()),
                        );
                    }
                    if quiet_button(ui, language.tr("oauth_login")).clicked() {
                        action.oauth = Some(server.clone());
                    }
                });
                ui.label(
                    RichText::new(format!(
                        "{} {} · {} {}",
                        server.tools.len(),
                        language.tr("tools"),
                        server.resources.len(),
                        language.tr("resources")
                    ))
                    .size(12.0)
                    .color(text_muted()),
                );
                ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                    if quiet_button(ui, language.tr("uninstall")).clicked() {
                        action.remove = Some(server.name.clone());
                    }
                    let mut enabled = server.enabled;
                    if settings_toggle(ui, &mut enabled)
                        .on_hover_text(language.tr("enabled"))
                        .changed()
                    {
                        action.set_enabled = Some((server.name.clone(), enabled));
                    }
                });
            }
        }
    });

    settings_group(ui, language.tr("add_server"), |ui| {
        ui.horizontal(|ui| {
            ui.add_sized(
                Vec2::new(150.0, 34.0),
                app_text_edit(
                    TextEdit::singleline(state.add_name).hint_text(language.tr("server_name")),
                ),
            );
            ui.add_sized(
                Vec2::new((ui.available_width() - 128.0).max(220.0), 34.0),
                app_text_edit(
                    TextEdit::singleline(state.add_command).hint_text(language.tr("command")),
                ),
            );
            if primary_button(ui, language.tr("add_server"), Vec2::new(112.0, 32.0)).clicked() {
                action.add_server = true;
            }
        });
        ui.add_sized(
            Vec2::new(ui.available_width(), 34.0),
            app_text_edit(
                TextEdit::singleline(state.add_args).hint_text(language.tr("optional_args")),
            ),
        );
        ui.horizontal_wrapped(|ui| {
            if secondary_button(ui, language.tr("open_config_toml"), Vec2::new(150.0, 32.0))
                .clicked()
            {
                action.open_config = true;
            }
            if secondary_button(ui, language.tr("reload"), Vec2::new(86.0, 32.0)).clicked() {
                action.reload = true;
            }
            if secondary_button(ui, language.tr("refresh"), Vec2::new(86.0, 32.0)).clicked() {
                action.refresh = true;
            }
        });
        if let Some(summary) = state.summary {
            ui.add_space(8.0);
            status_banner(ui, summary);
        }
        if !state.result.trim().is_empty() {
            ui.add_space(8.0);
            diagnostics_section(ui, language.tr("result"), state.result);
        }
    });
    action
}
