const APP_NAME: &str = "Codex Desktop";
const APP_VERSION: &str = "0.1.0";
const DEFAULT_MODEL_PROVIDER_ID: &str = "api-key-provider";
const DEFAULT_WIRE_API: &str = "responses";
const DEFAULT_API_BASE_URL: &str = "";
const WECOM_WS_URL: &str = "wss://openws.work.weixin.qq.com";
const DEFAULT_WECOM_STREAM_INTERVAL_MS: u64 = 250;
const MIN_WECOM_STREAM_INTERVAL_MS: u64 = 120;
const DEFAULT_API_MODEL: &str = "";
const CHATGPT_ACCOUNT_MODELS: &[&str] = &["gpt-5.5", "gpt-5.4"];
const DEFAULT_THREAD_LIMIT: u64 = 60;
#[cfg(windows)]
const CREATE_NO_WINDOW: u32 = 0x08000000;
#[cfg(windows)]
const LANG_CHINESE: u16 = 0x04;
#[cfg(windows)]
const LANG_ENGLISH: u16 = 0x09;
static CURRENT_THEME: AtomicU8 = AtomicU8::new(0);
static WECOM_REQ_COUNTER: AtomicU64 = AtomicU64::new(1);

#[cfg(windows)]
#[link(name = "kernel32")]
unsafe extern "system" {
    fn GetUserDefaultUILanguage() -> u16;
}

pub(crate) fn now() -> u64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .unwrap_or(Duration::ZERO)
        .as_secs()
}

pub(crate) fn config_dir() -> PathBuf {
    dirs::config_dir()
        .unwrap_or_else(|| PathBuf::from("."))
        .join("codex-desktop")
}

pub(crate) fn data_dir() -> PathBuf {
    dirs::data_dir()
        .or_else(|| dirs::home_dir().map(|home| home.join(".local/share")))
        .unwrap_or_else(|| PathBuf::from("."))
        .join("codex-desktop")
}

pub(crate) fn isolated_agent_home_root(product: AgentProduct) -> PathBuf {
    product.home_root(&data_dir())
}

pub(crate) fn isolated_agent_home_for(
    product: AgentProduct,
    login_method: LoginAuthMethod,
) -> PathBuf {
    isolated_agent_home_root(product).join(login_method.codex_home_dir_name())
}

pub(crate) fn isolated_codex_home_root() -> PathBuf {
    isolated_agent_home_root(AgentProduct::Codex)
}

pub(crate) fn bootstrap_isolated_codex_home(codex_home: &Path, login_method: LoginAuthMethod) -> Result<()> {
    fs::create_dir_all(codex_home)?;
    migrate_legacy_auth_if_needed(codex_home, login_method)?;
    let _ = skills_settings::install_bundled_default_skills(codex_home);
    Ok(())
}

pub(crate) fn isolated_skills_dir_for_product(
    product: AgentProduct,
    login_method: LoginAuthMethod,
) -> PathBuf {
    skills_settings::skills_dir_for(&isolated_agent_home_for(product, login_method))
}

pub(crate) fn app_relative_path(parts: &[&str]) -> Option<PathBuf> {
    let exe = std::env::current_exe().ok()?;
    let mut path = exe.parent()?.to_path_buf();
    for part in parts {
        path.push(part);
    }
    Some(path)
}

pub(crate) fn migrate_legacy_auth_if_needed(codex_home: &Path, login_method: LoginAuthMethod) -> Result<()> {
    let target_auth = codex_home.join("auth.json");
    if target_auth.exists() {
        return Ok(());
    }
    let legacy_auth = isolated_codex_home_root().join("auth.json");
    if !legacy_auth.is_file() || legacy_auth == target_auth {
        return Ok(());
    }
    let should_copy = match login_method {
        LoginAuthMethod::ApiKey => auth_file_has_api_key(&legacy_auth),
        LoginAuthMethod::ChatGpt => auth_file_has_non_api_auth(&legacy_auth),
    };
    if should_copy {
        if let Some(parent) = target_auth.parent() {
            fs::create_dir_all(parent)?;
        }
        fs::copy(&legacy_auth, &target_auth)?;
        set_private_file_permissions(&target_auth);
    }
    Ok(())
}

