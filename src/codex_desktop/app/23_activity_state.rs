pub(crate) fn account_label(account: &Value) -> Option<String> {
    let account_type = account
        .get("type")
        .and_then(Value::as_str)
        .unwrap_or("account");
    if account_type == "apiKey" {
        return Some("API key account".to_string());
    }
    account
        .get("email")
        .and_then(Value::as_str)
        .map(str::to_string)
        .or_else(|| Some(account_type.to_string()))
}

pub(crate) fn generic_approval(
    id: u64,
    kind: ApprovalKind,
    value: &Value,
    title: &str,
    body: &str,
) -> ApprovalPrompt {
    let params = value.get("params").unwrap_or(&Value::Null);
    ApprovalPrompt {
        id,
        kind,
        thread_id: params
            .get("threadId")
            .and_then(Value::as_str)
            .unwrap_or("")
            .to_string(),
        item_id: params
            .get("itemId")
            .and_then(Value::as_str)
            .unwrap_or("")
            .to_string(),
        title: title.to_string(),
        body: body.to_string(),
        command: params
            .get("command")
            .and_then(Value::as_str)
            .map(str::to_string),
        cwd: params
            .get("cwd")
            .and_then(Value::as_str)
            .map(str::to_string),
        reason: params
            .get("reason")
            .and_then(Value::as_str)
            .map(str::to_string),
    }
}

pub(crate) fn compact_path(path: &str) -> String {
    if path.is_empty() {
        return "no cwd".to_string();
    }
    let path_buf = PathBuf::from(path);
    if let Some(home) = dirs::home_dir() {
        if let Ok(stripped) = path_buf.strip_prefix(&home) {
            let rest = stripped.display().to_string();
            return if rest.is_empty() {
                "~".to_string()
            } else {
                format!("~/{rest}")
            };
        }
    }
    path.to_string()
}

pub(crate) fn compact_path_label(path: &str, language: Language) -> String {
    if path.is_empty() {
        language.tr("no_cwd").to_string()
    } else {
        compact_path(path)
    }
}

pub(crate) fn install_style(ctx: &EguiContext) {
    install_system_fonts(ctx);
    let mut style = (*ctx.global_style()).clone();
    style.visuals = if is_light_theme() {
        egui::Visuals::light()
    } else {
        egui::Visuals::dark()
    };
    style.visuals.window_corner_radius = 8.0.into();
    style.visuals.widgets.noninteractive.corner_radius = 8.0.into();
    style.visuals.widgets.inactive.corner_radius = 8.0.into();
    style.visuals.widgets.hovered.corner_radius = 8.0.into();
    style.visuals.widgets.active.corner_radius = 8.0.into();
    style.visuals.panel_fill = app_bg();
    style.visuals.window_fill = surface();
    style.visuals.extreme_bg_color = surface();
    style.visuals.text_edit_bg_color = Some(input_bg());
    style.visuals.selection.bg_fill = selected_bg();
    style.visuals.selection.stroke.color = text_primary();
    style.visuals.widgets.noninteractive.fg_stroke.color = text_primary();
    style.visuals.widgets.inactive.bg_fill = if is_light_theme() {
        Color32::from_rgb(236, 239, 243)
    } else {
        Color32::from_rgb(39, 40, 42)
    };
    style.visuals.widgets.inactive.weak_bg_fill = if is_light_theme() {
        Color32::from_rgb(244, 246, 248)
    } else {
        Color32::from_rgb(35, 36, 38)
    };
    style.visuals.widgets.inactive.fg_stroke.color = text_secondary();
    style.visuals.widgets.hovered.bg_fill = if is_light_theme() {
        Color32::from_rgb(226, 232, 238)
    } else {
        Color32::from_rgb(48, 49, 52)
    };
    style.visuals.widgets.hovered.fg_stroke.color = text_primary();
    style.visuals.widgets.active.bg_fill = if is_light_theme() {
        Color32::from_rgb(214, 224, 234)
    } else {
        Color32::from_rgb(55, 56, 60)
    };
    style.visuals.widgets.active.fg_stroke.color = text_primary();
    style.spacing.item_spacing = Vec2::new(8.0, 8.0);
    style.spacing.button_padding = Vec2::new(10.0, 6.0);
    style.text_styles.insert(
        egui::TextStyle::Body,
        FontId::new(15.0, egui::FontFamily::Proportional),
    );
    apply_app_visuals(&mut style.visuals);
    ctx.set_global_style(style);
}

