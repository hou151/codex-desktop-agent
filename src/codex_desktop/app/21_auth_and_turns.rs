pub(crate) fn turn_id_from_result(result: &Value) -> Option<String> {
    result
        .get("turn")
        .and_then(|turn| turn.get("id"))
        .and_then(Value::as_str)
        .map(str::to_string)
}

pub(crate) fn load_settings() -> Settings {
    let raw_settings = fs::read_to_string(settings_path()).ok();
    let needs_context_migration = raw_settings
        .as_deref()
        .map(|raw| !raw.contains("\"auto_context_on\""))
        .unwrap_or(false);
    let needs_api_migration = raw_settings
        .as_deref()
        .map(|raw| !raw.contains("\"api_base_url\""))
        .unwrap_or(false);
    let needs_locale_migration = raw_settings
        .as_deref()
        .map(|raw| !raw.contains("\"locale_override\""))
        .unwrap_or(false);
    let mut settings: Settings = raw_settings
        .as_deref()
        .and_then(|raw| serde_json::from_str(raw).ok())
        .unwrap_or_default();
    if needs_context_migration {
        settings.auto_context_on = true;
        settings.context_panel_open = false;
    }
    if needs_locale_migration {
        settings.locale_override = match settings.language {
            Language::Zh => LocaleOverride::Zh,
            Language::En => LocaleOverride::En,
        };
    }
    let previous_api_base_url = settings.api_base_url.clone();
    normalize_settings(&mut settings);
    if needs_context_migration
        || needs_api_migration
        || needs_locale_migration
        || previous_api_base_url != settings.api_base_url
    {
        let _ = save_settings(&settings);
    }
    settings
}

pub(crate) fn normalize_settings(settings: &mut Settings) {
    if (settings.composer_height - 236.0).abs() < 1.0
        || (settings.composer_height - 198.0).abs() < 1.0
    {
        settings.composer_height = 148.0;
    }
    settings.composer_height = settings.composer_height.clamp(136.0, 560.0);
    settings.api_base_url = normalize_api_base_url(&settings.api_base_url);
    settings.cli_executable = settings.cli_executable.trim().to_string();
    settings.language = settings.locale_override.resolved_language();
    settings.model = settings.model.trim().to_string();
    if settings.login_method == LoginAuthMethod::ChatGpt
        && !CHATGPT_ACCOUNT_MODELS.contains(&settings.model.as_str())
    {
        settings.model = CHATGPT_ACCOUNT_MODELS
            .first()
            .copied()
            .unwrap_or(DEFAULT_API_MODEL)
            .to_string();
    }
    if settings.login_method != LoginAuthMethod::ChatGpt {
        settings.service_tier = ServiceTier::Standard;
    }
}

pub(crate) fn save_settings(settings: &Settings) -> Result<()> {
    fs::create_dir_all(config_dir())?;
    fs::write(settings_path(), serde_json::to_vec_pretty(settings)?)?;
    Ok(())
}

pub(crate) fn cleaned_cwd(cwd: &str) -> String {
    let trimmed = cwd.trim();
    if trimmed.is_empty() {
        std::env::current_dir()
            .unwrap_or_else(|_| dirs::home_dir().unwrap_or_else(|| PathBuf::from(".")))
            .display()
            .to_string()
    } else {
        expand_tilde(trimmed).display().to_string()
    }
}

pub(crate) fn expand_tilde(path: &str) -> PathBuf {
    if let Some(rest) = path.strip_prefix("~/") {
        if let Some(home) = dirs::home_dir() {
            return home.join(rest);
        }
    }
    PathBuf::from(path)
}

pub(crate) fn messages_from_turns(turns: &[Value]) -> Vec<Message> {
    let mut messages = Vec::new();
    for turn in turns {
        let Some(items) = turn.get("items").and_then(Value::as_array) else {
            continue;
        };
        for item in items {
            if let Some(message) = message_from_item(item) {
                messages.push(message);
            }
        }
    }
    messages
}

