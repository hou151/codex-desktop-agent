use std::{
    fs,
    path::{Path, PathBuf},
};

use anyhow::{anyhow, Result};
use eframe::egui::{
    self, Align, Color32, Frame, Layout, Margin, RichText, Stroke, TextEdit, Ui, Vec2,
};
use serde_json::Value;

use super::controls::{settings_group, settings_toggle};
use crate::{
    accent, app_text_edit, border_soft, is_light_theme, primary_button, quiet_button,
    secondary_button, selected_bg, status_banner, text_muted, text_primary, text_secondary,
    Language,
};

const DEFAULT_SKILLS_DISABLED_MARKER: &str = ".codex-desktop-default-skills-disabled-v1";

#[derive(Debug, Clone)]
pub(crate) struct SkillInfo {
    pub(crate) name: String,
    pub(crate) display_name: String,
    pub(crate) description: String,
    pub(crate) scope: String,
    pub(crate) enabled: bool,
}

impl SkillInfo {
    pub(crate) fn title(&self, language: Language) -> String {
        let localized = localized_skill_name(&self.name, &self.display_name, language);
        if localized.trim().eq_ignore_ascii_case(self.name.trim()) {
            localized
        } else {
            format!("{localized} ({})", self.name)
        }
    }

    fn search_text(&self, language: Language) -> String {
        format!(
            "{} {} {} {} {}",
            self.name,
            self.display_name,
            self.title(language),
            self.description,
            self.scope
        )
    }
}

#[derive(Debug, Clone)]
pub(crate) struct ImportedSkill {
    pub(crate) name: String,
}

pub(crate) struct SkillsSettingsState<'a> {
    pub(crate) filter: &'a mut String,
    pub(crate) custom_skill_name: &'a mut String,
    pub(crate) custom_skill_md_path: &'a mut String,
    pub(crate) custom_skill_result: Option<&'a str>,
    pub(crate) skills: &'a [SkillInfo],
}

#[derive(Debug, Default)]
pub(crate) struct SkillsSettingsAction {
    pub(crate) refresh: bool,
    pub(crate) open_folder: bool,
    pub(crate) import_custom: bool,
    pub(crate) initialize_defaults: bool,
    pub(crate) set_enabled: Option<(SkillInfo, bool)>,
}

pub(crate) fn skills_dir_for(codex_home: &Path) -> PathBuf {
    codex_home.join("skills")
}

pub(crate) fn install_bundled_default_skills(codex_home: &Path) -> Result<usize> {
    let skills_dir = skills_dir_for(codex_home);
    fs::create_dir_all(&skills_dir)?;
    let mut installed = 0usize;
    for root in bundled_default_skill_roots() {
        if !root.is_dir() {
            continue;
        }
        for entry in fs::read_dir(root)? {
            let entry = entry?;
            let source = entry.path();
            if !source.join("SKILL.md").is_file() {
                continue;
            }
            let Some(name) = source.file_name().and_then(|value| value.to_str()) else {
                continue;
            };
            let target = skills_dir.join(name);
            if target.join("SKILL.md").exists() {
                continue;
            }
            copy_dir_recursively(&source, &target)?;
            installed += 1;
        }
    }
    Ok(installed)
}

pub(crate) fn default_skills_disabled_marker(codex_home: &Path) -> PathBuf {
    codex_home.join(DEFAULT_SKILLS_DISABLED_MARKER)
}

pub(crate) fn default_skills_disable_already_applied(codex_home: &Path) -> bool {
    default_skills_disabled_marker(codex_home).is_file()
}

pub(crate) fn mark_default_skills_disable_applied(codex_home: &Path) -> Result<()> {
    fs::write(default_skills_disabled_marker(codex_home), "1\n")?;
    Ok(())
}

pub(crate) fn import_custom_skill_from_md_file(
    md_path: &str,
    requested_name: &str,
    base_dir: &Path,
    codex_home: &Path,
) -> Result<ImportedSkill> {
    let path = resolve_input_path(md_path.trim(), base_dir);
    if !path.is_file() {
        return Err(anyhow!("Markdown file does not exist: {}", path.display()));
    }
    let text = fs::read_to_string(&path)?;
    let fallback_name = if requested_name.trim().is_empty() {
        path.file_stem()
            .and_then(|value| value.to_str())
            .unwrap_or("custom-skill")
            .to_string()
    } else {
        requested_name.trim().to_string()
    };
    install_custom_skill_text(&text, &fallback_name, codex_home)
}