pub(crate) fn ensure_isolated_auth_matches_method(
    codex_home: &Path,
    login_method: LoginAuthMethod,
) -> Result<()> {
    let isolated_auth = codex_home.join("auth.json");
    match login_method {
        LoginAuthMethod::ApiKey => {
            if auth_file_has_api_key(&isolated_auth) {
                return Ok(());
            }
            if isolated_auth.exists() {
                fs::remove_file(isolated_auth)?;
            }
        }
        LoginAuthMethod::ChatGpt => {
            if auth_file_has_api_key(&isolated_auth) {
                fs::remove_file(isolated_auth)?;
            }
        }
    }
    Ok(())
}

pub(crate) fn write_api_key_auth_file(codex_home: &Path, api_key: &str) -> Result<()> {
    let auth_path = codex_home.join("auth.json");
    if let Some(parent) = auth_path.parent() {
        fs::create_dir_all(parent)?;
    }
    let value = json!({
        "OPENAI_API_KEY": api_key.trim(),
        "auth_mode": "apikey"
    });
    fs::write(&auth_path, serde_json::to_vec_pretty(&value)?)?;
    set_private_file_permissions(&auth_path);
    Ok(())
}

#[cfg(unix)]
pub(crate) fn set_private_file_permissions(path: &Path) {
    let _ = fs::set_permissions(path, fs::Permissions::from_mode(0o600));
}

#[cfg(not(unix))]
pub(crate) fn set_private_file_permissions(_path: &Path) {}

pub(crate) fn auth_file_has_api_key(path: &Path) -> bool {
    let Ok(text) = fs::read_to_string(path) else {
        return false;
    };
    let Ok(value) = serde_json::from_str::<Value>(&text) else {
        return false;
    };
    value
        .get("OPENAI_API_KEY")
        .and_then(Value::as_str)
        .is_some_and(|key| !key.trim().is_empty())
}

pub(crate) fn auth_file_has_non_api_auth(path: &Path) -> bool {
    let Ok(text) = fs::read_to_string(path) else {
        return false;
    };
    let Ok(value) = serde_json::from_str::<Value>(&text) else {
        return false;
    };
    !auth_file_has_api_key(path)
        && match &value {
            Value::Object(object) => !object.is_empty(),
            Value::Array(items) => !items.is_empty(),
            _ => false,
        }
}

pub(crate) fn settings_path() -> PathBuf {
    config_dir().join("settings.json")
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(default)]
pub(crate) struct Settings {
    agent_product: AgentProduct,
    login_method: LoginAuthMethod,
    model: String,
    reasoning_effort: ReasoningEffort,
    service_tier: ServiceTier,
    collaboration_mode: Option<String>,
    follow_up_mode: FollowUpMode,
    composer_enter_behavior: ComposerEnterBehavior,
    review_delivery: ReviewDeliveryMode,
    locale_override: LocaleOverride,
    cli_executable: String,
    open_on_startup: bool,
    run_codex_in_wsl: bool,
    composer_height: f32,
    cwd: String,
    approval_policy: ApprovalPolicy,
    sandbox_mode: SandboxMode,
    api_base_url: String,
    language: Language,
    theme_mode: ThemeMode,
    persona_tone: PersonaTone,
    custom_instructions: String,
    memory_enabled: bool,
    memory_skip_tool_chats: bool,
    desktop_notifications: bool,
    prevent_sleep: bool,
    auto_context_on: bool,
    context_panel_open: bool,
}

