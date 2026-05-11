pub(crate) fn add_popup_toggle_row(
    ui: &mut Ui,
    icon: &str,
    label: &str,
    value: &mut bool,
    enabled: bool,
) -> egui::Response {
    let width = 214.0;
    let sense = if enabled {
        egui::Sense::click()
    } else {
        egui::Sense::hover()
    };
    let (rect, mut response) = ui.allocate_exact_size(Vec2::new(width, 30.0), sense);
    if enabled && response.clicked() {
        *value = !*value;
        response.mark_changed();
    }
    let (hover_fill, icon_color, enabled_text, disabled_text) = if is_light_theme() {
        (
            Color32::from_rgb(244, 246, 249),
            Color32::from_rgb(126, 132, 140),
            Color32::from_rgb(64, 68, 74),
            Color32::from_rgb(164, 169, 176),
        )
    } else {
        (
            Color32::from_rgb(35, 38, 44),
            Color32::from_rgb(162, 169, 178),
            Color32::from_rgb(229, 232, 237),
            Color32::from_rgb(112, 119, 128),
        )
    };
    let fill = if enabled && response.hovered() {
        hover_fill
    } else {
        Color32::TRANSPARENT
    };
    let text_color = if enabled { enabled_text } else { disabled_text };
    ui.painter().rect_filled(rect, 7.0, fill);
    ui.painter().text(
        egui::pos2(rect.left() + 15.0, rect.center().y),
        egui::Align2::CENTER_CENTER,
        icon,
        FontId::new(14.0, FontFamily::Proportional),
        icon_color,
    );
    ui.painter().text(
        egui::pos2(rect.left() + 34.0, rect.center().y),
        egui::Align2::LEFT_CENTER,
        label,
        FontId::new(13.0, FontFamily::Proportional),
        text_color,
    );
    draw_popup_toggle(
        ui.painter(),
        rect.right_center() - egui::vec2(22.0, 0.0),
        *value,
        enabled,
    );
    response
}

pub(crate) fn draw_popup_toggle(painter: &egui::Painter, center: egui::Pos2, on: bool, enabled: bool) {
    let track = egui::Rect::from_center_size(center, Vec2::new(34.0, 18.0));
    let fill = match (on, enabled) {
        (true, true) => Color32::from_rgb(50, 203, 133),
        (true, false) => Color32::from_rgb(146, 218, 180),
        (false, true) if is_light_theme() => Color32::from_rgb(226, 229, 234),
        (false, true) => Color32::from_rgb(67, 72, 80),
        (false, false) if is_light_theme() => Color32::from_rgb(235, 237, 241),
        (false, false) => Color32::from_rgb(48, 52, 58),
    };
    painter.rect_filled(track, 9.0, fill);
    let knob_x = if on {
        track.right() - 9.0
    } else {
        track.left() + 9.0
    };
    painter.circle_filled(
        egui::pos2(knob_x, track.center().y),
        7.0,
        Color32::from_rgb(255, 255, 255),
    );
}

pub(crate) fn attachment_chip(ui: &mut Ui, title: &str, path: &str, color: Color32) -> egui::Response {
    ui.add(
        egui::Button::new(
            RichText::new(format!("{title}: {path}  x"))
                .size(12.0)
                .color(color),
        )
        .fill(Color32::from_rgb(17, 21, 27))
        .stroke(Stroke::new(1.0, border_soft()))
        .corner_radius(7.0)
        .min_size(Vec2::new(0.0, 26.0)),
    )
}