pub(crate) fn install_custom_skill_text(
    text: &str,
    requested_name: &str,
    codex_home: &Path,
) -> Result<ImportedSkill> {
    let name = sanitize_skill_name(requested_name);
    let normalized = normalize_custom_skill_markdown(text, &name);
    let target = codex_home.join("skills").join(&name);
    fs::create_dir_all(&target)?;
    fs::write(target.join("SKILL.md"), normalized)?;
    Ok(ImportedSkill { name })
}

pub(crate) fn normalize_custom_skill_markdown(text: &str, skill_name: &str) -> String {
    let body = frontmatter_and_body(text)
        .map(|(_, body)| body.trim_start())
        .unwrap_or(text.trim_start());
    let description = frontmatter_and_body(text)
        .and_then(|(frontmatter, _)| frontmatter_field(frontmatter, "description"))
        .filter(|value| !value.trim().is_empty())
        .unwrap_or_else(|| {
            format!(
                "Use when the user asks for the custom `{skill_name}` workflow or work that matches this skill."
            )
        });
    format!(
        "---\nname: {}\ndescription: {}\n---\n\n{}",
        yaml_string(skill_name),
        yaml_string(&description),
        body.trim()
    )
}

pub(crate) fn parse_skills_list(result: &Value) -> (Vec<SkillInfo>, String) {
    let mut total = 0usize;
    let mut enabled = 0usize;
    let mut names = Vec::new();
    let mut skill_infos = Vec::new();
    if let Some(entries) = result.get("data").and_then(Value::as_array) {
        for entry in entries {
            if let Some(raw_skills) = entry.get("skills").and_then(Value::as_array) {
                for skill in raw_skills {
                    total += 1;
                    if skill
                        .get("enabled")
                        .and_then(Value::as_bool)
                        .unwrap_or(false)
                    {
                        enabled += 1;
                    }
                    if names.len() < 8 {
                        if let Some(name) = skill.get("name").and_then(Value::as_str) {
                            names.push(name.to_string());
                        }
                    }
                    let name = skill
                        .get("name")
                        .and_then(Value::as_str)
                        .unwrap_or("skill")
                        .to_string();
                    let interface = skill.get("interface");
                    let display_name = interface
                        .and_then(|value| value.get("displayName"))
                        .and_then(Value::as_str)
                        .filter(|value| !value.trim().is_empty())
                        .unwrap_or(&name)
                        .to_string();
                    let description = interface
                        .and_then(|value| value.get("shortDescription"))
                        .and_then(Value::as_str)
                        .or_else(|| skill.get("shortDescription").and_then(Value::as_str))
                        .or_else(|| skill.get("description").and_then(Value::as_str))
                        .unwrap_or("")
                        .to_string();
                    skill_infos.push(SkillInfo {
                        name,
                        display_name,
                        description,
                        scope: skill
                            .get("scope")
                            .map(display_json_atom)
                            .unwrap_or_else(|| "unknown".to_string()),
                        enabled: skill
                            .get("enabled")
                            .and_then(Value::as_bool)
                            .unwrap_or(false),
                    });
                }
            }
        }
    }
    skill_infos.sort_by(|a, b| a.name.cmp(&b.name));
    let summary = format!(
        "{enabled}/{total} enabled{}",
        if names.is_empty() {
            String::new()
        } else {
            format!("\n{}", names.join(", "))
        }
    );
    (skill_infos, summary)
}

