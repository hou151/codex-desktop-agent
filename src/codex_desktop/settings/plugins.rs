use std::collections::HashSet;

use eframe::egui::{Align, Color32, Frame, Layout, Margin, RichText, Stroke, TextEdit, Ui, Vec2};
use serde_json::Value;

use super::controls::{settings_group, settings_segment_button, settings_toggle};
use crate::{
    accent, app_text_edit, border_soft, diagnostics_section, display_json_atom, is_light_theme,
    quiet_button, selected_bg, text_muted, text_primary, text_secondary, Language,
};

#[derive(Debug, Clone)]
pub(crate) struct PluginInfo {
    pub(crate) id: String,
    pub(crate) name: String,
    pub(crate) display_name: String,
    pub(crate) marketplace_name: String,
    pub(crate) marketplace_path: Option<String>,
    pub(crate) installed: bool,
    pub(crate) enabled: bool,
    pub(crate) featured: bool,
    pub(crate) install_policy: String,
    pub(crate) auth_policy: String,
    pub(crate) source: String,
    pub(crate) description: String,
    pub(crate) capabilities: Vec<String>,
}

#[derive(Debug, Default, Clone, Copy, PartialEq, Eq)]
pub(crate) enum PluginStoreFilter {
    #[default]
    All,
    BuiltByOpenAi,
}

impl PluginStoreFilter {
    fn matches(self, plugin: &PluginInfo) -> bool {
        match self {
            Self::All => true,
            Self::BuiltByOpenAi => is_openai_curated_plugin(plugin),
        }
    }
}

#[derive(Debug, Clone)]
pub(crate) enum PluginSettingsActionKind {
    Install(PluginInfo),
    Uninstall(PluginInfo),
    Details(PluginInfo),
}

#[derive(Debug, Default)]
pub(crate) struct PluginSettingsAction {
    pub(crate) refresh: bool,
    pub(crate) plugin_action: Option<PluginSettingsActionKind>,
}

pub(crate) struct PluginSettingsState<'a> {
    pub(crate) filter: &'a mut String,
    pub(crate) store_filter: &'a mut PluginStoreFilter,
    pub(crate) plugins: &'a [PluginInfo],
    pub(crate) plugin_detail: Option<&'a str>,
}

pub(crate) fn parse_plugin_list(result: &Value) -> (Vec<PluginInfo>, String) {
    let mut marketplaces = 0usize;
    let mut plugins = 0usize;
    let mut installed = 0usize;
    let mut names = Vec::new();
    let mut plugin_infos = Vec::new();
    let featured = result
        .get("featuredPluginIds")
        .and_then(Value::as_array)
        .map(|items| {
            items
                .iter()
                .filter_map(Value::as_str)
                .map(str::to_string)
                .collect::<HashSet<_>>()
        })
        .unwrap_or_default();
    if let Some(entries) = result.get("marketplaces").and_then(Value::as_array) {
        marketplaces = entries.len();
        for marketplace in entries {
            let marketplace_name = marketplace
                .get("name")
                .and_then(Value::as_str)
                .unwrap_or("marketplace")
                .to_string();
            let marketplace_path = marketplace
                .get("path")
                .and_then(Value::as_str)
                .map(str::to_string);
            let Some(items) = marketplace.get("plugins").and_then(Value::as_array) else {
                continue;
            };
            for plugin in items {
                plugins += 1;
                let is_installed = plugin
                    .get("installed")
                    .and_then(Value::as_bool)
                    .unwrap_or(false);
                if is_installed {
                    installed += 1;
                }
                let name = plugin
                    .get("name")
                    .and_then(Value::as_str)
                    .unwrap_or("plugin")
                    .to_string();
                let interface = plugin.get("interface");
                let display_name = interface
                    .and_then(|value| value.get("displayName"))
                    .and_then(Value::as_str)
                    .filter(|value| !value.trim().is_empty())
                    .unwrap_or(&name)
                    .to_string();
                let description = interface
                    .and_then(|value| value.get("shortDescription"))
                    .and_then(Value::as_str)
                    .or_else(|| {
                        interface
                            .and_then(|value| value.get("longDescription"))
                            .and_then(Value::as_str)
                    })
                    .unwrap_or("")
                    .to_string();
                let capabilities = interface
                    .and_then(|value| value.get("capabilities"))
                    .and_then(Value::as_array)
                    .map(|items| {
                        items
                            .iter()
                            .filter_map(Value::as_str)
                            .map(str::to_string)
                            .collect::<Vec<_>>()
                    })
                    .unwrap_or_default();
                let id = plugin
                    .get("id")
                    .and_then(Value::as_str)
                    .unwrap_or(&name)
                    .to_string();
                if names.len() < 8 {
                    names.push(display_name.clone());
                }
                plugin_infos.push(PluginInfo {
                    id: id.clone(),
                    name,
                    display_name,
                    marketplace_name: marketplace_name.clone(),
                    marketplace_path: marketplace_path.clone(),
                    installed: is_installed,
                    enabled: plugin
                        .get("enabled")
                        .and_then(Value::as_bool)
                        .unwrap_or(false),
                    featured: featured.contains(&id),
                    install_policy: plugin
                        .get("installPolicy")
                        .and_then(Value::as_str)
                        .unwrap_or("unknown")
                        .to_string(),
                    auth_policy: plugin
                        .get("authPolicy")
                        .and_then(Value::as_str)
                        .unwrap_or("unknown")
                        .to_string(),
                    source: plugin
                        .get("source")
                        .map(display_json_atom)
                        .unwrap_or_else(|| "unknown".to_string()),
                    description,
                    capabilities,
                });
            }
        }
    }
    plugin_infos.sort_by(|a, b| {
        b.featured
            .cmp(&a.featured)
            .then_with(|| b.installed.cmp(&a.installed))
            .then_with(|| a.display_name.cmp(&b.display_name))
    });
    let summary = format!(
        "{installed}/{plugins} installed, {marketplaces} marketplaces{}",
        if names.is_empty() {
            String::new()
        } else {
            format!("\n{}", names.join(", "))
        }
    );
    (plugin_infos, summary)
}