pub(crate) fn history_thread_action_button(
    ui: &mut Ui,
    language: Language,
    archived_view: bool,
) -> egui::Response {
    let (rect, response) = ui.allocate_exact_size(Vec2::new(28.0, 34.0), egui::Sense::click());
    let hovered = response.hovered();
    let active = response.is_pointer_button_down_on();
    let fill = if active {
        if archived_view {
            Color32::from_rgba_premultiplied(25, 178, 203, 42)
        } else {
            Color32::from_rgba_premultiplied(244, 118, 118, 40)
        }
    } else if hovered {
        if archived_view {
            Color32::from_rgba_premultiplied(25, 178, 203, 28)
        } else {
            Color32::from_rgba_premultiplied(244, 118, 118, 28)
        }
    } else {
        Color32::TRANSPARENT
    };
    ui.painter().rect_filled(rect.shrink(2.0), 7.0, fill);
    let icon_color = if archived_view {
        if hovered {
            accent()
        } else {
            text_muted()
        }
    } else if hovered {
        danger()
    } else {
        text_muted()
    };
    if archived_view {
        paint_restore_icon(ui, rect, icon_color);
    } else {
        paint_trash_icon(ui, rect, icon_color);
    }
    response.on_hover_text(if archived_view {
        language.tr("restore_thread_hint")
    } else {
        language.tr("delete_thread_hint")
    })
}

pub(crate) fn paint_trash_icon(ui: &Ui, rect: egui::Rect, color: Color32) {
    let center = rect.center();
    let stroke = Stroke::new(1.45, color);
    let body = egui::Rect::from_min_max(
        egui::pos2(center.x - 5.5, center.y - 3.0),
        egui::pos2(center.x + 5.5, center.y + 7.0),
    );
    ui.painter()
        .rect_stroke(body, 2.0, stroke, egui::StrokeKind::Inside);
    ui.painter().line_segment(
        [
            egui::pos2(center.x - 7.0, center.y - 5.5),
            egui::pos2(center.x + 7.0, center.y - 5.5),
        ],
        stroke,
    );
    ui.painter().line_segment(
        [
            egui::pos2(center.x - 2.5, center.y - 8.0),
            egui::pos2(center.x + 2.5, center.y - 8.0),
        ],
        stroke,
    );
    for offset in [-2.5_f32, 2.5] {
        ui.painter().line_segment(
            [
                egui::pos2(center.x + offset, center.y - 0.5),
                egui::pos2(center.x + offset, center.y + 4.8),
            ],
            Stroke::new(1.1, color),
        );
    }
}

pub(crate) fn paint_restore_icon(ui: &Ui, rect: egui::Rect, color: Color32) {
    let center = rect.center();
    let stroke = Stroke::new(1.55, color);
    ui.painter().line_segment(
        [
            egui::pos2(center.x + 5.5, center.y - 5.0),
            egui::pos2(center.x - 4.0, center.y - 5.0),
        ],
        stroke,
    );
    ui.painter().line_segment(
        [
            egui::pos2(center.x - 4.0, center.y - 5.0),
            egui::pos2(center.x - 4.0, center.y + 5.0),
        ],
        stroke,
    );
    ui.painter().line_segment(
        [
            egui::pos2(center.x - 4.0, center.y + 5.0),
            egui::pos2(center.x + 5.5, center.y + 5.0),
        ],
        stroke,
    );
    ui.painter().line_segment(
        [
            egui::pos2(center.x - 4.0, center.y - 5.0),
            egui::pos2(center.x - 0.2, center.y - 8.2),
        ],
        stroke,
    );
    ui.painter().line_segment(
        [
            egui::pos2(center.x - 4.0, center.y - 5.0),
            egui::pos2(center.x - 0.2, center.y - 1.8),
        ],
        stroke,
    );
}

pub(crate) fn display_thread_title(title: &str, language: Language) -> String {
    if title.trim().is_empty() || title == "New chat" {
        language.tr("new_chat").to_string()
    } else {
        title.to_string()
    }
}