pub(crate) fn message_from_item(item: &Value) -> Option<Message> {
    let item_id = item.get("id").and_then(Value::as_str).map(str::to_string);
    match item.get("type").and_then(Value::as_str)? {
        "userMessage" => {
            let text = user_input_text(item.get("content"))?;
            if text.trim().is_empty() {
                None
            } else {
                Some(Message::new(Role::User, text).with_item_id(item_id))
            }
        }
        "agentMessage" => {
            let text = item.get("text").and_then(Value::as_str)?.to_string();
            if text.trim().is_empty() {
                None
            } else {
                Some(Message::new(Role::Assistant, text).with_item_id(item_id))
            }
        }
        "plan" | "reasoning" | "commandExecution" | "fileChange" | "mcpToolCall"
        | "dynamicToolCall" | "contextCompaction" | "enteredReviewMode" | "exitedReviewMode" => {
            None
        }
        _ => None,
    }
}

pub(crate) fn user_input_text(value: Option<&Value>) -> Option<String> {
    let mut parts = Vec::new();
    for item in value?.as_array()? {
        match item.get("type").and_then(Value::as_str) {
            Some("text") => {
                if let Some(text) = item.get("text").and_then(Value::as_str) {
                    parts.push(text.to_string());
                }
            }
            Some("image") => parts.push("[image]".to_string()),
            Some("localImage") => {
                let path = item.get("path").and_then(Value::as_str).unwrap_or("");
                parts.push(format!("[image: {path}]"));
            }
            Some("mention") => {
                let name = item
                    .get("name")
                    .and_then(Value::as_str)
                    .unwrap_or("mention");
                let path = item.get("path").and_then(Value::as_str).unwrap_or("");
                parts.push(format!("@{name} {path}"));
            }
            Some("skill") => {
                let name = item.get("name").and_then(Value::as_str).unwrap_or("skill");
                parts.push(format!("${name}"));
            }
            _ => {}
        }
    }
    Some(sanitize_user_display_text(&parts.join("\n")))
}

pub(crate) fn user_input_items(input: &PendingUserInput, cwd: &str) -> Value {
    let mut items = Vec::new();
    let text = composed_user_text(input, cwd);
    if !text.trim().is_empty() {
        items.push(json!({
            "type": "text",
            "text": text,
            "text_elements": []
        }));
    }
    for path in input
        .image_paths
        .iter()
        .filter(|path| !path.trim().is_empty())
    {
        items.push(json!({
            "type": "localImage",
            "path": make_absolute_path(&cleaned_cwd(cwd), path).display().to_string()
        }));
    }
    Value::Array(items)
}

pub(crate) fn composed_user_text(input: &PendingUserInput, cwd: &str) -> String {
    let mut sections = Vec::new();
    if !input.text.trim().is_empty() {
        sections.push(input.text.clone());
    }
    if let Some(custom) = input
        .custom_instructions
        .as_deref()
        .filter(|custom| !custom.trim().is_empty())
    {
        sections.push(format!(
            "Codex Desktop custom instructions:\n```text\n{}\n```",
            truncate_chars(custom, 12_000)
        ));
    }
    if let Some(context) = input
        .workspace_context
        .as_deref()
        .filter(|context| !context.trim().is_empty())
    {
        sections.push(format!(
            "Included workspace context:\n```text\n{}\n```",
            truncate_chars(context, 30_000)
        ));
    }
    if !input.file_paths.is_empty() {
        sections.push(attached_files_text(&input.file_paths, cwd));
    }
    sections
        .into_iter()
        .filter(|section| !section.trim().is_empty())
        .collect::<Vec<_>>()
        .join("\n\n")
}

pub(crate) fn sanitize_user_display_text(text: &str) -> String {
    let text = text
        .split("\n\n企业微信远程回复要求：")
        .next()
        .unwrap_or(text);
    let mut lines = Vec::new();
    let mut iter = text.lines().peekable();
    while let Some(line) = iter.next() {
        if line.trim() == "Codex Desktop custom instructions:" {
            if iter
                .peek()
                .map(|next| next.trim_start().starts_with("```"))
                .unwrap_or(false)
            {
                let _ = iter.next();
                for skipped in iter.by_ref() {
                    if skipped.trim_start().starts_with("```") {
                        break;
                    }
                }
            }
            continue;
        }
        if line.trim() == "Included workspace context:" {
            if iter
                .peek()
                .map(|next| next.trim_start().starts_with("```"))
                .unwrap_or(false)
            {
                let _ = iter.next();
                for skipped in iter.by_ref() {
                    if skipped.trim_start().starts_with("```") {
                        break;
                    }
                }
            }
            continue;
        }
        lines.push(line);
    }
    collapse_blank_lines(&lines.join("\n")).trim().to_string()
}