pub(crate) fn render_settings(
    ui: &mut Ui,
    language: Language,
    state: SkillsSettingsState<'_>,
) -> SkillsSettingsAction {
    let mut action = SkillsSettingsAction::default();
    ui.horizontal_wrapped(|ui| {
        ui.label(RichText::new(language.tr("skills_desc")).color(text_muted()));
        if quiet_button(ui, language.tr("refresh")).clicked() {
            action.refresh = true;
        }
        if quiet_button(ui, language.tr("open_skills_folder")).clicked() {
            action.open_folder = true;
        }
    });
    ui.add_space(18.0);

    settings_group(ui, language.tr("custom_skill"), |ui| {
        ui.label(RichText::new(language.tr("custom_skill_desc")).color(text_muted()));
        ui.add_space(10.0);
        ui.horizontal(|ui| {
            ui.vertical(|ui| {
                ui.label(
                    RichText::new(language.tr("skill_name"))
                        .size(12.0)
                        .color(text_muted()),
                );
                ui.add_sized(
                    Vec2::new(170.0, 34.0),
                    app_text_edit(
                        TextEdit::singleline(state.custom_skill_name)
                            .hint_text(language.tr("skill_name")),
                    ),
                );
            });
            ui.vertical(|ui| {
                ui.label(
                    RichText::new(language.tr("skill_md_path"))
                        .size(12.0)
                        .color(text_muted()),
                );
                ui.add_sized(
                    Vec2::new((ui.available_width() - 16.0).max(260.0), 34.0),
                    app_text_edit(
                        TextEdit::singleline(state.custom_skill_md_path)
                            .hint_text(language.tr("skill_md_path")),
                    ),
                );
            });
        });
        ui.add_space(8.0);
        ui.horizontal_wrapped(|ui| {
            if primary_button(ui, language.tr("import_skill"), Vec2::new(116.0, 32.0)).clicked() {
                action.import_custom = true;
            }
            if secondary_button(
                ui,
                language.tr("initialize_default_skills"),
                Vec2::new(178.0, 32.0),
            )
            .clicked()
            {
                action.initialize_defaults = true;
            }
        });
        if let Some(result) = state.custom_skill_result {
            ui.add_space(8.0);
            status_banner(ui, result);
        }
    });

    settings_group(ui, language.tr("installed_skills"), |ui| {
        Frame::NONE
            .fill(selected_bg())
            .stroke(Stroke::new(1.0, border_soft()))
            .corner_radius(8.0)
            .inner_margin(Margin::symmetric(10, 5))
            .show(ui, |ui| {
                ui.add_sized(
                    Vec2::new(ui.available_width(), 22.0),
                    app_text_edit(
                        TextEdit::singleline(state.filter).hint_text(language.tr("search_skills")),
                    )
                    .frame(Frame::NONE),
                );
            });
        ui.add_space(10.0);
        let filter = state.filter.trim().to_lowercase();
        let skills = state
            .skills
            .iter()
            .filter(|skill| {
                filter.is_empty() || skill.search_text(language).to_lowercase().contains(&filter)
            })
            .take(120)
            .cloned()
            .collect::<Vec<_>>();
        if skills.is_empty() {
            ui.label(RichText::new(language.tr("no_items")).color(text_muted()));
            return;
        }
        for (index, skill) in skills.into_iter().enumerate() {
            if index > 0 {
                ui.add_space(8.0);
            }
            let title = skill.title(language);
            skill_module_row(ui, &title, &skill, language, |ui| {
                let mut enabled = skill.enabled;
                if settings_toggle(ui, &mut enabled)
                    .on_hover_text(if enabled {
                        language.tr("enabled")
                    } else {
                        language.tr("disabled")
                    })
                    .changed()
                {
                    action.set_enabled = Some((skill.clone(), enabled));
                }
            });
        }
    });
    action
}

fn bundled_default_skill_roots() -> Vec<PathBuf> {
    let mut roots = Vec::new();
    if let Ok(exe) = std::env::current_exe() {
        if let Some(parent) = exe.parent() {
            roots.push(parent.join("default-skills"));
            roots.push(
                parent
                    .join("..")
                    .join("share")
                    .join("codex-desktop")
                    .join("default-skills"),
            );
        }
    }
    roots.push(PathBuf::from("packaging/default-skills"));
    roots
}

fn copy_dir_recursively(source: &Path, target: &Path) -> Result<()> {
    fs::create_dir_all(target)?;
    for entry in fs::read_dir(source)? {
        let entry = entry?;
        let path = entry.path();
        let target_path = target.join(entry.file_name());
        let file_type = entry.file_type()?;
        if file_type.is_dir() {
            copy_dir_recursively(&path, &target_path)?;
        } else if file_type.is_file() {
            if let Some(parent) = target_path.parent() {
                fs::create_dir_all(parent)?;
            }
            fs::copy(&path, &target_path)?;
        }
    }
    Ok(())
}

fn resolve_input_path(path: &str, base_dir: &Path) -> PathBuf {
    let path = expand_tilde(path);
    if path.is_absolute() {
        path
    } else {
        base_dir.join(path)
    }
}

fn expand_tilde(path: &str) -> PathBuf {
    if let Some(rest) = path.strip_prefix("~/") {
        if let Some(home) = dirs::home_dir() {
            return home.join(rest);
        }
    }
    PathBuf::from(path)
}

fn frontmatter_and_body(text: &str) -> Option<(&str, &str)> {
    let rest = text.strip_prefix("---")?;
    let rest = rest.strip_prefix('\n').unwrap_or(rest);
    let end = rest.find("\n---")?;
    let frontmatter = &rest[..end];
    let body = &rest[end + 4..];
    Some((frontmatter, body))
}

fn frontmatter_field(frontmatter: &str, key: &str) -> Option<String> {
    let prefix = format!("{key}:");
    for line in frontmatter.lines() {
        let trimmed = line.trim();
        if let Some(value) = trimmed.strip_prefix(&prefix) {
            return Some(
                value
                    .trim()
                    .trim_matches('"')
                    .trim_matches('\'')
                    .to_string(),
            );
        }
    }
    None
}