pub(crate) fn status_label(language: Language, status: &str) -> String {
    if let Some(count) = status.strip_suffix(" threads") {
        return match language {
            Language::Zh => format!("{count} 个会话"),
            Language::En => status.to_string(),
        };
    }
    match status {
        "Ready" => language.tr("ready").to_string(),
        "Starting Codex" => language.tr("loading_codex").to_string(),
        "Connecting" => language.tr("connecting").to_string(),
        "Connected" => language.tr("connected").to_string(),
        "Sign in" => language.tr("sign_in").to_string(),
        "Signed out" => language.tr("signed_out").to_string(),
        "Starting thread" | "New thread" => language.tr("starting_thread").to_string(),
        "Opening thread" => language.tr("opening_thread").to_string(),
        "Thinking" => language.tr("thinking").to_string(),
        "Sending" => language.tr("sending").to_string(),
        "Error" => language.tr("error").to_string(),
        "Codex stopped" => language.tr("codex_stopped").to_string(),
        "Codex unavailable" => language.tr("codex_unavailable").to_string(),
        other => other.to_string(),
    }
}

pub(crate) fn format_elapsed_ms(ms: u64) -> String {
    let total_seconds = (ms / 1000).max(1);
    let minutes = total_seconds / 60;
    let seconds = total_seconds % 60;
    if minutes > 0 {
        format!("{minutes}:{seconds:02}")
    } else {
        format!("{seconds}s")
    }
}

pub(crate) fn compact_activity_text(text: &str, limit: usize) -> String {
    let normalized = text.split_whitespace().collect::<Vec<_>>().join(" ");
    if normalized.chars().count() <= limit {
        return normalized;
    }
    let mut output = normalized
        .chars()
        .take(limit.saturating_sub(1))
        .collect::<String>();
    output.push('…');
    output
}

pub(crate) fn activity_text_is_noise(text: &str) -> bool {
    let normalized = text.trim();
    normalized.contains("正在读取上下文")
        || normalized.contains("正在准备上下文")
        || normalized.contains("已包含工作区上下文")
        || normalized.contains("reading context")
        || normalized.contains("preparing context")
        || normalized.contains("workspace context")
}

pub(crate) fn notice_box(ui: &mut Ui, title: &str, content: &str) {
    Frame::NONE
        .fill(Color32::from_rgb(38, 31, 28))
        .stroke(Stroke::new(1.0, Color32::from_rgb(75, 52, 46)))
        .corner_radius(8.0)
        .inner_margin(Margin::same(12))
        .show(ui, |ui| {
            ui.set_max_width(760.0);
            ui.label(
                RichText::new(title)
                    .strong()
                    .color(Color32::from_rgb(235, 167, 134)),
            );
            ui.add_space(5.0);
            ui.label(RichText::new(content).color(text_secondary()));
        });
}

pub(crate) fn change_summary_panel(ui: &mut Ui, summary: &DiffSummary, language: Language) -> bool {
    let mut clicked = false;
    Frame::NONE
        .fill(surface())
        .stroke(Stroke::new(1.0, border_soft()))
        .corner_radius(10.0)
        .inner_margin(Margin::symmetric(12, 10))
        .show(ui, |ui| {
            ui.horizontal(|ui| {
                ui.label(
                    RichText::new(format!(
                        "{} {}  {}",
                        summary.files,
                        language.tr("changes_changed"),
                        diff_count_text(summary.additions, summary.deletions)
                    ))
                    .size(13.0)
                    .color(text_secondary()),
                );
                ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                    if quiet_button(ui, language.tr("view_changes")).clicked() {
                        clicked = true;
                    }
                });
            });
        });
    clicked
}

pub(crate) fn diagnostics_section(ui: &mut Ui, title: &str, content: &str) {
    Frame::NONE
        .fill(surface())
        .stroke(Stroke::new(1.0, border_soft()))
        .corner_radius(8.0)
        .inner_margin(Margin::symmetric(12, 10))
        .show(ui, |ui| {
            ui.label(
                RichText::new(title)
                    .strong()
                    .size(13.0)
                    .color(text_primary()),
            );
            ui.add_space(4.0);
            ui.label(
                RichText::new(if content.trim().is_empty() {
                    "unknown"
                } else {
                    content
                })
                .size(12.0)
                .color(text_secondary()),
            );
        });
    ui.add_space(8.0);
}

#[cfg(test)]
#[derive(Debug, Clone, Copy)]
pub(crate) struct VscodeCodexSetting {
    name: &'static str,
}