pub(crate) fn collapse_blank_lines(text: &str) -> String {
    let mut collapsed = Vec::new();
    let mut previous_blank = false;
    for line in text.lines() {
        let blank = line.trim().is_empty();
        if blank && previous_blank {
            continue;
        }
        collapsed.push(line);
        previous_blank = blank;
    }
    collapsed.join("\n")
}

pub(crate) fn attached_files_text(paths: &[String], cwd: &str) -> String {
    let cwd = cleaned_cwd(cwd);
    let mut sections = vec!["Attached files:".to_string()];
    for path in paths.iter().take(8) {
        let absolute = make_absolute_path(&cwd, path);
        let display_path = absolute.display().to_string();
        let body = match fs::metadata(&absolute) {
            Ok(metadata) if metadata.len() > 512_000 => {
                format!("File is too large to inline ({} bytes).", metadata.len())
            }
            Ok(_) => match fs::read(&absolute) {
                Ok(bytes) => truncate_chars(&String::from_utf8_lossy(&bytes), 80_000),
                Err(err) => format!("Could not read file: {err}"),
            },
            Err(err) => format!("Could not stat file: {err}"),
        };
        sections.push(format!("File: {display_path}\n```text\n{body}\n```"));
    }
    if paths.len() > 8 {
        sections.push(format!("{} additional files omitted.", paths.len() - 8));
    }
    sections.join("\n\n")
}

pub(crate) fn string_array(value: Option<&Value>) -> Option<Vec<String>> {
    Some(
        value?
            .as_array()?
            .iter()
            .filter_map(|item| item.as_str().map(str::to_string))
            .collect(),
    )
}

pub(crate) fn send_desktop_notification(title: &str, body: &str) {
    #[cfg(target_os = "linux")]
    {
        let _ = Command::new("notify-send")
            .arg(title)
            .arg(body)
            .stdin(Stdio::null())
            .stdout(Stdio::null())
            .stderr(Stdio::null())
            .spawn();
    }
    #[cfg(not(target_os = "linux"))]
    {
        let _ = (title, body);
    }
}

pub(crate) fn validate_api_key(
    api_key: &str,
    api_base_url: &str,
    model: &str,
) -> Result<ApiKeyValidationSuccess, ApiKeyValidationError> {
    let models = fetch_api_models(api_key, api_base_url)?;
    if models.is_empty() {
        return Err(ApiKeyValidationError::Unavailable {
            status: 200,
            message: "API 地址没有返回可用模型列表，请确认该地址兼容 OpenAI /models 接口。"
                .to_string(),
        });
    }
    let selected_model = select_validation_model(model, &models);
    let url = responses_validation_url(api_base_url)?;
    let client = reqwest::blocking::Client::builder()
        .timeout(Duration::from_secs(12))
        .user_agent(format!("{APP_NAME}/{APP_VERSION}"))
        .build()
        .map_err(|err| ApiKeyValidationError::Network(err.to_string()))?;
    let response = client
        .post(url)
        .bearer_auth(api_key)
        .json(&json!({
            "model": selected_model,
            "input": "ping",
            "max_output_tokens": 1,
            "stream": false
        }))
        .header("Accept", "application/json")
        .send()
        .map_err(|err| ApiKeyValidationError::Network(err.to_string()))?;
    let status = response.status();
    if status.is_success() {
        return Ok(ApiKeyValidationSuccess {
            models,
            selected_model,
        });
    }
    let status_code = status.as_u16();
    let message = response
        .text()
        .ok()
        .map(|body| api_error_message(&body))
        .filter(|message| !message.trim().is_empty())
        .unwrap_or_else(|| status.to_string());
    if status_code == 401 || status_code == 403 || looks_like_auth_error(&message) {
        Err(ApiKeyValidationError::Invalid(message))
    } else {
        Err(ApiKeyValidationError::Unavailable {
            status: status_code,
            message,
        })
    }
}