impl Default for Settings {
    fn default() -> Self {
        Self {
            agent_product: AgentProduct::Codex,
            login_method: LoginAuthMethod::ApiKey,
            model: DEFAULT_API_MODEL.to_string(),
            reasoning_effort: ReasoningEffort::Medium,
            service_tier: ServiceTier::Standard,
            collaboration_mode: None,
            follow_up_mode: FollowUpMode::Queue,
            composer_enter_behavior: ComposerEnterBehavior::Enter,
            review_delivery: ReviewDeliveryMode::Inline,
            locale_override: LocaleOverride::Auto,
            cli_executable: String::new(),
            open_on_startup: false,
            run_codex_in_wsl: false,
            composer_height: 148.0,
            cwd: std::env::current_dir()
                .unwrap_or_else(|_| dirs::home_dir().unwrap_or_else(|| PathBuf::from(".")))
                .display()
                .to_string(),
            approval_policy: ApprovalPolicy::OnRequest,
            sandbox_mode: SandboxMode::WorkspaceWrite,
            api_base_url: DEFAULT_API_BASE_URL.to_string(),
            language: detect_preferred_language(),
            theme_mode: ThemeMode::Dark,
            persona_tone: PersonaTone::Friendly,
            custom_instructions: String::new(),
            memory_enabled: true,
            memory_skip_tool_chats: false,
            desktop_notifications: false,
            prevent_sleep: false,
            auto_context_on: true,
            context_panel_open: false,
        }
    }
}

#[derive(Debug, Default, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub(crate) enum LoginAuthMethod {
    #[default]
    ApiKey,
    ChatGpt,
}

impl LoginAuthMethod {
    fn codex_home_dir_name(self) -> &'static str {
        match self {
            Self::ApiKey => "api-key",
            Self::ChatGpt => "chatgpt-account",
        }
    }

    fn route_state_file_name(self) -> &'static str {
        match self {
            Self::ApiKey => "wecom-routes-api-key.json",
            Self::ChatGpt => "wecom-routes-chatgpt-account.json",
        }
    }

    fn supports_account_usage(self) -> bool {
        matches!(self, Self::ChatGpt)
    }

    fn label(self, language: Language) -> &'static str {
        match (language, self) {
            (Language::Zh, LoginAuthMethod::ApiKey) => "API Key",
            (Language::En, LoginAuthMethod::ApiKey) => "API key",
            (Language::Zh, LoginAuthMethod::ChatGpt) => "ChatGPT 账号",
            (Language::En, LoginAuthMethod::ChatGpt) => "ChatGPT account",
        }
    }
}

#[derive(Debug, Default, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub(crate) enum ServiceTier {
    #[default]
    Standard,
    Fast,
}

impl ServiceTier {
    fn as_config(self) -> &'static str {
        match self {
            Self::Standard => "standard",
            Self::Fast => "fast",
        }
    }

    fn as_protocol_value(self) -> Value {
        match self {
            Self::Standard => Value::Null,
            Self::Fast => Value::String("fast".to_string()),
        }
    }

    fn label(self, language: Language) -> &'static str {
        match (language, self) {
            (Language::Zh, ServiceTier::Standard) => "标准速度",
            (Language::Zh, ServiceTier::Fast) => "快速",
            (Language::En, ServiceTier::Standard) => "Standard",
            (Language::En, ServiceTier::Fast) => "Fast",
        }
    }

    fn description(self, language: Language) -> &'static str {
        match (language, self) {
            (Language::Zh, ServiceTier::Standard) => "默认速度，正常用量",
            (Language::Zh, ServiceTier::Fast) => "约 1.5 倍速度，用量增加",
            (Language::En, ServiceTier::Standard) => "Default speed, normal usage",
            (Language::En, ServiceTier::Fast) => "1.5x speed, increased usage",
        }
    }
}

#[derive(Debug, Default, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub(crate) enum FollowUpMode {
    #[default]
    Queue,
    Steer,
    Interrupt,
}

impl FollowUpMode {
    fn label(self, language: Language) -> &'static str {
        match (language, self) {
            (Language::Zh, FollowUpMode::Queue) => "排队",
            (Language::Zh, FollowUpMode::Steer) => "追问",
            (Language::Zh, FollowUpMode::Interrupt) => "中断后发送",
            (Language::En, FollowUpMode::Queue) => "Queue",
            (Language::En, FollowUpMode::Steer) => "Steer",
            (Language::En, FollowUpMode::Interrupt) => "Interrupt",
        }
    }
}

#[derive(Debug, Default, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub(crate) enum ComposerEnterBehavior {
    #[default]
    Enter,
    CmdIfMultiline,
}