#[cfg(test)]
pub(crate) fn vscode_codex_extension_settings() -> &'static [VscodeCodexSetting] {
    &[
        VscodeCodexSetting {
            name: "chatgpt.cliExecutable",
        },
        VscodeCodexSetting {
            name: "chatgpt.openOnStartup",
        },
        VscodeCodexSetting {
            name: "chatgpt.followUpQueueMode",
        },
        VscodeCodexSetting {
            name: "chatgpt.composerEnterBehavior",
        },
        VscodeCodexSetting {
            name: "chatgpt.reviewDelivery",
        },
        VscodeCodexSetting {
            name: "chatgpt.localeOverride",
        },
        VscodeCodexSetting {
            name: "chatgpt.runCodexInWindowsSubsystemForLinux",
        },
    ]
}

pub(crate) fn workspace_name(cwd: &str) -> String {
    Path::new(cwd)
        .file_name()
        .and_then(|name| name.to_str())
        .filter(|name| !name.trim().is_empty())
        .unwrap_or("codex-desktop")
        .to_string()
}

pub(crate) fn agent_config_toml_path(
    product: AgentProduct,
    login_method: LoginAuthMethod,
) -> PathBuf {
    isolated_agent_home_for(product, login_method).join("config.toml")
}

pub(crate) fn ensure_agent_config_toml(
    product: AgentProduct,
    login_method: LoginAuthMethod,
) -> Result<PathBuf> {
    let path = agent_config_toml_path(product, login_method);
    if let Some(parent) = path.parent() {
        fs::create_dir_all(parent)?;
    }
    if !path.exists() {
        fs::write(
            &path,
            format!(
                "# {} isolated config.toml\n# This file only applies to this standalone app.\n",
                product.display_name()
            ),
        )?;
    }
    Ok(path)
}

pub(crate) fn sanitize_config_table_name(value: &str) -> String {
    value
        .trim()
        .chars()
        .filter(|ch| ch.is_ascii_alphanumeric() || *ch == '_' || *ch == '-')
        .collect()
}

pub(crate) fn toml_string(value: &str) -> String {
    serde_json::to_string(value).unwrap_or_else(|_| "\"\"".to_string())
}

pub(crate) fn split_mcp_args(value: &str) -> Vec<String> {
    let trimmed = value.trim();
    if trimmed.is_empty() {
        return Vec::new();
    }
    if trimmed.starts_with('[') {
        if let Ok(items) = serde_json::from_str::<Vec<String>>(trimmed) {
            return items;
        }
    }
    trimmed
        .split_whitespace()
        .map(str::trim)
        .filter(|item| !item.is_empty())
        .map(ToString::to_string)
        .collect()
}

pub(crate) fn hooks_from_config(config: &Value, fallback_source: &str) -> Vec<HookInfo> {
    let mut hooks = Vec::new();
    let Some(hooks_value) = config.get("hooks").filter(|value| !value.is_null()) else {
        return hooks;
    };
    if hooks_value.is_array() {
        collect_hook_infos(Some(hooks_value), fallback_source, &mut hooks);
    } else if let Some(object) = hooks_value.as_object() {
        let state = object.get("state").and_then(Value::as_object);
        for (event, value) in object {
            if event == "state" {
                continue;
            }
            collect_config_hook_event(event, value, state, fallback_source, &mut hooks);
        }
    }
    hooks.sort_by(|a, b| {
        a.event_name
            .cmp(&b.event_name)
            .then_with(|| a.key.cmp(&b.key))
    });
    hooks
}

pub(crate) fn collect_config_hook_event(
    event: &str,
    value: &Value,
    state: Option<&serde_json::Map<String, Value>>,
    fallback_source: &str,
    hooks: &mut Vec<HookInfo>,
) {
    if let Some(items) = value.as_array() {
        for (index, item) in items.iter().enumerate() {
            let fallback_key = format!("{event}:{}", index + 1);
            push_config_hook(event, &fallback_key, item, state, fallback_source, hooks);
        }
        return;
    }
    let Some(object) = value.as_object() else {
        return;
    };
    if looks_like_hook_handler(value) {
        push_config_hook(event, event, value, state, fallback_source, hooks);
        return;
    }
    for (key, item) in object {
        let fallback_key = format!("{event}:{key}");
        push_config_hook(event, &fallback_key, item, state, fallback_source, hooks);
    }
}