pub(crate) fn fetch_api_models(
    api_key: &str,
    api_base_url: &str,
) -> Result<Vec<String>, ApiKeyValidationError> {
    let client = reqwest::blocking::Client::builder()
        .timeout(Duration::from_secs(12))
        .user_agent(format!("{APP_NAME}/{APP_VERSION}"))
        .build()
        .map_err(|err| ApiKeyValidationError::Network(err.to_string()))?;
    let mut last_failure = None;
    for url in model_list_candidate_urls(api_base_url)? {
        let response = match client
            .get(url)
            .bearer_auth(api_key)
            .header("Accept", "application/json")
            .send()
        {
            Ok(response) => response,
            Err(err) => {
                last_failure = Some(ApiKeyValidationError::Network(err.to_string()));
                continue;
            }
        };
        let status = response.status();
        let body = response.text().unwrap_or_default();
        let message = api_error_message(&body);
        if status.as_u16() == 401 || status.as_u16() == 403 || looks_like_auth_error(&message) {
            return Err(ApiKeyValidationError::Invalid(message));
        }
        if status.is_success() {
            let models = parse_model_ids(&body);
            if !models.is_empty() {
                return Ok(models);
            }
        } else {
            last_failure = Some(ApiKeyValidationError::Unavailable {
                status: status.as_u16(),
                message,
            });
        }
    }
    match last_failure {
        Some(ApiKeyValidationError::Invalid(message)) => {
            Err(ApiKeyValidationError::Invalid(message))
        }
        _ => Ok(Vec::new()),
    }
}

pub(crate) fn model_list_candidate_urls(
    api_base_url: &str,
) -> Result<Vec<reqwest::Url>, ApiKeyValidationError> {
    let base = normalize_api_base_url(api_base_url);
    if base.is_empty() {
        return Err(ApiKeyValidationError::Network(
            "请输入插件访问 URL 或 API 地址。".to_string(),
        ));
    }
    let candidates = if base.ends_with("/v1") {
        vec![format!("{base}/models")]
    } else {
        vec![
            format!("{base}/models"),
            format!("{base}/v1/models"),
            format!("{base}/openai/v1/models"),
        ]
    };
    candidates
        .into_iter()
        .map(|url| {
            reqwest::Url::parse(&url)
                .map_err(|err| ApiKeyValidationError::Network(format!("API 地址无效: {err}")))
        })
        .collect()
}

pub(crate) fn parse_model_ids(body: &str) -> Vec<String> {
    let Ok(value) = serde_json::from_str::<Value>(body) else {
        return Vec::new();
    };
    let mut models = Vec::new();
    collect_model_ids(&value, &mut models);
    let mut seen = HashSet::new();
    models.retain(|model| seen.insert(model.clone()));
    models
}

pub(crate) fn collect_model_ids(value: &Value, models: &mut Vec<String>) {
    match value {
        Value::Array(items) => {
            for item in items {
                collect_model_ids(item, models);
            }
        }
        Value::String(id) if is_probable_model_id(id) => models.push(id.to_string()),
        Value::Object(map) => {
            if let Some(id) = map
                .get("model")
                .and_then(Value::as_str)
                .or_else(|| map.get("id").and_then(Value::as_str))
                .or_else(|| map.get("slug").and_then(Value::as_str))
                .or_else(|| map.get("name").and_then(Value::as_str))
            {
                if is_probable_model_id(id) {
                    models.push(id.to_string());
                }
            }
            for key in ["data", "models", "items"] {
                if let Some(nested) = map.get(key) {
                    collect_model_ids(nested, models);
                }
            }
        }
        _ => {}
    }
}

pub(crate) fn is_probable_model_id(id: &str) -> bool {
    let id = id.trim();
    !id.is_empty()
        && !id.contains('/')
        && !id.contains(' ')
        && !id.starts_with("http")
        && id.len() <= 96
}

pub(crate) fn select_validation_model(current: &str, models: &[String]) -> String {
    if models.is_empty() || models.iter().any(|model| model == current) {
        return current.to_string();
    }
    models
        .iter()
        .find(|model| model.as_str() == DEFAULT_API_MODEL)
        .or_else(|| models.first())
        .cloned()
        .unwrap_or_else(|| current.to_string())
}