pub(crate) fn apply_app_visuals(visuals: &mut egui::Visuals) {
    let widget_bg = if is_light_theme() {
        Color32::from_rgb(244, 246, 248)
    } else {
        Color32::from_rgb(20, 24, 29)
    };
    let widget_bg_hover = if is_light_theme() {
        Color32::from_rgb(232, 237, 243)
    } else {
        Color32::from_rgb(28, 33, 39)
    };
    let widget_bg_active = if is_light_theme() {
        Color32::from_rgb(221, 229, 238)
    } else {
        Color32::from_rgb(35, 42, 49)
    };

    visuals.dark_mode = !is_light_theme();
    visuals.override_text_color = Some(text_primary());
    visuals.weak_text_color = Some(text_muted());
    visuals.panel_fill = app_bg();
    visuals.window_fill = surface();
    visuals.window_stroke = Stroke::new(1.0, border_soft());
    visuals.extreme_bg_color = input_bg();
    visuals.text_edit_bg_color = Some(input_bg());
    visuals.faint_bg_color = if is_light_theme() {
        Color32::from_rgb(238, 242, 246)
    } else {
        Color32::from_rgb(16, 19, 23)
    };
    visuals.code_bg_color = input_bg();
    visuals.selection.bg_fill = selected_bg();
    visuals.selection.stroke.color = text_primary();
    visuals.hyperlink_color = accent();

    visuals.widgets.noninteractive.bg_fill = surface();
    visuals.widgets.noninteractive.weak_bg_fill = surface();
    visuals.widgets.noninteractive.bg_stroke = Stroke::new(1.0, border_soft());
    visuals.widgets.noninteractive.fg_stroke.color = text_primary();

    visuals.widgets.inactive.bg_fill = widget_bg;
    visuals.widgets.inactive.weak_bg_fill = widget_bg;
    visuals.widgets.inactive.bg_stroke = Stroke::new(1.0, border_soft());
    visuals.widgets.inactive.fg_stroke.color = text_secondary();

    visuals.widgets.hovered.bg_fill = widget_bg_hover;
    visuals.widgets.hovered.weak_bg_fill = widget_bg_hover;
    visuals.widgets.hovered.bg_stroke = Stroke::new(1.0, border());
    visuals.widgets.hovered.fg_stroke.color = text_primary();

    visuals.widgets.active.bg_fill = widget_bg_active;
    visuals.widgets.active.weak_bg_fill = widget_bg_active;
    visuals.widgets.active.bg_stroke = Stroke::new(1.0, accent().linear_multiply(0.78));
    visuals.widgets.active.fg_stroke.color = text_primary();

    visuals.widgets.open.bg_fill = selected_bg();
    visuals.widgets.open.weak_bg_fill = selected_bg();
    visuals.widgets.open.bg_stroke = Stroke::new(1.0, accent().linear_multiply(0.72));
    visuals.widgets.open.fg_stroke.color = text_primary();

    for widget in [
        &mut visuals.widgets.noninteractive,
        &mut visuals.widgets.inactive,
        &mut visuals.widgets.hovered,
        &mut visuals.widgets.active,
        &mut visuals.widgets.open,
    ] {
        widget.corner_radius = 8.0.into();
    }
}

pub(crate) fn app_text_edit<'a>(edit: TextEdit<'a>) -> TextEdit<'a> {
    edit.background_color(input_bg()).text_color(text_primary())
}

pub(crate) fn refresh_app_visuals(ctx: &EguiContext) {
    let mut style = (*ctx.global_style()).clone();
    apply_app_visuals(&mut style.visuals);
    ctx.set_global_style(style);
}

pub(crate) fn set_current_theme(theme: ThemeMode) {
    CURRENT_THEME.store(
        match theme {
            ThemeMode::Dark => 0,
            ThemeMode::Light => 1,
        },
        Ordering::Relaxed,
    );
}

pub(crate) fn is_light_theme() -> bool {
    CURRENT_THEME.load(Ordering::Relaxed) == 1
}

