#[derive(Debug)]
pub(crate) enum PendingRequest {
    Initialize,
    AccountRead,
    Login,
    ChatGptLogin,
    Logout,
    ThreadList,
    ThreadStart {
        initial_input: Option<PendingUserInput>,
        wecom: Option<WeComTaskContext>,
    },
    ThreadResume {
        thread_id: String,
        queued_input: Option<PendingUserInput>,
        wecom: Option<WeComTaskContext>,
    },
    ThreadRead {
        thread_id: String,
    },
    TurnStart {
        thread_id: String,
        input: PendingUserInput,
    },
    ThreadAction {
        thread_id: String,
        action: ThreadAction,
    },
    TurnAction {
        thread_id: String,
        action: TurnAction,
    },
    ModelList,
    ConfigRead,
    RateLimitsRead,
    SkillsList,
    SkillSet {
        name: String,
        enabled: bool,
    },
    AppsList,
    PluginList,
    PluginRead {
        plugin_name: String,
    },
    HookConfigWrite {
        key: String,
    },
    McpList,
    McpResourceRead {
        server: String,
        uri: String,
    },
    McpToolCall {
        server: String,
        tool: String,
    },
    ExperimentalFeatureList,
    ExperimentalFeatureSet {
        name: String,
        enabled: bool,
    },
    CollaborationModes,
    ConfigValueWrite {
        key_path: String,
    },
    ConfigBatchWrite,
    ConfigRequirements,
    AuthStatus,
    ConversationSummary,
    ThreadLoadedList,
    ThreadTurnsList {
        thread_id: String,
    },
    #[allow(dead_code)]
    ThreadMetadataUpdate {
        thread_id: String,
    },
    #[allow(dead_code)]
    ThreadUnsubscribe {
        thread_id: String,
    },
    ThreadElicitation {
        thread_id: String,
        delta: i8,
    },
    ExternalAgentDetect,
    ExternalAgentImport,
    FeedbackUpload,
    AddCreditsNudge {
        credit_type: String,
    },
    McpReload,
    McpConfigWrite {
        name: String,
    },
    MarketplaceAdd {
        source: String,
    },
    MarketplaceRemove {
        name: String,
    },
    MarketplaceUpgrade {
        name: Option<String>,
    },
    MemoryReset,
    ThreadMemoryMode {
        thread_id: String,
        enabled: bool,
    },
    WindowsSandboxSetup {
        mode: String,
    },
    GitDiffToRemote,
    FuzzyFileSearch,
    ReviewStart {
        thread_id: String,
    },
    InjectItems {
        thread_id: String,
        path: String,
    },
    PluginInstall {
        plugin_name: String,
    },
    PluginUninstall {
        plugin_id: String,
    },
    McpOauth {
        name: String,
    },
    CommandExec {
        process_id: String,
    },
    CommandResize {
        process_id: String,
    },
    ThreadShellCommand {
        thread_id: String,
        command: String,
    },
    ThreadBackgroundTerminalsClean {
        thread_id: String,
    },
    CommandWrite,
    CommandTerminate,
    FsReadDirectory {
        path: String,
    },
    FsReadFile {
        path: String,
    },
    FsGetMetadata {
        path: String,
    },
    FsWriteFile {
        path: String,
    },
    FsCreateDirectory {
        path: String,
    },
    FsRemove {
        path: String,
    },
    FsCopy {
        source: String,
        destination: String,
    },
    FsWatch {
        watch_id: String,
        path: String,
    },
    FsUnwatch {
        watch_id: String,
    },
    FuzzySearchSessionStart {
        session_id: String,
    },
    FuzzySearchSessionUpdate {
        session_id: String,
    },
    FuzzySearchSessionStop {
        session_id: String,
    },
    RealtimeStart {
        thread_id: String,
    },
    RealtimeAppend {
        thread_id: String,
    },
    RealtimeStop {
        thread_id: String,
    },
    RealtimeVoices,
    AdvancedProtocol {
        method: String,
    },
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum ThreadAction {
    Compact,
    #[allow(dead_code)]
    Rollback,
    #[allow(dead_code)]
    Fork,
    Archive,
    Unarchive,
    Rename,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum TurnAction {
    Interrupt,
    Steer,
}

#[derive(Debug)]
pub(crate) enum ServerEvent {
    Started(String),
    Json(Value),
    Stderr(String),
    Exited(String),
    Failed(String),
}

#[derive(Debug)]
pub(crate) struct ApiKeyValidationEvent {
    id: u64,
    api_key: String,
    result: Result<ApiKeyValidationSuccess, ApiKeyValidationError>,
}

#[derive(Debug)]
pub(crate) struct ApiKeyValidationSuccess {
    models: Vec<String>,
    selected_model: String,
}

#[derive(Debug)]
pub(crate) enum ApiKeyValidationError {
    Invalid(String),
    Unavailable { status: u16, message: String },
    Network(String),
}

#[derive(Debug)]
pub(crate) enum ServerCommand {
    Send(Value),
    Shutdown,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(default)]
pub(crate) struct WeComBridgeConfig {
    bot_id: String,
    secret: String,
    allow_users: Vec<String>,
    allow_chats: Vec<String>,
    remote_approval: String,
    stream_interval_ms: u64,
    desktop_gateway: bool,
}

impl Default for WeComBridgeConfig {
    fn default() -> Self {
        Self {
            bot_id: String::new(),
            secret: String::new(),
            allow_users: Vec::new(),
            allow_chats: Vec::new(),
            remote_approval: "deny".to_string(),
            stream_interval_ms: DEFAULT_WECOM_STREAM_INTERVAL_MS,
            desktop_gateway: true,
        }
    }
}

impl WeComBridgeConfig {
    fn is_ready(&self) -> bool {
        !self.bot_id.trim().is_empty()
            && !self.secret.trim().is_empty()
            && self.bot_id != "replace-with-wecom-ai-bot-id"
            && self.secret != "replace-with-wecom-ai-bot-secret"
    }

    fn allows(&self, user: &str, chat: &str) -> bool {
        (self.allow_users.is_empty() || self.allow_users.iter().any(|item| item == user))
            && (self.allow_chats.is_empty() || self.allow_chats.iter().any(|item| item == chat))
    }
}

#[derive(Debug, Clone)]
pub(crate) struct WeComIncomingText {
    frame_req_id: String,
    route_key: String,
    sender: String,
    chat: String,
    text: String,
}

#[derive(Debug, Clone)]
pub(crate) struct WeComTaskContext {
    frame_req_id: String,
    route_key: String,
    title: String,
}

#[derive(Debug)]
pub(crate) enum WeComEvent {
    Status(String),
    Text(WeComIncomingText),
    Error(String),
}

#[derive(Debug)]
pub(crate) enum WeComCommand {
    ReplyText {
        frame_req_id: String,
        text: String,
    },
    ReplyStream {
        frame_req_id: String,
        stream_id: String,
        content: String,
        finish: bool,
    },
    Shutdown,
}

#[derive(Debug, Clone)]
pub(crate) struct WeComReply {
    frame_req_id: String,
    stream_id: String,
    content: String,
    last_sent_at: u64,
    started_at_ms: u64,
    last_status_second: u64,
    final_started: bool,
}

#[derive(Debug, Default, Serialize, Deserialize)]
pub(crate) struct WeComRouteStore {
    #[serde(default)]
    routes: HashMap<String, WeComRoute>,
}

#[derive(Debug, Default, Serialize, Deserialize)]
pub(crate) struct WeComRoute {
    active_thread_id: Option<String>,
    #[serde(default)]
    tasks: Vec<WeComRouteTask>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub(crate) struct WeComRouteTask {
    thread_id: String,
    title: String,
    created_at: u64,
    updated_at: u64,
}

pub(crate) struct WeComRouteDb {
    path: PathBuf,
    store: WeComRouteStore,
}

impl WeComRouteDb {
    fn load(path: PathBuf) -> Self {
        let store = fs::read_to_string(&path)
            .ok()
            .and_then(|text| serde_json::from_str::<WeComRouteStore>(&text).ok())
            .unwrap_or_default();
        Self { path, store }
    }

    fn save(&self) -> Result<()> {
        if let Some(parent) = self.path.parent() {
            fs::create_dir_all(parent)?;
        }
        fs::write(&self.path, serde_json::to_vec_pretty(&self.store)?)?;
        Ok(())
    }

    fn route_mut(&mut self, key: &str) -> &mut WeComRoute {
        self.store.routes.entry(key.to_string()).or_default()
    }

    fn active_thread(&mut self, key: &str) -> Option<String> {
        self.route_mut(key).active_thread_id.clone()
    }

    fn set_active(&mut self, key: &str, thread_id: &str) -> Result<()> {
        self.route_mut(key).active_thread_id = Some(thread_id.to_string());
        self.save()
    }

    fn add_task(&mut self, key: &str, thread_id: &str, title: &str) -> Result<()> {
        let now = now_ms();
        let route = self.route_mut(key);
        if !route.tasks.iter().any(|task| task.thread_id == thread_id) {
            route.tasks.insert(
                0,
                WeComRouteTask {
                    thread_id: thread_id.to_string(),
                    title: title.to_string(),
                    created_at: now,
                    updated_at: now,
                },
            );
        }
        route.active_thread_id = Some(thread_id.to_string());
        self.save()
    }

    fn tasks(&mut self, key: &str) -> Vec<WeComRouteTask> {
        self.route_mut(key).tasks.clone()
    }

    fn all_tasks(&self) -> Vec<WeComRouteTask> {
        let mut tasks = self
            .store
            .routes
            .values()
            .flat_map(|route| route.tasks.iter().cloned())
            .collect::<Vec<_>>();
        tasks.sort_by(|a, b| b.updated_at.cmp(&a.updated_at));
        tasks
    }

    fn remove_task_by_thread(&mut self, thread_id: &str) -> Result<()> {
        let mut changed = false;
        for route in self.store.routes.values_mut() {
            let before = route.tasks.len();
            route.tasks.retain(|task| task.thread_id != thread_id);
            if route.tasks.len() != before {
                changed = true;
            }
            if route.active_thread_id.as_deref() == Some(thread_id) {
                route.active_thread_id = route.tasks.first().map(|task| task.thread_id.clone());
                changed = true;
            }
        }
        if changed {
            self.save()?;
        }
        Ok(())
    }

    fn contains_thread(&self, thread_id: &str) -> bool {
        self.store.routes.values().any(|route| {
            route.active_thread_id.as_deref() == Some(thread_id)
                || route.tasks.iter().any(|task| task.thread_id == thread_id)
        })
    }

    fn resolve_task(&mut self, key: &str, selector: &str) -> Option<String> {
        let selector = selector.trim();
        let tasks = self.tasks(key);
        if let Ok(index) = selector.parse::<usize>() {
            if let Some(task) = index.checked_sub(1).and_then(|idx| tasks.get(idx)) {
                return Some(task.thread_id.clone());
            }
        }
        tasks
            .iter()
            .find(|task| task.thread_id == selector || task.title.contains(selector))
            .map(|task| task.thread_id.clone())
    }
}

#[derive(Debug, Clone)]
pub(crate) struct AppServer {
    tx: Sender<ServerCommand>,
    agent_product: AgentProduct,
    api_base_url: String,
    login_method: LoginAuthMethod,
    cli_executable: String,
    run_codex_in_wsl: bool,
}

impl AppServer {
    fn start(
        events: Sender<ServerEvent>,
        agent_product: AgentProduct,
        api_base_url: String,
        login_method: LoginAuthMethod,
        cli_executable: String,
        run_codex_in_wsl: bool,
    ) -> Self {
        let (tx, rx) = mpsc::channel();
        let normalized_url = normalize_api_base_url(&api_base_url);
        let server_url = normalized_url.clone();
        let cli_for_thread = cli_executable.trim().to_string();
        thread::spawn(move || {
            run_app_server(
                rx,
                events,
                agent_product,
                server_url,
                login_method,
                cli_for_thread,
                run_codex_in_wsl,
            )
        });
        Self {
            tx,
            agent_product,
            api_base_url: normalized_url,
            login_method,
            cli_executable: cli_executable.trim().to_string(),
            run_codex_in_wsl,
        }
    }

    fn send(&self, payload: Value) {
        let _ = self.tx.send(ServerCommand::Send(payload));
    }

    fn shutdown(&self) {
        let _ = self.tx.send(ServerCommand::Shutdown);
    }
}

impl Drop for AppServer {
    fn drop(&mut self) {
        self.shutdown();
    }
}

pub(crate) struct CodexDesktopApp {
    screen: Screen,
    settings: Settings,
    threads: Vec<CodexThread>,
    selected_thread_id: Option<String>,
    api_key_input: String,
    composer: String,
    login_error: Option<String>,
    status: String,
    server_status: String,
    account_label: Option<String>,
    busy_threads: HashSet<String>,
    resumed_threads: HashSet<String>,
    resuming_threads: HashSet<String>,
    pending_resume_inputs: HashMap<String, Vec<PendingUserInput>>,
    optimistic_thread_actions: HashMap<String, CodexThread>,
    pending_requests: HashMap<u64, PendingRequest>,
    pending_approvals: Vec<ApprovalPrompt>,
    request_id: u64,
    app_server: AppServer,
    rx: Receiver<ServerEvent>,
    api_validation_tx: Sender<ApiKeyValidationEvent>,
    api_validation_rx: Receiver<ApiKeyValidationEvent>,
    api_validation_id: u64,
    last_error: Option<String>,
    show_archived: bool,
    show_add_context: bool,
    show_rename: bool,
    show_review: bool,
    show_diagnostics: bool,
    show_diff: bool,
    show_terminal: bool,
    show_files: bool,
    show_realtime: bool,
    show_settings: bool,
    settings_tab: SettingsTab,
    rename_input: String,
    review_instructions: String,
    queued_followups: HashMap<String, Vec<PendingUserInput>>,
    add_context_query: String,
    add_context_path: String,
    composer_image_paths: Vec<String>,
    composer_file_paths: Vec<String>,
    file_search_results: Vec<FileSearchResult>,
    active_turn_ids: HashMap<String, String>,
    last_turn_ids: HashMap<String, String>,
    turn_activity: HashMap<String, TurnActivity>,
    last_turn_elapsed_ms: HashMap<String, u64>,
    model_choices: Vec<String>,
    model_choices_from_api: bool,
    token_usage: HashMap<String, String>,
    turn_diffs: HashMap<String, String>,
    change_summaries: HashMap<String, DiffSummary>,
    config_summary: Option<String>,
    config_requirements_summary: Option<String>,
    rate_limits_summary: Option<String>,
    usage_action_summary: Option<String>,
    rate_limit_display: Option<RateLimitDisplay>,
    rate_limit_windows: Vec<RateLimitWindowInfo>,
    auth_status_summary: Option<String>,
    conversation_summary: Option<String>,
    loaded_threads_summary: Option<String>,
    turns_summary: Option<String>,
    skills_summary: Option<String>,
    apps_summary: Option<String>,
    plugins_summary: Option<String>,
    hooks_summary: Option<String>,
    mcp_summary: Option<String>,
    plugin_filter: String,
    plugin_store_filter: PluginStoreFilter,
    plugin_detail: Option<String>,
    skill_filter: String,
    custom_skill_name: String,
    custom_skill_md_path: String,
    custom_skill_result: Option<String>,
    skills: Vec<SkillInfo>,
    apps: Vec<AppInfo>,
    plugins: Vec<PluginInfo>,
    hooks: Vec<HookInfo>,
    mcp_servers: Vec<McpServerInfo>,
    mcp_tool_args: String,
    mcp_add_name: String,
    mcp_add_command: String,
    mcp_add_args: String,
    mcp_result: String,
    oauth_url: Option<String>,
    chatgpt_login_url: Option<String>,
    chatgpt_user_code: Option<String>,
    pending_chatgpt_login: bool,
    pending_api_key_login: Option<String>,
    config_key_path: String,
    config_value_json: String,
    feedback_classification: String,
    feedback_reason: String,
    advanced_method: String,
    advanced_params: String,
    advanced_result: String,
    external_agent_items: Vec<Value>,
    external_agent_summary: Option<String>,
    marketplace_source: String,
    marketplace_ref: String,
    marketplace_name: String,
    memory_summary: Option<String>,
    interface_summary: Option<String>,
    windows_sandbox_summary: Option<String>,
    experimental_features: Vec<ExperimentalFeatureInfo>,
    collaboration_modes: Vec<CollaborationModeInfo>,
    terminal_command: String,
    terminal_input: String,
    terminal_output: String,
    terminal_process_id: Option<String>,
    terminal_running: bool,
    terminal_rows: String,
    terminal_cols: String,
    file_browser_path: String,
    file_entries: Vec<FileEntryInfo>,
    file_content: String,
    file_selected_path: Option<String>,
    file_metadata_summary: Option<String>,
    file_new_dir: String,
    file_copy_destination: String,
    file_watch_id: Option<String>,
    file_search_session_id: Option<String>,
    realtime_prompt: String,
    realtime_text: String,
    realtime_log: String,
    realtime_active: bool,
    realtime_voices: Vec<String>,
    sleep_inhibitor: Option<std::process::Child>,
    wecom_rx: Receiver<WeComEvent>,
    wecom_tx: Sender<WeComCommand>,
    wecom_status: String,
    wecom_routes: WeComRouteDb,
    wecom_routes_modified_at: Option<u64>,
    wecom_routes_last_check_at: u64,
    wecom_replies: HashMap<String, WeComReply>,
    wecom_config: Option<WeComBridgeConfig>,
    wecom_bot_id_input: String,
    wecom_secret_input: String,
    wecom_secret_visible: bool,
    wecom_bind_status: Option<String>,
    composer_resize_start_height: Option<f32>,
    composer_resize_start_pointer_y: Option<f32>,
}