pub(crate) fn responses_validation_url(api_base_url: &str) -> Result<reqwest::Url, ApiKeyValidationError> {
    let mut endpoint = normalize_api_base_url(api_base_url);
    if endpoint.is_empty() {
        return Err(ApiKeyValidationError::Network(
            "请输入插件访问 URL 或 API 地址。".to_string(),
        ));
    }
    if !endpoint.ends_with("/responses") {
        endpoint.push_str("/responses");
    }
    reqwest::Url::parse(&endpoint)
        .map_err(|err| ApiKeyValidationError::Network(format!("API 地址无效: {err}")))
}

pub(crate) fn api_error_message(body: &str) -> String {
    serde_json::from_str::<Value>(body)
        .ok()
        .and_then(|value| {
            value
                .get("error")
                .and_then(|error| error.get("message"))
                .and_then(Value::as_str)
                .or_else(|| value.get("message").and_then(Value::as_str))
                .map(str::to_string)
        })
        .unwrap_or_else(|| truncate_chars(body.trim(), 180))
}

pub(crate) fn looks_like_auth_error(message: &str) -> bool {
    let lower = message.to_ascii_lowercase();
    lower.contains("invalid api key")
        || lower.contains("incorrect api key")
        || lower.contains("unauthorized")
        || lower.contains("forbidden")
        || lower.contains("authentication")
        || lower.contains("permission denied")
        || lower.contains("api key")
            && (lower.contains("invalid")
                || lower.contains("expired")
                || lower.contains("denied")
                || lower.contains("unauthorized"))
}

pub(crate) fn api_key_validation_error_message(language: Language, error: &ApiKeyValidationError) -> String {
    match (language, error) {
        (Language::Zh, ApiKeyValidationError::Invalid(message)) => {
            if message.trim().is_empty() {
                "API Key 无效或已被拒绝，请检查后重试。".to_string()
            } else {
                format!("API Key 无效或已被拒绝：{message}")
            }
        }
        (Language::En, ApiKeyValidationError::Invalid(message)) => {
            if message.trim().is_empty() {
                "The API key is invalid or was rejected. Check it and try again.".to_string()
            } else {
                format!("The API key is invalid or was rejected: {message}")
            }
        }
        (Language::Zh, ApiKeyValidationError::Unavailable { status, message }) => {
            format!("API Key 已连通，但当前不可用（HTTP {status}）：{message}")
        }
        (Language::En, ApiKeyValidationError::Unavailable { status, message }) => {
            format!("The API key connected, but is not currently usable (HTTP {status}): {message}")
        }
        (Language::Zh, ApiKeyValidationError::Network(message)) => {
            format!("无法连接 API 地址验证 API Key：{message}")
        }
        (Language::En, ApiKeyValidationError::Network(message)) => {
            format!("Could not reach the API endpoint to validate the API key: {message}")
        }
    }
}

pub(crate) fn summarize_token_usage(value: Option<&Value>) -> String {
    let Some(usage) = value else {
        return "tokens: unknown".to_string();
    };
    let total = usage.get("total").unwrap_or(usage);
    let context = usage
        .get("last")
        .or_else(|| usage.get("lastTokenUsage"))
        .unwrap_or(total);
    let context_tokens = context
        .get("totalTokens")
        .and_then(Value::as_u64)
        .or_else(|| context.get("inputTokens").and_then(Value::as_u64))
        .unwrap_or(0);
    let total_tokens = total
        .get("totalTokens")
        .and_then(Value::as_u64)
        .unwrap_or(0);
    let input = total
        .get("inputTokens")
        .and_then(Value::as_u64)
        .unwrap_or(0);
    let output = total
        .get("outputTokens")
        .and_then(Value::as_u64)
        .unwrap_or(0);
    let window = usage
        .get("modelContextWindow")
        .and_then(Value::as_u64)
        .map(|window| format!("/{window}"))
        .unwrap_or_default();
    let display_tokens = if context_tokens == 0 {
        total_tokens
    } else {
        context_tokens
    };
    format!("tokens: {display_tokens}{window} in {input} out {output}")
}

#[allow(dead_code)]
pub(crate) fn estimate_thread_context_tokens(thread: &CodexThread) -> u64 {
    let chars = thread
        .messages
        .iter()
        .filter(|message| message.visible_in_chat())
        .map(|message| message.content.chars().count() as u64)
        .sum::<u64>();
    chars.div_ceil(4).max((!thread.messages.is_empty()) as u64)
}