impl ComposerEnterBehavior {
    fn label(self, language: Language) -> &'static str {
        match (language, self) {
            (Language::Zh, ComposerEnterBehavior::Enter) => "Enter 发送",
            (Language::Zh, ComposerEnterBehavior::CmdIfMultiline) => "Cmd/Ctrl+Enter",
            (Language::En, ComposerEnterBehavior::Enter) => "Enter sends",
            (Language::En, ComposerEnterBehavior::CmdIfMultiline) => "Cmd/Ctrl+Enter",
        }
    }
}

#[derive(Debug, Default, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub(crate) enum ReasoningEffort {
    Low,
    #[default]
    Medium,
    High,
    XHigh,
}

impl ReasoningEffort {
    fn as_protocol(self) -> &'static str {
        match self {
            ReasoningEffort::Low => "low",
            ReasoningEffort::Medium => "medium",
            ReasoningEffort::High => "high",
            ReasoningEffort::XHigh => "xhigh",
        }
    }

    fn from_protocol(value: &str) -> Option<Self> {
        match value {
            "low" => Some(Self::Low),
            "medium" => Some(Self::Medium),
            "high" => Some(Self::High),
            "xhigh" => Some(Self::XHigh),
            _ => None,
        }
    }

    fn label(self, language: Language) -> &'static str {
        match (language, self) {
            (Language::Zh, ReasoningEffort::Low) => "低",
            (Language::Zh, ReasoningEffort::Medium) => "中等",
            (Language::Zh, ReasoningEffort::High) => "高",
            (Language::Zh, ReasoningEffort::XHigh) => "超高",
            (Language::En, ReasoningEffort::Low) => "Low",
            (Language::En, ReasoningEffort::Medium) => "Medium",
            (Language::En, ReasoningEffort::High) => "High",
            (Language::En, ReasoningEffort::XHigh) => "XHigh",
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub(crate) enum Language {
    Zh,
    En,
}

#[derive(Debug, Default, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub(crate) enum LocaleOverride {
    #[default]
    Auto,
    Zh,
    En,
}

impl LocaleOverride {
    fn label(self, language: Language) -> &'static str {
        match (language, self) {
            (Language::Zh, Self::Auto) => "自动检测",
            (Language::Zh, Self::Zh) => "中文（中国）",
            (Language::Zh, Self::En) => "English",
            (Language::En, Self::Auto) => "Auto detect",
            (Language::En, Self::Zh) => "Chinese (China)",
            (Language::En, Self::En) => "English",
        }
    }

    fn vscode_value(self) -> &'static str {
        match self {
            Self::Auto => "null",
            Self::Zh => "zh-CN",
            Self::En => "en-US",
        }
    }

    fn resolved_language(self) -> Language {
        match self {
            Self::Auto => detect_preferred_language(),
            Self::Zh => Language::Zh,
            Self::En => Language::En,
        }
    }
}

pub(crate) fn detect_preferred_language() -> Language {
    ["LC_ALL", "LC_MESSAGES", "LANGUAGE", "LANG"]
        .iter()
        .filter_map(|key| std::env::var(key).ok())
        .map(|value| value.trim().to_ascii_lowercase())
        .filter(|value| !value.is_empty())
        .find_map(|locale| language_from_locale(&locale))
        .or_else(windows_preferred_language)
        .unwrap_or(Language::En)
}

pub(crate) fn language_from_locale(locale: &str) -> Option<Language> {
    if locale.starts_with("zh") {
        Some(Language::Zh)
    } else if locale.starts_with("en") {
        Some(Language::En)
    } else {
        None
    }
}

#[cfg(windows)]
pub(crate) fn windows_preferred_language() -> Option<Language> {
    let language_id = unsafe { GetUserDefaultUILanguage() };
    match language_id & 0x03ff {
        LANG_CHINESE => Some(Language::Zh),
        LANG_ENGLISH => Some(Language::En),
        _ => None,
    }
}

#[cfg(not(windows))]
pub(crate) fn windows_preferred_language() -> Option<Language> {
    None
}
