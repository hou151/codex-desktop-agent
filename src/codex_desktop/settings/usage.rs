use eframe::egui::{self, Align, Layout, RichText, Ui, Vec2};

use super::controls::{settings_group, settings_row, settings_row_separator};
use crate::{
    secondary_button, status_banner, text_muted, text_primary, text_secondary, Language,
    RateLimitWindowInfo,
};

pub(crate) struct UsageSettingsState<'a> {
    pub(crate) supports_account_usage: bool,
    pub(crate) windows: &'a [RateLimitWindowInfo],
    pub(crate) action_summary: Option<&'a str>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum UsageCreditAction {
    BuyCredits,
    ConfigureAutoRecharge,
}

impl UsageCreditAction {
    pub(crate) fn credit_type(self) -> &'static str {
        match self {
            Self::BuyCredits => "add_credits",
            Self::ConfigureAutoRecharge => "usage_limit",
        }
    }
}

#[derive(Debug, Default)]
pub(crate) struct UsageSettingsAction {
    pub(crate) refresh: bool,
    pub(crate) credit_action: Option<UsageCreditAction>,
}

pub(crate) fn render_settings(
    ui: &mut Ui,
    language: Language,
    state: UsageSettingsState<'_>,
) -> UsageSettingsAction {
    let mut action = UsageSettingsAction::default();
    ui.add_space(12.0);
    if !state.supports_account_usage {
        settings_group(ui, language.tr("rate_limits"), |ui| {
            ui.label(
                RichText::new(language.tr("quota_api_key_hidden"))
                    .strong()
                    .color(text_primary()),
            );
            ui.add_space(4.0);
            ui.label(RichText::new(language.tr("quota_api_key_hidden_desc")).color(text_muted()));
        });
        return action;
    }

    let groups = grouped_rate_limit_windows(state.windows);
    if groups.is_empty() {
        settings_group(ui, language.tr("common_usage_limit"), |ui| {
            ui.label(RichText::new(language.tr("quota_unknown")).color(text_muted()));
            if secondary_button(ui, language.tr("refresh"), Vec2::new(92.0, 32.0)).clicked() {
                action.refresh = true;
            }
        });
    } else {
        for (index, (name, windows)) in groups.iter().take(3).enumerate() {
            let title = if index == 0 {
                language.tr("common_usage_limit").to_string()
            } else {
                format!("{name} {}", language.tr("rate_limits"))
            };
            settings_group(ui, &title, |ui| {
                for (row_index, window) in windows.iter().enumerate() {
                    if row_index > 0 {
                        settings_row_separator(ui);
                    }
                    usage_limit_row(ui, language, window);
                }
            });
        }
    }

    settings_group(ui, language.tr("credits"), |ui| {
        settings_row(
            ui,
            "剩余 0 点额度",
            "达到使用限额时使用额度发送消息。",
            |ui| {
                if secondary_button(ui, language.tr("buy"), Vec2::new(76.0, 32.0)).clicked() {
                    action.credit_action = Some(UsageCreditAction::BuyCredits);
                }
            },
        );
        settings_row_separator(ui);
        settings_row(
            ui,
            "自动充值额度",
            "达到最低余额时自动添加额度。",
            |ui| {
                if secondary_button(ui, language.tr("set_up"), Vec2::new(76.0, 32.0)).clicked() {
                    action.credit_action = Some(UsageCreditAction::ConfigureAutoRecharge);
                }
            },
        );
        if let Some(summary) = state.action_summary {
            ui.add_space(8.0);
            status_banner(ui, summary);
        }
    });
    action
}

fn grouped_rate_limit_windows(
    windows: &[RateLimitWindowInfo],
) -> Vec<(String, Vec<RateLimitWindowInfo>)> {
    let mut groups: Vec<(String, Vec<RateLimitWindowInfo>)> = Vec::new();
    for window in windows {
        let name = if window.name.trim().is_empty() {
            "common".to_string()
        } else {
            window.name.clone()
        };
        if let Some((_, items)) = groups
            .iter_mut()
            .find(|(group_name, _)| group_name == &name)
        {
            items.push(window.clone());
        } else {
            groups.push((name, vec![window.clone()]));
        }
    }
    for (_, items) in &mut groups {
        items.sort_by_key(|item| item.window_minutes.unwrap_or(u64::MAX));
    }
    groups.sort_by(|left, right| {
        let left_min = left
            .1
            .iter()
            .map(|item| item.remaining_percent)
            .fold(100.0_f32, f32::min);
        let right_min = right
            .1
            .iter()
            .map(|item| item.remaining_percent)
            .fold(100.0_f32, f32::min);
        left_min
            .partial_cmp(&right_min)
            .unwrap_or(std::cmp::Ordering::Equal)
    });
    groups
}

fn usage_limit_row(ui: &mut Ui, language: Language, window: &RateLimitWindowInfo) {
    let label = match window.window_minutes {
        Some(minutes) if minutes < 1_440 => language.tr("five_hour_usage_limit"),
        Some(_) => language.tr("weekly_usage_limit"),
        None => window.window.as_str(),
    };
    let reset_time = reset_time_label(window.reset_at.as_deref());
    ui.horizontal(|ui| {
        ui.vertical(|ui| {
            ui.label(RichText::new(label).size(12.0).color(text_secondary()));
            ui.label(
                RichText::new(format!("{}：{reset_time}", language.tr("reset_time")))
                    .size(12.0)
                    .color(text_muted()),
            );
        });
        ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
            ui.label(
                RichText::new(format!(
                    "{} {:.0}%",
                    language.tr("quota_remaining"),
                    window.remaining_percent
                ))
                .size(12.0)
                .color(text_muted()),
            );
            ui.add(
                egui::ProgressBar::new((window.remaining_percent / 100.0).clamp(0.0, 1.0))
                    .desired_width(110.0)
                    .show_percentage(),
            );
        });
    });
}

fn reset_time_label(reset_at: Option<&str>) -> String {
    let Some(raw) = reset_at.map(str::trim).filter(|value| !value.is_empty()) else {
        return "--".to_string();
    };
    if let Some(time_part) = raw.split('T').nth(1) {
        let compact = time_part
            .chars()
            .take_while(|ch| ch.is_ascii_digit() || *ch == ':')
            .collect::<String>();
        if compact.len() >= 5 {
            return compact[..5].to_string();
        }
    }
    raw.to_string()
}