pub(crate) fn render_settings(
    ui: &mut Ui,
    language: Language,
    state: PluginSettingsState<'_>,
) -> PluginSettingsAction {
    let mut action = PluginSettingsAction::default();
    ui.horizontal_wrapped(|ui| {
        if quiet_button(ui, language.tr("refresh")).clicked() {
            action.refresh = true;
        }
    });
    ui.add_space(12.0);
    ui.horizontal(|ui| {
        let search_width = (ui.available_width() - 250.0).max(220.0);
        Frame::NONE
            .fill(selected_bg())
            .stroke(Stroke::new(1.0, border_soft()))
            .corner_radius(8.0)
            .inner_margin(Margin::symmetric(10, 5))
            .show(ui, |ui| {
                ui.set_min_width(search_width);
                ui.add_sized(
                    Vec2::new((search_width - 20.0).max(220.0), 22.0),
                    app_text_edit(
                        TextEdit::singleline(state.filter).hint_text(language.tr("search_plugins")),
                    )
                    .frame(Frame::NONE),
                );
            });
        if settings_segment_button(
            ui,
            *state.store_filter == PluginStoreFilter::BuiltByOpenAi,
            language.tr("built_by_openai"),
        )
        .clicked()
        {
            *state.store_filter = PluginStoreFilter::BuiltByOpenAi;
        }
        if settings_segment_button(
            ui,
            *state.store_filter == PluginStoreFilter::All,
            language.tr("all"),
        )
        .clicked()
        {
            *state.store_filter = PluginStoreFilter::All;
        }
    });
    ui.add_space(12.0);
    settings_group(ui, language.tr("settings_plugins"), |ui| {
        let filter = state.filter.trim().to_ascii_lowercase();
        let plugins = state
            .plugins
            .iter()
            .filter(|plugin| {
                state.store_filter.matches(plugin)
                    && (filter.is_empty()
                        || plugin
                            .display_name
                            .to_ascii_lowercase()
                            .contains(filter.as_str())
                        || plugin.name.to_ascii_lowercase().contains(filter.as_str())
                        || plugin
                            .description
                            .to_ascii_lowercase()
                            .contains(filter.as_str()))
            })
            .take(50)
            .cloned()
            .collect::<Vec<_>>();
        if plugins.is_empty() {
            ui.label(RichText::new(language.tr("no_items")).color(text_muted()));
        }
        for (index, plugin) in plugins.into_iter().enumerate() {
            if index > 0 {
                ui.add_space(8.0);
            }
            plugin_store_row(ui, language, &plugin, |row_action| match row_action {
                PluginRowAction::Install => {
                    action.plugin_action = Some(PluginSettingsActionKind::Install(plugin.clone()));
                }
                PluginRowAction::Uninstall => {
                    action.plugin_action =
                        Some(PluginSettingsActionKind::Uninstall(plugin.clone()));
                }
                PluginRowAction::Details => {
                    action.plugin_action = Some(PluginSettingsActionKind::Details(plugin.clone()));
                }
            });
        }
        if let Some(detail) = state.plugin_detail {
            ui.add_space(8.0);
            diagnostics_section(ui, language.tr("details"), detail);
        }
    });
    action
}