pub(crate) fn install_system_fonts(ctx: &EguiContext) {
    let mut candidates = Vec::new();
    if let Ok(exe) = std::env::current_exe() {
        if let Some(parent) = exe.parent() {
            candidates.push(parent.join("fonts").join("NotoSansCJK-Regular.ttc"));
            candidates.push(parent.join("fonts").join("DroidSansFallbackFull.ttf"));
        }
    }
    #[cfg(windows)]
    {
        if let Some(windir) = std::env::var_os("WINDIR") {
            let fonts = PathBuf::from(windir).join("Fonts");
            for name in [
                "msyh.ttc",
                "msyh.ttf",
                "msyhbd.ttc",
                "simhei.ttf",
                "simsun.ttc",
                "Deng.ttf",
            ] {
                candidates.push(fonts.join(name));
            }
        }
    }
    if let Some(path) = app_relative_path(&[
        "..",
        "share",
        "codex-desktop",
        "fonts",
        "NotoSansCJK-Regular.ttc",
    ]) {
        candidates.push(path);
    }
    if let Some(path) = app_relative_path(&[
        "..",
        "share",
        "codex-desktop",
        "fonts",
        "DroidSansFallbackFull.ttf",
    ]) {
        candidates.push(path);
    }
    candidates.extend(fontconfig_font_candidates());
    let Some((path, bytes)) = candidates
        .iter()
        .find_map(|path| fs::read(path).ok().map(|bytes| (path.clone(), bytes)))
    else {
        return;
    };

    let mut fonts = FontDefinitions::default();
    let name = format!("system-cjk-{}", path.display());
    fonts
        .font_data
        .insert(name.clone(), Arc::new(FontData::from_owned(bytes)));
    fonts
        .families
        .get_mut(&FontFamily::Proportional)
        .unwrap()
        .insert(0, name.clone());
    fonts
        .families
        .get_mut(&FontFamily::Monospace)
        .unwrap()
        .insert(0, name);
    ctx.set_fonts(fonts);
}

pub(crate) fn fontconfig_font_candidates() -> Vec<PathBuf> {
    #[cfg(not(windows))]
    {
        let mut candidates = Vec::new();
        for family in [
            "Noto Sans CJK SC",
            "Noto Sans CJK",
            "Droid Sans Fallback",
            "Microsoft YaHei",
        ] {
            if let Ok(output) = Command::new("fc-match")
                .args(["-f", "%{file}", family])
                .output()
            {
                let path = String::from_utf8_lossy(&output.stdout).trim().to_string();
                if !path.is_empty() {
                    candidates.push(PathBuf::from(path));
                }
            }
        }
        candidates
    }
    #[cfg(windows)]
    {
        Vec::new()
    }
}

pub(crate) fn app_bg() -> Color32 {
    if is_light_theme() {
        Color32::from_rgb(244, 246, 249)
    } else {
        Color32::from_rgb(8, 10, 13)
    }
}

pub(crate) fn sidebar_bg() -> Color32 {
    if is_light_theme() {
        Color32::from_rgb(250, 251, 253)
    } else {
        Color32::from_rgb(13, 15, 19)
    }
}

pub(crate) fn surface() -> Color32 {
    if is_light_theme() {
        Color32::from_rgb(255, 255, 255)
    } else {
        Color32::from_rgb(20, 23, 28)
    }
}

pub(crate) fn chat_panel_bg() -> Color32 {
    if is_light_theme() {
        Color32::from_rgb(248, 250, 252)
    } else {
        Color32::from_rgb(11, 13, 17)
    }
}

pub(crate) fn composer_bg() -> Color32 {
    if is_light_theme() {
        Color32::from_rgb(255, 255, 255)
    } else {
        Color32::from_rgb(18, 22, 27)
    }
}

pub(crate) fn input_bg() -> Color32 {
    if is_light_theme() {
        Color32::from_rgb(255, 255, 255)
    } else {
        Color32::from_rgb(18, 21, 25)
    }
}

pub(crate) fn selected_bg() -> Color32 {
    if is_light_theme() {
        Color32::from_rgb(226, 235, 243)
    } else {
        Color32::from_rgb(29, 37, 43)
    }
}

pub(crate) fn border() -> Color32 {
    if is_light_theme() {
        Color32::from_rgb(217, 224, 231)
    } else {
        Color32::from_rgb(38, 46, 54)
    }
}

pub(crate) fn border_soft() -> Color32 {
    if is_light_theme() {
        Color32::from_rgb(226, 231, 236)
    } else {
        Color32::from_rgb(30, 37, 44)
    }
}

pub(crate) fn composer_border() -> Color32 {
    if is_light_theme() {
        Color32::from_rgb(154, 183, 194)
    } else {
        Color32::from_rgb(67, 113, 123)
    }
}

pub(crate) fn text_primary() -> Color32 {
    if is_light_theme() {
        Color32::from_rgb(31, 36, 42)
    } else {
        Color32::from_rgb(225, 230, 236)
    }
}

pub(crate) fn text_secondary() -> Color32 {
    if is_light_theme() {
        Color32::from_rgb(75, 84, 94)
    } else {
        Color32::from_rgb(179, 190, 202)
    }
}

pub(crate) fn text_muted() -> Color32 {
    if is_light_theme() {
        Color32::from_rgb(114, 124, 136)
    } else {
        Color32::from_rgb(132, 146, 160)
    }
}