pub(crate) fn push_config_hook(
    event: &str,
    fallback_key: &str,
    hook: &Value,
    state: Option<&serde_json::Map<String, Value>>,
    fallback_source: &str,
    hooks: &mut Vec<HookInfo>,
) {
    let key = hook
        .get("key")
        .or_else(|| hook.get("id"))
        .or_else(|| hook.get("name"))
        .and_then(Value::as_str)
        .filter(|value| !value.trim().is_empty())
        .unwrap_or(fallback_key)
        .to_string();
    let state = state.and_then(|states| states.get(&key));
    let current_hash = hook
        .get("currentHash")
        .or_else(|| hook.get("current_hash"))
        .and_then(Value::as_str)
        .map(str::to_string);
    let trusted_hash = state
        .and_then(|state| {
            state
                .get("trusted_hash")
                .or_else(|| state.get("trustedHash"))
                .and_then(Value::as_str)
        })
        .or_else(|| {
            hook.get("trustedHash")
                .or_else(|| hook.get("trusted_hash"))
                .and_then(Value::as_str)
        })
        .map(str::to_string);
    let trust_status = hook
        .get("trustStatus")
        .or_else(|| hook.get("trust_status"))
        .map(display_json_atom)
        .unwrap_or_else(|| {
            if let Some(trusted_hash) = trusted_hash.as_deref() {
                match current_hash.as_deref() {
                    Some(current_hash) if current_hash != trusted_hash => "untrusted".to_string(),
                    _ => "trusted".to_string(),
                }
            } else {
                "unknown".to_string()
            }
        });
    let enabled = state
        .and_then(|state| state.get("enabled"))
        .and_then(Value::as_bool)
        .or_else(|| hook.get("enabled").and_then(Value::as_bool))
        .unwrap_or(true);
    let command = hook
        .get("command")
        .and_then(Value::as_str)
        .map(str::to_string)
        .or_else(|| {
            hook.get("prompt")
                .and_then(Value::as_str)
                .map(str::to_string)
        })
        .or_else(|| {
            hook.get("agent")
                .and_then(Value::as_str)
                .map(str::to_string)
        })
        .or_else(|| {
            if hook.is_object() {
                Some(compact_json(hook, 180))
            } else {
                None
            }
        })
        .unwrap_or_default();
    hooks.push(HookInfo {
        key,
        event_name: format_hook_event_name(event),
        source: fallback_source.to_string(),
        enabled,
        trust_status,
        current_hash,
        trusted_hash,
        command,
    });
}

pub(crate) fn looks_like_hook_handler(value: &Value) -> bool {
    value.get("command").is_some()
        || value.get("prompt").is_some()
        || value.get("agent").is_some()
        || value.get("handler").is_some()
        || value.get("matcher").is_some()
        || value.get("enabled").is_some()
}