fn plugin_display_name(plugin: &PluginInfo) -> &str {
    if plugin.display_name.trim().is_empty() {
        &plugin.name
    } else {
        &plugin.display_name
    }
}

fn is_openai_curated_plugin(plugin: &PluginInfo) -> bool {
    plugin
        .marketplace_name
        .to_ascii_lowercase()
        .contains("openai")
        || plugin
            .marketplace_path
            .as_deref()
            .unwrap_or_default()
            .to_ascii_lowercase()
            .contains("openai")
        || plugin.id.to_ascii_lowercase().contains("@openai-curated")
        || plugin.source.to_ascii_lowercase().contains("openai")
}

#[derive(Debug, Clone, Copy)]
enum PluginRowAction {
    Install,
    Uninstall,
    Details,
}

fn plugin_store_row(
    ui: &mut Ui,
    language: Language,
    plugin: &PluginInfo,
    mut on_action: impl FnMut(PluginRowAction),
) {
    let fill = if plugin.installed {
        if is_light_theme() {
            Color32::from_rgb(246, 252, 250)
        } else {
            Color32::from_rgb(18, 31, 29)
        }
    } else if is_light_theme() {
        Color32::from_rgb(248, 249, 251)
    } else {
        Color32::from_rgb(22, 25, 30)
    };
    let stroke = if plugin.installed {
        Stroke::new(1.0, accent().linear_multiply(0.75))
    } else {
        Stroke::new(1.0, border_soft())
    };
    let title = plugin_display_name(plugin);
    let description = if plugin.description.trim().is_empty() {
        plugin.source.as_str()
    } else {
        plugin.description.as_str()
    };
    Frame::NONE
        .fill(fill)
        .stroke(stroke)
        .corner_radius(8.0)
        .inner_margin(Margin::symmetric(12, 10))
        .show(ui, |ui| {
            ui.horizontal(|ui| {
                let marker = title.chars().next().unwrap_or('P').to_string();
                Frame::NONE
                    .fill(if plugin.installed {
                        accent().linear_multiply(0.18)
                    } else {
                        selected_bg()
                    })
                    .stroke(Stroke::new(1.0, border_soft()))
                    .corner_radius(7.0)
                    .inner_margin(Margin::symmetric(9, 7))
                    .show(ui, |ui| {
                        ui.label(RichText::new(marker).size(13.0).strong().color(
                            if plugin.installed {
                                accent()
                            } else {
                                text_muted()
                            },
                        ));
                    });
                ui.add_space(4.0);
                ui.vertical(|ui| {
                    ui.label(
                        RichText::new(title)
                            .size(13.0)
                            .strong()
                            .color(text_primary()),
                    )
                    .on_hover_text(description);
                    ui.add_space(4.0);
                    ui.horizontal_wrapped(|ui| {
                        pill_label(
                            ui,
                            if plugin.installed {
                                language.tr("installed")
                            } else {
                                language.tr("available")
                            },
                        );
                        if is_openai_curated_plugin(plugin) {
                            pill_label(ui, "OpenAI");
                        }
                        if plugin.featured {
                            pill_label(ui, language.tr("featured"));
                        }
                    });
                });
                ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                    let mut installed = plugin.installed;
                    if settings_toggle(ui, &mut installed)
                        .on_hover_text(if installed {
                            language.tr("installed")
                        } else {
                            language.tr("available")
                        })
                        .changed()
                    {
                        if installed {
                            on_action(PluginRowAction::Install);
                        } else {
                            on_action(PluginRowAction::Uninstall);
                        }
                    }
                    if quiet_button(ui, "i")
                        .on_hover_text(language.tr("details"))
                        .clicked()
                    {
                        on_action(PluginRowAction::Details);
                    }
                });
            });
        });
}

fn pill_label(ui: &mut Ui, text: &str) {
    Frame::NONE
        .fill(selected_bg())
        .stroke(Stroke::new(1.0, border_soft()))
        .corner_radius(7.0)
        .inner_margin(Margin::symmetric(7, 3))
        .show(ui, |ui| {
            ui.label(RichText::new(text).size(11.0).color(text_secondary()));
        });
}