pub(crate) fn accent() -> Color32 {
    Color32::from_rgb(25, 178, 203)
}

pub(crate) fn active_text() -> Color32 {
    Color32::from_rgb(124, 231, 222)
}

pub(crate) fn danger() -> Color32 {
    Color32::from_rgb(244, 118, 118)
}

pub(crate) fn chat_scroll_track() -> Color32 {
    if is_light_theme() {
        Color32::from_rgba_premultiplied(151, 157, 166, 72)
    } else {
        Color32::from_rgba_premultiplied(122, 130, 140, 64)
    }
}

pub(crate) fn chat_scroll_thumb() -> Color32 {
    if is_light_theme() {
        Color32::from_rgb(145, 151, 161)
    } else {
        Color32::from_rgb(118, 126, 136)
    }
}

pub(crate) fn chat_scroll_thumb_hover() -> Color32 {
    if is_light_theme() {
        Color32::from_rgb(118, 125, 136)
    } else {
        Color32::from_rgb(150, 158, 168)
    }
}

pub(crate) fn chat_scroll_thumb_active() -> Color32 {
    if is_light_theme() {
        Color32::from_rgb(95, 102, 114)
    } else {
        Color32::from_rgb(176, 184, 194)
    }
}

pub(crate) fn primary_button(ui: &mut Ui, text: &str, size: Vec2) -> egui::Response {
    primary_button_enabled(ui, text, size, true)
}

pub(crate) fn secondary_button(ui: &mut Ui, text: &str, size: Vec2) -> egui::Response {
    let button = egui::Button::new(RichText::new(text).strong().color(text_primary()))
        .fill(selected_bg())
        .stroke(Stroke::new(1.0, border_soft()))
        .corner_radius(8.0);
    ui.add_sized(size, button)
}

pub(crate) fn danger_button(ui: &mut Ui, text: &str, size: Vec2) -> egui::Response {
    let fill = if is_light_theme() {
        Color32::from_rgb(252, 232, 232)
    } else {
        Color32::from_rgb(58, 27, 29)
    };
    let button = egui::Button::new(RichText::new(text).strong().color(danger()))
        .fill(fill)
        .stroke(Stroke::new(1.0, danger().linear_multiply(0.55)))
        .corner_radius(8.0);
    ui.add_sized(size, button)
}

pub(crate) fn primary_button_enabled(ui: &mut Ui, text: &str, size: Vec2, enabled: bool) -> egui::Response {
    let button = egui::Button::new(RichText::new(text).strong().color(Color32::WHITE))
        .fill(accent())
        .stroke(Stroke::new(1.0, Color32::from_rgb(92, 218, 255)))
        .corner_radius(9.0);
    ui.add_enabled_ui(enabled, |ui| ui.add_sized(size, button))
        .inner
}

pub(crate) fn send_arrow_button(ui: &mut Ui, language: Language, enabled: bool) -> egui::Response {
    let sense = if enabled {
        egui::Sense::click()
    } else {
        egui::Sense::hover()
    };
    let (rect, response) = ui.allocate_exact_size(Vec2::new(30.0, 30.0), sense);
    let hovered = response.hovered();
    let fill = if enabled {
        if hovered {
            Color32::from_rgb(54, 203, 225)
        } else {
            accent()
        }
    } else {
        Color32::from_rgb(28, 35, 41)
    };
    let stroke = if enabled {
        Stroke::new(1.0, Color32::from_rgb(92, 218, 255))
    } else {
        Stroke::new(1.0, border_soft())
    };
    ui.painter()
        .rect(rect, 8.0, fill, stroke, egui::StrokeKind::Inside);
    let arrow_color = if enabled {
        Color32::WHITE
    } else {
        text_muted()
    };
    let center = rect.center();
    let stroke = Stroke::new(2.0, arrow_color);
    ui.painter().line_segment(
        [
            egui::pos2(center.x, center.y + 7.0),
            egui::pos2(center.x, center.y - 6.0),
        ],
        stroke,
    );
    ui.painter().line_segment(
        [
            egui::pos2(center.x - 5.0, center.y - 1.0),
            egui::pos2(center.x, center.y - 6.0),
        ],
        stroke,
    );
    ui.painter().line_segment(
        [
            egui::pos2(center.x + 5.0, center.y - 1.0),
            egui::pos2(center.x, center.y - 6.0),
        ],
        stroke,
    );
    response.on_hover_text(language.tr("send"))
}

