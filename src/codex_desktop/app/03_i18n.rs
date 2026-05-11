#[derive(Debug, Default, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub(crate) enum ThemeMode {
    #[default]
    Dark,
    Light,
}

impl ThemeMode {
    fn label(self, language: Language) -> &'static str {
        match (language, self) {
            (Language::Zh, ThemeMode::Dark) => "黑色",
            (Language::Zh, ThemeMode::Light) => "白色",
            (Language::En, ThemeMode::Dark) => "Dark",
            (Language::En, ThemeMode::Light) => "Light",
        }
    }
}

#[derive(Debug, Default, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub(crate) enum PersonaTone {
    Concise,
    #[default]
    Friendly,
    Professional,
    Direct,
}

impl PersonaTone {
    fn label(self, language: Language) -> &'static str {
        match (language, self) {
            (Language::Zh, PersonaTone::Concise) => "简洁",
            (Language::Zh, PersonaTone::Friendly) => "亲和",
            (Language::Zh, PersonaTone::Professional) => "专业",
            (Language::Zh, PersonaTone::Direct) => "直接",
            (Language::En, PersonaTone::Concise) => "Concise",
            (Language::En, PersonaTone::Friendly) => "Friendly",
            (Language::En, PersonaTone::Professional) => "Professional",
            (Language::En, PersonaTone::Direct) => "Direct",
        }
    }

    fn instruction(self) -> &'static str {
        match self {
            PersonaTone::Concise => {
                "Use a concise tone. Prefer short, direct answers and avoid unnecessary detail."
            }
            PersonaTone::Friendly => {
                "Use a warm, approachable tone while staying precise and useful."
            }
            PersonaTone::Professional => {
                "Use a polished professional tone. Be structured, careful, and implementation-focused."
            }
            PersonaTone::Direct => {
                "Use a direct tone. Lead with the answer, then include only the context needed to act."
            }
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub(crate) enum ApprovalPolicy {
    OnRequest,
    OnFailure,
    Never,
}

impl ApprovalPolicy {
    fn as_protocol(self) -> &'static str {
        match self {
            ApprovalPolicy::OnRequest => "on-request",
            ApprovalPolicy::OnFailure => "on-failure",
            ApprovalPolicy::Never => "never",
        }
    }

    fn label(self, language: Language) -> &'static str {
        match (language, self) {
            (Language::Zh, ApprovalPolicy::OnRequest) => "需要时询问",
            (Language::Zh, ApprovalPolicy::OnFailure) => "失败时询问",
            (Language::Zh, ApprovalPolicy::Never) => "从不询问",
            (Language::En, ApprovalPolicy::OnRequest) => "Ask",
            (Language::En, ApprovalPolicy::OnFailure) => "On failure",
            (Language::En, ApprovalPolicy::Never) => "Never",
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub(crate) enum SandboxMode {
    WorkspaceWrite,
    ReadOnly,
    DangerFullAccess,
}

impl SandboxMode {
    fn as_protocol(self) -> &'static str {
        match self {
            SandboxMode::WorkspaceWrite => "workspace-write",
            SandboxMode::ReadOnly => "read-only",
            SandboxMode::DangerFullAccess => "danger-full-access",
        }
    }

    fn label(self, language: Language) -> &'static str {
        match (language, self) {
            (Language::Zh, SandboxMode::WorkspaceWrite) => "工作区写入",
            (Language::Zh, SandboxMode::ReadOnly) => "只读",
            (Language::Zh, SandboxMode::DangerFullAccess) => "完全访问",
            (Language::En, SandboxMode::WorkspaceWrite) => "Workspace",
            (Language::En, SandboxMode::ReadOnly) => "Read only",
            (Language::En, SandboxMode::DangerFullAccess) => "Full access",
        }
    }

    fn as_turn_policy(self, cwd: &str) -> Value {
        match self {
            SandboxMode::WorkspaceWrite => json!({
                "type": "workspaceWrite",
                "writableRoots": [cleaned_cwd(cwd)],
                "readOnlyAccess": { "type": "fullAccess" },
                "networkAccess": true,
                "excludeTmpdirEnvVar": false,
                "excludeSlashTmp": false
            }),
            SandboxMode::ReadOnly => json!({
                "type": "readOnly",
                "access": { "type": "fullAccess" },
                "networkAccess": true
            }),
            SandboxMode::DangerFullAccess => json!({ "type": "dangerFullAccess" }),
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum PermissionPreset {
    Default,
    AutoReview,
    FullAccess,
}

impl PermissionPreset {
    fn label(self, language: Language) -> &'static str {
        match (language, self) {
            (Language::Zh, PermissionPreset::Default) => "默认权限",
            (Language::Zh, PermissionPreset::AutoReview) => "自动审查",
            (Language::Zh, PermissionPreset::FullAccess) => "完全访问权限",
            (Language::En, PermissionPreset::Default) => "Default access",
            (Language::En, PermissionPreset::AutoReview) => "Auto review",
            (Language::En, PermissionPreset::FullAccess) => "Full access",
        }
    }

    fn policies(self) -> (ApprovalPolicy, SandboxMode) {
        match self {
            PermissionPreset::Default => (ApprovalPolicy::OnRequest, SandboxMode::WorkspaceWrite),
            PermissionPreset::AutoReview => {
                (ApprovalPolicy::OnFailure, SandboxMode::WorkspaceWrite)
            }
            PermissionPreset::FullAccess => (ApprovalPolicy::Never, SandboxMode::DangerFullAccess),
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum Screen {
    Booting,
    Login,
    Chat,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum SettingsTab {
    General,
    Configuration,
    Personalization,
    Skills,
    McpServers,
    Hooks,
    ComputerUse,
    Usage,
    Plugins,
}

const SETTINGS_TABS: [SettingsTab; 9] = [
    SettingsTab::General,
    SettingsTab::Configuration,
    SettingsTab::Personalization,
    SettingsTab::Skills,
    SettingsTab::McpServers,
    SettingsTab::Hooks,
    SettingsTab::ComputerUse,
    SettingsTab::Usage,
    SettingsTab::Plugins,
];

impl SettingsTab {
    fn label(self, language: Language) -> &'static str {
        match self {
            SettingsTab::General => language.tr("settings_general"),
            SettingsTab::Configuration => language.tr("settings_configuration"),
            SettingsTab::Personalization => language.tr("settings_personalization"),
            SettingsTab::Skills => language.tr("settings_skills"),
            SettingsTab::McpServers => language.tr("settings_mcp_servers"),
            SettingsTab::Hooks => language.tr("settings_hooks"),
            SettingsTab::ComputerUse => language.tr("settings_computer_use"),
            SettingsTab::Usage => language.tr("settings_usage"),
            SettingsTab::Plugins => language.tr("settings_plugins"),
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub(crate) enum Role {
    User,
    Assistant,
    Tool,
    System,
}

impl Role {
    fn label(self, language: Language) -> &'static str {
        match (language, self) {
            (Language::Zh, Role::User) => "你",
            (Language::Zh, Role::Assistant) => "Codex",
            (Language::Zh, Role::Tool) => "工具",
            (Language::Zh, Role::System) => "系统",
            (Language::En, Role::User) => "You",
            (Language::En, Role::Assistant) => "Codex",
            (Language::En, Role::Tool) => "Tool",
            (Language::En, Role::System) => "System",
        }
    }
}

#[derive(Debug, Clone)]
pub(crate) struct Message {
    role: Role,
    content: String,
    item_id: Option<String>,
    thinking_ms: Option<u64>,
}

impl Message {
    fn new(role: Role, content: impl Into<String>) -> Self {
        Self {
            role,
            content: content.into(),
            item_id: None,
            thinking_ms: None,
        }
    }

    fn with_item_id(mut self, item_id: Option<String>) -> Self {
        self.item_id = item_id;
        self
    }

    fn visible_in_chat(&self) -> bool {
        matches!(self.role, Role::User | Role::Assistant)
    }
}

#[derive(Debug, Clone)]
pub(crate) struct PendingUserInput {
    text: String,
    image_paths: Vec<String>,
    file_paths: Vec<String>,
    workspace_context: Option<String>,
    custom_instructions: Option<String>,
}

impl PendingUserInput {
    fn new(
        text: String,
        image_paths: Vec<String>,
        file_paths: Vec<String>,
        workspace_context: Option<String>,
    ) -> Self {
        Self {
            text,
            image_paths,
            file_paths,
            workspace_context,
            custom_instructions: None,
        }
    }

    fn with_custom_instructions(mut self, custom_instructions: Option<String>) -> Self {
        self.custom_instructions = custom_instructions;
        self
    }

    fn summary(&self, language: Language) -> String {
        let mut parts = Vec::new();
        if !self.text.trim().is_empty() {
            parts.push(self.text.clone());
        }
        for path in &self.image_paths {
            parts.push(match language {
                Language::Zh => format!("[图片: {path}]"),
                Language::En => format!("[image: {path}]"),
            });
        }
        for path in &self.file_paths {
            parts.push(match language {
                Language::Zh => format!("[文件: {path}]"),
                Language::En => format!("[file: {path}]"),
            });
        }
        parts.join("\n")
    }
}

#[derive(Debug, Clone)]
pub(crate) struct CodexThread {
    id: String,
    title: String,
    preview: String,
    cwd: String,
    status: String,
    updated_at: u64,
    messages: Vec<Message>,
    loaded: bool,
    archived: bool,
}

impl CodexThread {
    fn from_value(value: &Value) -> Option<Self> {
        let id = value.get("id")?.as_str()?.to_string();
        let preview = value
            .get("preview")
            .and_then(Value::as_str)
            .unwrap_or("")
            .trim()
            .to_string();
        let title = value
            .get("name")
            .and_then(Value::as_str)
            .filter(|name| !name.trim().is_empty())
            .or({
                if preview.is_empty() {
                    None
                } else {
                    Some(preview.as_str())
                }
            })
            .unwrap_or("New chat")
            .lines()
            .next()
            .unwrap_or("New chat")
            .chars()
            .take(56)
            .collect::<String>();
        let cwd = value
            .get("cwd")
            .and_then(Value::as_str)
            .unwrap_or("")
            .to_string();
        let status = thread_status_label(value.get("status"));
        let updated_at = value
            .get("updatedAt")
            .and_then(Value::as_u64)
            .unwrap_or_else(now);
        let mut thread = Self {
            id,
            title,
            preview,
            cwd,
            status,
            updated_at,
            messages: Vec::new(),
            loaded: false,
            archived: value
                .get("archived")
                .and_then(Value::as_bool)
                .unwrap_or(false),
        };
        if let Some(turns) = value.get("turns").and_then(Value::as_array) {
            thread.messages = messages_from_turns(turns);
            thread.loaded = true;
        }
        Some(thread)
    }

    fn merge_metadata(&mut self, other: CodexThread) {
        self.title = other.title;
        self.preview = other.preview;
        self.cwd = other.cwd;
        self.status = other.status;
        self.updated_at = other.updated_at;
        self.archived = other.archived;
        if other.loaded {
            self.messages = other.messages;
            self.loaded = true;
        }
    }
}

#[derive(Debug, Clone)]
pub(crate) struct DiffLineStats {
    additions: usize,
    deletions: usize,
}

impl DiffLineStats {
    fn new(additions: usize, deletions: usize) -> Self {
        Self {
            additions,
            deletions,
        }
    }

    fn is_empty(&self) -> bool {
        self.additions == 0 && self.deletions == 0
    }
}

#[derive(Debug, Clone)]
pub(crate) struct DiffSummary {
    files: usize,
    additions: usize,
    deletions: usize,
}

impl DiffSummary {
    fn is_empty(&self) -> bool {
        self.files == 0 && self.additions == 0 && self.deletions == 0
    }
}

#[derive(Debug, Clone)]
pub(crate) struct TurnActivity {
    started_at_ms: u64,
    latest: String,
    steps: Vec<String>,
    command_items: HashSet<String>,
    command_count: usize,
    file_changes: HashMap<String, DiffLineStats>,
}

impl TurnActivity {
    fn new() -> Self {
        Self {
            started_at_ms: now_ms(),
            latest: String::new(),
            steps: Vec::new(),
            command_items: HashSet::new(),
            command_count: 0,
            file_changes: HashMap::new(),
        }
    }

    fn elapsed_ms(&self) -> u64 {
        now_ms().saturating_sub(self.started_at_ms)
    }

    fn push(&mut self, summary: impl Into<String>) {
        let summary = compact_activity_text(&summary.into(), 150);
        if summary.trim().is_empty() || activity_text_is_noise(&summary) {
            return;
        }
        self.latest = summary.clone();
        if self.steps.last().is_some_and(|step| step == &summary) {
            return;
        }
        self.steps.push(summary);
        if self.steps.len() > 6 {
            let overflow = self.steps.len() - 6;
            self.steps.drain(0..overflow);
        }
    }

    fn record_command(
        &mut self,
        item_id: &str,
        command: &str,
        completed: bool,
        language: Language,
    ) {
        if completed {
            let is_new = if item_id.is_empty() {
                true
            } else {
                self.command_items.insert(item_id.to_string())
            };
            if is_new {
                self.command_count += 1;
            }
            self.push(command_count_status(self.command_count, language));
        } else if self.command_count == 0 {
            self.push(command_running_status(command, language));
        }
    }

    fn record_file_changes(
        &mut self,
        changes: Option<&Value>,
        completed: bool,
        language: Language,
    ) {
        let entries = file_change_entries(changes);
        if entries.is_empty() {
            return;
        }
        let mut display_entries = Vec::new();
        for entry in entries {
            let stats = if entry.stats.is_empty() {
                self.file_changes
                    .get(&entry.path)
                    .cloned()
                    .unwrap_or(entry.stats)
            } else {
                entry.stats
            };
            self.file_changes.insert(entry.path.clone(), stats.clone());
            display_entries.push(FileChangeEntry {
                path: entry.path,
                stats,
            });
        }
        if let Some(status) =
            file_change_status(&display_entries, self.command_count, completed, language)
        {
            self.push(status);
        }
    }

    fn diff_summary(&self) -> Option<DiffSummary> {
        let mut additions = 0usize;
        let mut deletions = 0usize;
        for stats in self.file_changes.values() {
            additions += stats.additions;
            deletions += stats.deletions;
        }
        let summary = DiffSummary {
            files: self.file_changes.len(),
            additions,
            deletions,
        };
        (!summary.is_empty()).then_some(summary)
    }

    fn visible_steps(&self, limit: usize) -> &[String] {
        let start = self.steps.len().saturating_sub(limit);
        &self.steps[start..]
    }
}

#[derive(Debug, Clone)]
pub(crate) struct FileSearchResult {
    file_name: String,
    path: String,
    root: String,
    match_type: String,
    score: u64,
}

impl FileSearchResult {
    fn from_value(value: &Value) -> Option<Self> {
        Some(Self {
            file_name: value.get("file_name")?.as_str()?.to_string(),
            path: value.get("path")?.as_str()?.to_string(),
            root: value.get("root")?.as_str()?.to_string(),
            match_type: value
                .get("match_type")
                .and_then(Value::as_str)
                .unwrap_or("file")
                .to_string(),
            score: value.get("score").and_then(Value::as_u64).unwrap_or(0),
        })
    }
}

#[derive(Debug, Clone)]
pub(crate) struct AppInfo {
    id: String,
    name: String,
    description: String,
    install_url: Option<String>,
    is_accessible: bool,
    is_enabled: bool,
    plugin_display_names: Vec<String>,
}

#[derive(Debug, Clone)]
pub(crate) struct HookInfo {
    pub(crate) key: String,
    pub(crate) event_name: String,
    pub(crate) source: String,
    pub(crate) enabled: bool,
    pub(crate) trust_status: String,
    pub(crate) current_hash: Option<String>,
    pub(crate) trusted_hash: Option<String>,
    pub(crate) command: String,
}

#[derive(Debug, Clone)]
pub(crate) struct McpServerInfo {
    pub(crate) name: String,
    pub(crate) auth_status: String,
    pub(crate) enabled: bool,
    pub(crate) tools: Vec<McpToolInfo>,
    pub(crate) resources: Vec<McpResourceInfo>,
}

#[derive(Debug, Clone)]
pub(crate) struct McpToolInfo {
    pub(crate) name: String,
    pub(crate) title: String,
    pub(crate) description: String,
}

#[derive(Debug, Clone)]
pub(crate) struct McpResourceInfo {
    pub(crate) name: String,
    pub(crate) uri: String,
    pub(crate) description: String,
    pub(crate) mime_type: String,
}

#[derive(Debug, Clone)]
pub(crate) struct ExperimentalFeatureInfo {
    name: String,
    display_name: String,
    description: String,
    stage: String,
    enabled: bool,
    default_enabled: bool,
}

#[derive(Debug, Clone)]
pub(crate) struct CollaborationModeInfo {
    name: String,
    mode: Option<String>,
    model: Option<String>,
    reasoning_effort: Option<ReasoningEffort>,
}

#[derive(Debug, Clone)]
pub(crate) struct FileEntryInfo {
    name: String,
    path: String,
    is_directory: bool,
    is_file: bool,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[allow(dead_code)]
pub(crate) struct ContextUsage {
    used_tokens: u64,
    total_tokens: u64,
    has_live_data: bool,
}

#[derive(Debug, Clone)]
pub(crate) struct RateLimitDisplay {
    label: String,
    remaining_percent: f32,
    windows: Vec<RateLimitWindowInfo>,
}

#[derive(Debug, Clone)]
pub(crate) struct RateLimitWindowInfo {
    pub(crate) name: String,
    pub(crate) window: String,
    pub(crate) window_minutes: Option<u64>,
    pub(crate) reset_at: Option<String>,
    pub(crate) remaining_percent: f32,
}

#[derive(Debug, Default, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub(crate) enum ReviewDeliveryMode {
    #[default]
    Inline,
    Detached,
}

impl ReviewDeliveryMode {
    fn as_protocol(self) -> &'static str {
        match self {
            ReviewDeliveryMode::Inline => "inline",
            ReviewDeliveryMode::Detached => "detached",
        }
    }

    fn label(self, language: Language) -> &'static str {
        match self {
            ReviewDeliveryMode::Inline => language.tr("inline"),
            ReviewDeliveryMode::Detached => language.tr("detached"),
        }
    }
}

#[derive(Debug, Clone)]
pub(crate) struct ApprovalPrompt {
    id: u64,
    kind: ApprovalKind,
    thread_id: String,
    item_id: String,
    title: String,
    body: String,
    command: Option<String>,
    cwd: Option<String>,
    reason: Option<String>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum ApprovalKind {
    Command,
    FileChange,
    Permissions,
    ToolInput,
    DynamicTool,
    McpElicitation,
    LegacyCommand,
    LegacyPatch,
}

impl ApprovalKind {
    fn accept_result(self) -> Value {
        match self {
            ApprovalKind::Command | ApprovalKind::FileChange => json!({ "decision": "accept" }),
            ApprovalKind::Permissions => json!({ "permissions": {}, "scope": "turn" }),
            ApprovalKind::ToolInput => json!({ "answers": {} }),
            ApprovalKind::DynamicTool => json!({ "success": false, "contentItems": [] }),
            ApprovalKind::McpElicitation => {
                json!({ "action": "accept", "content": null, "_meta": null })
            }
            ApprovalKind::LegacyCommand | ApprovalKind::LegacyPatch => {
                json!({ "decision": "approved" })
            }
        }
    }

    fn decline_result(self) -> Value {
        match self {
            ApprovalKind::Command | ApprovalKind::FileChange => json!({ "decision": "decline" }),
            ApprovalKind::Permissions => json!({ "permissions": {}, "scope": "turn" }),
            ApprovalKind::ToolInput => json!({ "answers": {} }),
            ApprovalKind::DynamicTool => json!({ "success": false, "contentItems": [] }),
            ApprovalKind::McpElicitation => {
                json!({ "action": "decline", "content": null, "_meta": null })
            }
            ApprovalKind::LegacyCommand | ApprovalKind::LegacyPatch => {
                json!({ "decision": "denied" })
            }
        }
    }
}

