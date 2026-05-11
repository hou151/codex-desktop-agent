const MAX_COMPOSER_MODEL_CHOICES: usize = 12;

pub(crate) fn default_model_choices_for(settings: &Settings) -> Vec<String> {
    match settings.login_method {
        LoginAuthMethod::ApiKey => {
            let model = if settings.model.trim().is_empty() {
                DEFAULT_API_MODEL.to_string()
            } else {
                settings.model.clone()
            };
            if model.is_empty() {
                Vec::new()
            } else {
                vec![model]
            }
        }
        LoginAuthMethod::ChatGpt => CHATGPT_ACCOUNT_MODELS
            .iter()
            .map(|model| (*model).to_string())
            .collect(),
    }
}

pub(crate) fn visible_model_choices(raw: &[String], login_method: LoginAuthMethod) -> Vec<String> {
    let mut choices = match login_method {
        LoginAuthMethod::ApiKey => raw
            .iter()
            .filter(|model| !model.trim().is_empty())
            .cloned()
            .collect::<Vec<_>>(),
        LoginAuthMethod::ChatGpt => {
            let raw_set = raw.iter().map(String::as_str).collect::<HashSet<_>>();
            let mut account_choices = CHATGPT_ACCOUNT_MODELS
                .iter()
                .filter(|model| raw.is_empty() || raw_set.contains(**model))
                .map(|model| (*model).to_string())
                .collect::<Vec<_>>();
            if account_choices.is_empty() {
                account_choices = raw.iter().take(2).cloned().collect();
            }
            if account_choices.is_empty() {
                account_choices = CHATGPT_ACCOUNT_MODELS
                    .iter()
                    .map(|model| (*model).to_string())
                    .collect();
            }
            account_choices
        }
    };
    let mut seen = HashSet::new();
    choices.retain(|model| seen.insert(model.clone()));
    if choices.is_empty() && login_method == LoginAuthMethod::ChatGpt {
        choices.push(DEFAULT_API_MODEL.to_string());
    }
    choices.retain(|model| !model.trim().is_empty());
    choices
}

pub(crate) fn composer_model_choices(settings: &Settings, raw: &[String]) -> Vec<String> {
    let choices = visible_model_choices(raw, settings.login_method);
    if settings.login_method != LoginAuthMethod::ApiKey
        || choices.len() <= MAX_COMPOSER_MODEL_CHOICES
    {
        return choices;
    }
    let mut ranked = choices
        .iter()
        .filter(|model| is_likely_chat_model(model))
        .cloned()
        .collect::<Vec<_>>();
    if ranked.is_empty() {
        ranked = choices.clone();
    }
    ranked.sort_by_key(|model| api_model_rank(model));
    ranked.truncate(MAX_COMPOSER_MODEL_CHOICES);
    keep_current_model_visible(&mut ranked, &choices, &settings.model);
    ranked
}

pub(crate) fn normalize_selected_model(settings: &mut Settings, model_choices: &[String]) {
    let visible = visible_model_choices(model_choices, settings.login_method);
    if !visible.is_empty() && !visible.iter().any(|model| model == &settings.model) {
        if let Some(model) = visible.first() {
            settings.model = model.clone();
        }
    }
    if settings.login_method != LoginAuthMethod::ChatGpt {
        settings.service_tier = ServiceTier::Standard;
    }
}

pub(crate) fn service_tier_param(settings: &Settings) -> Option<Value> {
    (settings.login_method == LoginAuthMethod::ChatGpt)
        .then(|| settings.service_tier.as_protocol_value())
}

pub(crate) fn insert_service_tier(params: &mut Value, settings: &Settings) {
    if let Some(service_tier) = service_tier_param(settings) {
        params["serviceTier"] = service_tier;
    }
}

pub(crate) fn model_menu_summary(
    settings: &Settings,
    display: Option<&RateLimitDisplay>,
    language: Language,
    compact: bool,
) -> String {
    let quota_label = settings
        .login_method
        .supports_account_usage()
        .then(|| quota_menu_summary(display, language));
    let speed = (settings.login_method == LoginAuthMethod::ChatGpt
        && settings.service_tier == ServiceTier::Fast)
        .then(|| settings.service_tier.label(language));
    if compact {
        let mut parts = vec![
            settings.model.clone(),
            settings.reasoning_effort.label(language).to_string(),
        ];
        if let Some(speed) = speed {
            parts.push(speed.to_string());
        }
        if let Some(quota_label) = quota_label {
            parts.push(format!(
                "{} {}",
                language.tr("quota_remaining"),
                quota_label
            ));
        }
        parts.join(" / ")
    } else if let Some(quota_label) = quota_label {
        format!(
            "{} / {} / {} / {} {}",
            settings.model,
            settings.reasoning_effort.label(language),
            settings.service_tier.label(language),
            language.tr("quota_remaining"),
            quota_label
        )
    } else {
        format!(
            "{} / {}",
            settings.model,
            settings.reasoning_effort.label(language)
        )
    }
}

fn keep_current_model_visible(output: &mut Vec<String>, all_choices: &[String], current: &str) {
    if current.trim().is_empty()
        || output.iter().any(|model| model == current)
        || !all_choices.iter().any(|model| model == current)
    {
        return;
    }
    if output.len() >= MAX_COMPOSER_MODEL_CHOICES {
        output.pop();
    }
    output.insert(0, current.to_string());
}

fn is_likely_chat_model(model: &str) -> bool {
    let lower = model.to_ascii_lowercase();
    if [
        "embedding",
        "embed",
        "rerank",
        "moderation",
        "whisper",
        "transcribe",
        "tts",
        "speech",
        "audio",
        "image",
        "dall",
        "stable-diffusion",
    ]
    .iter()
    .any(|needle| lower.contains(needle))
    {
        return false;
    }
    [
        "gpt", "codex", "chat", "instruct", "turbo", "o1", "o3", "o4", "claude", "deepseek",
        "qwen", "qwq", "glm", "kimi", "moonshot", "gemini", "gemma", "llama", "mistral",
        "mixtral", "yi-", "doubao", "hunyuan", "ernie", "baichuan",
    ]
    .iter()
    .any(|needle| lower.contains(needle))
}

fn api_model_rank(model: &str) -> (u8, String) {
    let lower = model.to_ascii_lowercase();
    let group = if lower.contains("gpt-5.5") {
        0
    } else if lower.contains("gpt-5.4") {
        1
    } else if lower.contains("gpt-5.3") || lower.contains("codex") {
        2
    } else if lower.contains("gpt-5") {
        3
    } else if lower.contains("gpt-4") || lower.starts_with("o") {
        4
    } else if is_likely_chat_model(model) {
        5
    } else {
        9
    };
    (group, lower)
}
