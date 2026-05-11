use eframe::egui::{Align, Layout, RichText, Ui, Vec2};

use super::controls::{settings_group, settings_row, settings_row_separator, settings_toggle};
use crate::{quiet_button, secondary_button, text_muted, text_secondary, HookInfo, Language};

pub(crate) struct HooksSettingsState<'a> {
    pub(crate) workspace_label: &'a str,
    pub(crate) hooks: &'a [HookInfo],
    pub(crate) hooks_summary: Option<&'a str>,
}

#[derive(Debug, Default)]
pub(crate) struct HooksSettingsAction {
    pub(crate) learn_more: bool,
    pub(crate) refresh: bool,
    pub(crate) open_config: bool,
    pub(crate) set_enabled: Option<(String, bool)>,
    pub(crate) trust: Option<(String, String)>,
}

pub(crate) fn render_settings(
    ui: &mut Ui,
    language: Language,
    state: HooksSettingsState<'_>,
) -> HooksSettingsAction {
    let mut action = HooksSettingsAction::default();
    ui.horizontal_wrapped(|ui| {
        ui.label(RichText::new(language.tr("hook_lifecycle_desc")).color(text_muted()));
        if quiet_button(ui, language.tr("learn_more")).clicked() {
            action.learn_more = true;
        }
        ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
            if quiet_button(ui, language.tr("refresh")).clicked() {
                action.refresh = true;
            }
            ui.label(RichText::new(state.workspace_label).color(text_secondary()));
        });
    });
    ui.add_space(20.0);
    settings_group(ui, "", |ui| {
        if state.hooks.is_empty() {
            settings_row(ui, language.tr("no_hooks"), "", |ui| {
                if secondary_button(ui, language.tr("refresh"), Vec2::new(86.0, 32.0)).clicked() {
                    action.refresh = true;
                }
            });
        } else {
            for (index, hook) in state.hooks.iter().enumerate() {
                if index > 0 {
                    settings_row_separator(ui);
                }
                let trust_text = match hook.trust_status.as_str() {
                    "trusted" => language.tr("trusted").to_string(),
                    "untrusted" => language.tr("untrusted").to_string(),
                    other => other.to_string(),
                };
                let description = [
                    hook.event_name.as_str(),
                    hook.source.as_str(),
                    trust_text.as_str(),
                    hook.command.as_str(),
                ]
                .into_iter()
                .filter(|item| !item.trim().is_empty())
                .collect::<Vec<_>>()
                .join(" · ");
                settings_row(ui, &hook.key, &description, |ui| {
                    let can_trust = hook.current_hash.as_ref().is_some_and(|current| {
                        hook.trusted_hash.as_deref() != Some(current.as_str())
                    }) || hook.trust_status.eq_ignore_ascii_case("untrusted");
                    if can_trust && quiet_button(ui, language.tr("trust")).clicked() {
                        action.trust = hook
                            .current_hash
                            .clone()
                            .map(|hash| (hook.key.clone(), hash));
                    }
                    let mut enabled = hook.enabled;
                    if settings_toggle(ui, &mut enabled).changed() {
                        action.set_enabled = Some((hook.key.clone(), enabled));
                    }
                });
            }
        }
        ui.add_space(10.0);
        if secondary_button(ui, language.tr("open_config_toml"), Vec2::new(150.0, 32.0)).clicked() {
            action.open_config = true;
        }
        if let Some(summary) = state.hooks_summary {
            ui.add_space(8.0);
            ui.label(RichText::new(summary).size(12.0).color(text_muted()));
        }
    });
    action
}