pub(crate) fn quiet_button(ui: &mut Ui, text: &str) -> egui::Response {
    ui.add(
        egui::Button::new(RichText::new(text).color(text_secondary()))
            .fill(Color32::TRANSPARENT)
            .stroke(Stroke::new(0.0, Color32::TRANSPARENT)),
    )
}

pub(crate) fn provider_badge(ui: &mut Ui, text: &str) {
    Frame::NONE
        .fill(if is_light_theme() {
            Color32::from_rgb(244, 247, 250)
        } else {
            Color32::from_rgb(23, 29, 35)
        })
        .stroke(Stroke::new(1.0, border_soft()))
        .corner_radius(8.0)
        .inner_margin(Margin::symmetric(9, 5))
        .show(ui, |ui| {
            ui.label(
                RichText::new(text)
                    .size(12.0)
                    .strong()
                    .color(text_secondary()),
            );
        })
        .response
        .on_hover_text(match text {
            "OpenAI" => "OpenAI API",
            other => other,
        });
}

pub(crate) fn quota_summary_panel(ui: &mut Ui, language: Language, display: &RateLimitDisplay) {
    Frame::NONE
        .fill(if is_light_theme() {
            Color32::from_rgb(244, 249, 247)
        } else {
            Color32::from_rgb(18, 31, 30)
        })
        .stroke(Stroke::new(
            1.0,
            quota_color(display.remaining_percent).linear_multiply(0.72),
        ))
        .corner_radius(8.0)
        .inner_margin(Margin::symmetric(10, 8))
        .show(ui, |ui| {
            ui.label(
                RichText::new(&display.label)
                    .size(12.0)
                    .strong()
                    .color(quota_color(display.remaining_percent)),
            );
            if display.windows.is_empty() {
                ui.label(
                    RichText::new(language.tr("quota_unknown"))
                        .size(11.0)
                        .color(text_muted()),
                );
            }
        });
}

pub(crate) fn quota_color(remaining_percent: f32) -> Color32 {
    if remaining_percent < 15.0 {
        Color32::from_rgb(244, 118, 118)
    } else if remaining_percent < 35.0 {
        Color32::from_rgb(232, 176, 75)
    } else {
        active_text()
    }
}

pub(crate) fn model_provider_config_name(api_base_url: &str) -> String {
    let label = api_provider_label(api_base_url);
    if label.eq_ignore_ascii_case("openai") {
        "openai".to_string()
    } else {
        label
    }
}

pub(crate) fn model_provider_display_name(
    login_method: LoginAuthMethod,
    api_base_url: &str,
    model: &str,
) -> String {
    if login_method == LoginAuthMethod::ChatGpt {
        return "ChatGPT".to_string();
    }
    let provider = api_provider_label(api_base_url);
    if provider == "API" {
        model_provider_name(model).to_string()
    } else {
        provider
    }
}

pub(crate) fn model_provider_name(model: &str) -> &'static str {
    let lower = model.to_ascii_lowercase();
    if lower.contains("azure") {
        "Azure"
    } else {
        "OpenAI"
    }
}

pub(crate) fn api_provider_label(api_base_url: &str) -> String {
    reqwest::Url::parse(&normalize_api_base_url(api_base_url))
        .ok()
        .and_then(|url| url.host_str().map(provider_label_from_host))
        .unwrap_or_else(|| "API".to_string())
}

pub(crate) fn provider_label_from_host(host: &str) -> String {
    let host = host
        .trim()
        .trim_start_matches("api.")
        .trim_start_matches("openai.")
        .trim_start_matches("www.");
    let name = host.split('.').next().unwrap_or("api");
    if name.eq_ignore_ascii_case("openai") {
        "OpenAI".to_string()
    } else {
        name.chars()
            .enumerate()
            .map(|(index, ch)| {
                if index == 0 {
                    ch.to_ascii_uppercase()
                } else {
                    ch
                }
            })
            .collect()
    }
}

pub(crate) fn add_popup_action_row(ui: &mut Ui, icon: &str, label: &str) -> egui::Response {
    let width = 214.0;
    let (rect, response) = ui.allocate_exact_size(Vec2::new(width, 30.0), egui::Sense::click());
    let (hover_fill, icon_color, text_color) = if is_light_theme() {
        (
            Color32::from_rgb(244, 246, 249),
            Color32::from_rgb(126, 132, 140),
            Color32::from_rgb(64, 68, 74),
        )
    } else {
        (
            Color32::from_rgb(35, 38, 44),
            Color32::from_rgb(162, 169, 178),
            Color32::from_rgb(229, 232, 237),
        )
    };
    let fill = if response.hovered() {
        hover_fill
    } else {
        Color32::TRANSPARENT
    };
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
    response
}