pub(crate) fn selected_thread_needs_resume(
    thread_id: &str,
    thread_loaded: Option<bool>,
    resumed_threads: &HashSet<String>,
) -> bool {
    !resumed_threads.contains(thread_id) || !thread_loaded.unwrap_or(false)
}

#[allow(dead_code)]
pub(crate) fn parse_context_usage_summary(summary: &str) -> Option<ContextUsage> {
    let head = summary
        .strip_prefix("tokens: ")?
        .split_whitespace()
        .next()?;
    if head == "unknown" {
        return None;
    }
    let (used, total) = if let Some((used, total)) = head.split_once('/') {
        (used.parse::<u64>().ok()?, total.parse::<u64>().unwrap_or(0))
    } else {
        (head.parse::<u64>().ok()?, 0)
    };
    Some(ContextUsage {
        used_tokens: used,
        total_tokens: total,
        has_live_data: true,
    })
}

pub(crate) fn rate_limit_display_from_value(value: &Value, language: Language) -> Option<RateLimitDisplay> {
    let mut windows = Vec::new();
    collect_rate_limit_windows(value, &mut windows);
    let display_windows = rate_limit_display_windows(&windows);
    let best = display_windows.iter().min_by(|left, right| {
        left.remaining_percent
            .partial_cmp(&right.remaining_percent)
            .unwrap_or(std::cmp::Ordering::Equal)
    })?;
    let window_summary = quota_window_summary(&display_windows);
    let label = match language {
        Language::Zh => format!("{} {}", language.tr("quota_remaining"), window_summary),
        Language::En => format!("{} {}", language.tr("quota_remaining"), window_summary),
    };
    Some(RateLimitDisplay {
        label,
        remaining_percent: best.remaining_percent,
        windows: display_windows,
    })
}

pub(crate) fn rate_limit_display_windows(windows: &[RateLimitWindowInfo]) -> Vec<RateLimitWindowInfo> {
    const FIVE_HOUR_TARGET: u64 = 300;
    const WEEKLY_TARGET: u64 = 10_080;
    const DAY_MINUTES: u64 = 1_440;

    let mut selected = Vec::new();
    if let Some(primary) = select_rate_limit_window(
        windows,
        |window| {
            window
                .window_minutes
                .is_some_and(|minutes| minutes < DAY_MINUTES)
        },
        FIVE_HOUR_TARGET,
    ) {
        selected.push(primary);
    }
    if let Some(weekly) = select_rate_limit_window(
        windows,
        |window| {
            window
                .window_minutes
                .is_some_and(|minutes| minutes >= DAY_MINUTES)
        },
        WEEKLY_TARGET,
    ) {
        selected.push(weekly);
    }
    if selected.is_empty() {
        if let Some(window) = windows.iter().min_by(|left, right| {
            left.remaining_percent
                .partial_cmp(&right.remaining_percent)
                .unwrap_or(std::cmp::Ordering::Equal)
        }) {
            selected.push(window.clone());
        }
    }
    selected.sort_by_key(|window| window.window_minutes.unwrap_or(u64::MAX));
    selected
}

pub(crate) fn select_rate_limit_window<F>(
    windows: &[RateLimitWindowInfo],
    include: F,
    target_minutes: u64,
) -> Option<RateLimitWindowInfo>
where
    F: Fn(&RateLimitWindowInfo) -> bool,
{
    windows
        .iter()
        .filter(|window| include(window))
        .min_by(|left, right| compare_rate_limit_window(left, right, target_minutes))
        .cloned()
}

pub(crate) fn compare_rate_limit_window(
    left: &RateLimitWindowInfo,
    right: &RateLimitWindowInfo,
    target_minutes: u64,
) -> std::cmp::Ordering {
    let left_minutes = left.window_minutes.unwrap_or(u64::MAX);
    let right_minutes = right.window_minutes.unwrap_or(u64::MAX);
    left_minutes
        .abs_diff(target_minutes)
        .cmp(&right_minutes.abs_diff(target_minutes))
        .then_with(|| {
            left.remaining_percent
                .partial_cmp(&right.remaining_percent)
                .unwrap_or(std::cmp::Ordering::Equal)
        })
        .then_with(|| right_minutes.cmp(&left_minutes))
        .then_with(|| left.name.cmp(&right.name))
}