fn yaml_string(value: &str) -> String {
    serde_json::to_string(value).unwrap_or_else(|_| "\"\"".to_string())
}

fn sanitize_skill_name(value: &str) -> String {
    let mut name = String::new();
    let mut previous_dash = false;
    for ch in value.trim().chars().flat_map(char::to_lowercase) {
        let next = if ch.is_alphanumeric() || ch == '_' {
            ch
        } else if ch == '-' || ch.is_whitespace() {
            '-'
        } else {
            continue;
        };
        if next == '-' {
            if previous_dash || name.is_empty() {
                continue;
            }
            previous_dash = true;
        } else {
            previous_dash = false;
        }
        name.push(next);
    }
    let name = name.trim_matches('-').to_string();
    if name.is_empty() {
        "custom-skill".to_string()
    } else {
        name
    }
}

fn localized_skill_name(name: &str, display_name: &str, language: Language) -> String {
    if language == Language::Zh {
        match name {
            "aspnet-core" => "ASP.NET Core 后端".to_string(),
            "cli-creator" => "CLI 工具构建".to_string(),
            "imagegen" => "图像生成".to_string(),
            "jupyter-notebook" => "Jupyter Notebook".to_string(),
            "netlify-deploy" => "Netlify 部署".to_string(),
            "openai-docs" => "OpenAI 文档".to_string(),
            "pdf" => "PDF 文档".to_string(),
            "playwright" => "Playwright 自动化".to_string(),
            "plugin-creator" => "插件创建".to_string(),
            "render-deploy" => "Render 部署".to_string(),
            "screenshot" => "截图".to_string(),
            "security-best-practices" => "安全最佳实践".to_string(),
            "skill-creator" => "Skill 创建".to_string(),
            "skill-installer" => "Skill 安装".to_string(),
            "vercel-deploy" => "Vercel 部署".to_string(),
            "winui-app" => "WinUI Windows 应用".to_string(),
            _ if !display_name.trim().is_empty() => display_name.to_string(),
            _ => name.to_string(),
        }
    } else if !display_name.trim().is_empty() {
        display_name.to_string()
    } else {
        name.to_string()
    }
}

fn localized_skill_scope(scope: &str, language: Language) -> String {
    match (language, scope) {
        (Language::Zh, "user") => "本地".to_string(),
        (Language::Zh, "system") => "系统".to_string(),
        (Language::Zh, "plugin") => "插件".to_string(),
        (Language::En, "user") => "Local".to_string(),
        (Language::En, "system") => "System".to_string(),
        (Language::En, "plugin") => "Plugin".to_string(),
        _ => scope.to_string(),
    }
}

fn display_json_atom(value: &Value) -> String {
    value
        .as_str()
        .map(str::to_string)
        .unwrap_or_else(|| value.to_string())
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

fn skill_module_row(
    ui: &mut Ui,
    title: &str,
    skill: &SkillInfo,
    language: Language,
    add_toggle: impl FnOnce(&mut Ui),
) {
    let fill = if skill.enabled {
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
    let stroke = if skill.enabled {
        Stroke::new(1.0, accent().linear_multiply(0.75))
    } else {
        Stroke::new(1.0, border_soft())
    };
    Frame::NONE
        .fill(fill)
        .stroke(stroke)
        .corner_radius(8.0)
        .inner_margin(Margin::symmetric(12, 10))
        .show(ui, |ui| {
            ui.horizontal(|ui| {
                let marker = title.chars().next().unwrap_or('S').to_string();
                Frame::NONE
                    .fill(if skill.enabled {
                        accent().linear_multiply(0.18)
                    } else {
                        selected_bg()
                    })
                    .stroke(Stroke::new(1.0, border_soft()))
                    .corner_radius(7.0)
                    .inner_margin(Margin::symmetric(9, 7))
                    .show(ui, |ui| {
                        ui.label(RichText::new(marker).size(13.0).strong().color(
                            if skill.enabled {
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
                    );
                    if !skill.description.trim().is_empty() {
                        ui.add(
                            egui::Label::new(
                                RichText::new(&skill.description)
                                    .size(12.0)
                                    .color(text_muted()),
                            )
                            .wrap(),
                        );
                    }
                    ui.add_space(4.0);
                    ui.horizontal_wrapped(|ui| {
                        pill_label(ui, &localized_skill_scope(&skill.scope, language));
                        pill_label(
                            ui,
                            if skill.enabled {
                                language.tr("enabled")
                            } else {
                                language.tr("disabled")
                            },
                        );
                    });
                });
                ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                    add_toggle(ui);
                });
            });
        });
}