pub(crate) fn collect_hook_infos(value: Option<&Value>, fallback_source: &str, hooks: &mut Vec<HookInfo>) {
    let Some(items) = value.and_then(Value::as_array) else {
        return;
    };
    for hook in items {
        let key = hook
            .get("key")
            .or_else(|| hook.get("id"))
            .or_else(|| hook.get("name"))
            .and_then(Value::as_str)
            .unwrap_or("")
            .to_string();
        if key.trim().is_empty() {
            continue;
        }
        let event_name = hook
            .get("eventName")
            .or_else(|| hook.get("event_name"))
            .or_else(|| hook.get("event"))
            .and_then(Value::as_str)
            .map(format_hook_event_name)
            .unwrap_or_else(|| "Hook".to_string());
        let source = hook
            .get("source")
            .map(display_json_atom)
            .filter(|value| !value.trim().is_empty())
            .unwrap_or_else(|| fallback_source.to_string());
        let trust_status = hook
            .get("trustStatus")
            .or_else(|| hook.get("trust_status"))
            .map(display_json_atom)
            .unwrap_or_else(|| "unknown".to_string());
        let current_hash = hook
            .get("currentHash")
            .or_else(|| hook.get("current_hash"))
            .and_then(Value::as_str)
            .map(str::to_string);
        let trusted_hash = hook
            .get("trustedHash")
            .or_else(|| hook.get("trusted_hash"))
            .and_then(Value::as_str)
            .map(str::to_string);
        let command = hook
            .get("command")
            .and_then(Value::as_str)
            .map(str::to_string)
            .or_else(|| hook.get("handler").map(|value| compact_json(value, 180)))
            .unwrap_or_default();
        hooks.push(HookInfo {
            key,
            event_name,
            source,
            enabled: hook.get("enabled").and_then(Value::as_bool).unwrap_or(true),
            trust_status,
            current_hash,
            trusted_hash,
            command,
        });
    }
}

pub(crate) fn format_hook_event_name(value: &str) -> String {
    match value {
        "preToolUse" => "PreToolUse",
        "permissionRequest" => "PermissionRequest",
        "postToolUse" => "PostToolUse",
        "preCompact" => "PreCompact",
        "postCompact" => "PostCompact",
        "sessionStart" => "SessionStart",
        "userPromptSubmit" => "UserPromptSubmit",
        "stop" => "Stop",
        other => other,
    }
    .to_string()
}

pub(crate) fn context_row(ui: &mut Ui, title: &str, value: &str) {
    ui.horizontal_wrapped(|ui| {
        ui.add_sized(
            Vec2::new(112.0, 20.0),
            egui::Label::new(RichText::new(title).size(12.0).strong().color(text_muted()))
                .truncate(),
        );
        let value_width = ui.available_width().max(80.0);
        ui.add_sized(
            Vec2::new(value_width, 20.0),
            egui::Label::new(
                RichText::new(if value.trim().is_empty() { "-" } else { value })
                    .size(12.0)
                    .color(text_secondary()),
            )
            .truncate(),
        );
    });
    ui.add_space(5.0);
}

pub(crate) fn status_banner(ui: &mut Ui, message: &str) {
    let is_error = message.contains("失败")
        || message.contains("错误")
        || message.contains("401")
        || message.to_ascii_lowercase().contains("failed");
    let is_success = message.contains("成功")
        || message.contains("已连接")
        || message.to_ascii_lowercase().contains("ready");
    let (fill, stroke, text) = if is_error {
        if is_light_theme() {
            (
                Color32::from_rgb(255, 238, 238),
                Color32::from_rgb(232, 150, 150),
                Color32::from_rgb(142, 44, 44),
            )
        } else {
            (
                Color32::from_rgb(52, 25, 28),
                Color32::from_rgb(121, 54, 62),
                Color32::from_rgb(255, 173, 173),
            )
        }
    } else if is_success {
        if is_light_theme() {
            (
                Color32::from_rgb(232, 248, 239),
                Color32::from_rgb(131, 199, 158),
                Color32::from_rgb(35, 112, 70),
            )
        } else {
            (
                Color32::from_rgb(24, 45, 34),
                Color32::from_rgb(65, 129, 91),
                Color32::from_rgb(141, 231, 176),
            )
        }
    } else if is_light_theme() {
        (
            Color32::from_rgb(238, 246, 250),
            Color32::from_rgb(139, 190, 205),
            Color32::from_rgb(38, 104, 122),
        )
    } else {
        (
            Color32::from_rgb(22, 38, 45),
            Color32::from_rgb(55, 112, 128),
            Color32::from_rgb(137, 218, 236),
        )
    };

    Frame::NONE
        .fill(fill)
        .stroke(Stroke::new(1.0, stroke))
        .corner_radius(8.0)
        .inner_margin(Margin::symmetric(12, 9))
        .show(ui, |ui| {
            ui.label(RichText::new(message).size(13.0).strong().color(text));
        });
}
