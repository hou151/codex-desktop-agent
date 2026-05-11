const APP_NAME: &str = "Codex Desktop WeCom Bridge";
const APP_VERSION: &str = "0.1.0";
const WECOM_WS_URL: &str = "wss://openws.work.weixin.qq.com";
const DEFAULT_API_BASE_URL: &str = "";
const DEFAULT_MODEL_PROVIDER_ID: &str = "api-key-provider";
const DEFAULT_WIRE_API: &str = "responses";
const DEFAULT_API_MODEL: &str = "";

static REQ_COUNTER: AtomicU64 = AtomicU64::new(1);

fn clear_codex_parent_env(command: &mut Command) {
    for key in [
        "OPENAI_API_KEY",
        "CODEX_THREAD_ID",
        "CODEX_TURN_ID",
        "CODEX_ITEM_ID",
        "CODEX_CI",
        "CODEX_INTERNAL_ORIGINATOR_OVERRIDE",
    ] {
        command.env_remove(key);
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
struct BridgeConfig {
    bot_id: String,
    secret: String,
    #[serde(default)]
    openai_api_key: String,
    #[serde(default = "default_login_method")]
    login_method: String,
    cwd: String,
    #[serde(default = "default_model")]
    model: String,
    #[serde(default = "default_reasoning_effort")]
    reasoning_effort: String,
    #[serde(default = "default_service_tier")]
    service_tier: String,
    #[serde(default = "default_approval_policy")]
    approval_policy: String,
    #[serde(default = "default_sandbox")]
    sandbox: String,
    #[serde(default = "default_api_base_url")]
    api_base_url: String,
    #[serde(default)]
    allow_users: Vec<String>,
    #[serde(default)]
    allow_chats: Vec<String>,
    #[serde(default = "default_remote_approval")]
    remote_approval: String,
    #[serde(default = "default_stream_interval_ms")]
    stream_interval_ms: u64,
}

impl BridgeConfig {
    fn normalized(mut self) -> Result<Self> {
        self.bot_id = self.bot_id.trim().to_string();
        self.secret = self.secret.trim().to_string();
        self.openai_api_key = self.openai_api_key.trim().to_string();
        self.login_method = normalize_login_method_label(&self.login_method);
        if self.bot_id.is_empty()
            || self.secret.is_empty()
            || self.bot_id == "replace-with-wecom-ai-bot-id"
            || self.secret == "replace-with-wecom-ai-bot-secret"
        {
            bail!("配置文件需要填入企业微信智能机器人的 bot_id 和 secret。");
        }
        self.cwd = cleaned_cwd(&self.cwd);
        if self.model.trim().is_empty() {
            self.model = default_model();
        }
        if self.reasoning_effort.trim().is_empty() {
            self.reasoning_effort = default_reasoning_effort();
        }
        self.service_tier = normalize_service_tier(&self.service_tier);
        if self.approval_policy.trim().is_empty() {
            self.approval_policy = default_approval_policy();
        }
        if self.sandbox.trim().is_empty() {
            self.sandbox = default_sandbox();
        }
        self.api_base_url = normalize_api_base_url(&self.api_base_url);
        if effective_login_method(&self) == LoginAuthMethod::ApiKey && self.api_base_url.is_empty() {
            bail!("API Key 模式需要填写插件访问 URL 或 API 地址。");
        }
        if self.stream_interval_ms == 0 || self.stream_interval_ms == 900 {
            self.stream_interval_ms = default_stream_interval_ms();
        }
        self.stream_interval_ms = self.stream_interval_ms.max(120);
        Ok(self)
    }

    fn sandbox_for_thread(&self) -> &str {
        match self.sandbox.as_str() {
            "read-only" | "workspace-write" | "danger-full-access" => self.sandbox.as_str(),
            _ => "workspace-write",
        }
    }

    fn sandbox_for_turn(&self) -> Value {
        match self.sandbox.as_str() {
            "read-only" => json!({
                "type": "readOnly",
                "access": { "type": "fullAccess" },
                "networkAccess": true
            }),
            "danger-full-access" => json!({ "type": "dangerFullAccess" }),
            _ => json!({
                "type": "workspaceWrite",
                "writableRoots": [self.cwd],
                "readOnlyAccess": { "type": "fullAccess" },
                "networkAccess": true,
                "excludeTmpdirEnvVar": false,
                "excludeSlashTmp": false
            }),
        }
    }

    fn service_tier_value(&self) -> Option<Value> {
        (self.login_method == "chatGpt").then(|| {
            if self.service_tier == "fast" {
                Value::String("fast".to_string())
            } else {
                Value::Null
            }
        })
    }

    fn insert_service_tier(&self, params: &mut Value) {
        if let Some(service_tier) = self.service_tier_value() {
            params["serviceTier"] = service_tier;
        }
    }
}

fn default_model() -> String {
    DEFAULT_API_MODEL.to_string()
}

fn default_reasoning_effort() -> String {
    "medium".to_string()
}

fn default_service_tier() -> String {
    "standard".to_string()
}

fn normalize_service_tier(value: &str) -> String {
    if value.trim().eq_ignore_ascii_case("fast") {
        "fast".to_string()
    } else {
        "standard".to_string()
    }
}

fn default_approval_policy() -> String {
    "on-request".to_string()
}

fn default_sandbox() -> String {
    "workspace-write".to_string()
}

fn default_api_base_url() -> String {
    DEFAULT_API_BASE_URL.to_string()
}

fn default_login_method() -> String {
    "auto".to_string()
}

fn default_remote_approval() -> String {
    "deny".to_string()
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum LoginAuthMethod {
    ApiKey,
    ChatGpt,
}

impl LoginAuthMethod {
    fn as_u8(self) -> u8 {
        match self {
            Self::ApiKey => 1,
            Self::ChatGpt => 2,
        }
    }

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
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum CodexAuthState {
    Missing,
    ApiKey,
    Account,
    Other,
}

impl CodexAuthState {
    fn as_u8(self) -> u8 {
        match self {
            Self::Missing => 0,
            Self::ApiKey => 1,
            Self::Account => 2,
            Self::Other => 3,
        }
    }
}

fn default_stream_interval_ms() -> u64 {
    250
}

#[derive(Debug, Default, Serialize, Deserialize)]
struct RouteStore {
    #[serde(default)]
    routes: HashMap<String, Route>,
}

#[derive(Debug, Default, Serialize, Deserialize)]
struct Route {
    active_thread_id: Option<String>,
    #[serde(default)]
    tasks: Vec<RouteTask>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
struct RouteTask {
    thread_id: String,
    title: String,
    created_at: u64,
    updated_at: u64,
}

struct RouteDb {
    path: PathBuf,
    store: RouteStore,
}

impl RouteDb {
    fn load(path: PathBuf) -> Self {
        let store = std::fs::read_to_string(&path)
            .ok()
            .and_then(|text| serde_json::from_str::<RouteStore>(&text).ok())
            .unwrap_or_default();
        Self { path, store }
    }

    fn save(&self) -> Result<()> {
        if let Some(parent) = self.path.parent() {
            std::fs::create_dir_all(parent)?;
        }
        std::fs::write(&self.path, serde_json::to_vec_pretty(&self.store)?)?;
        Ok(())
    }

    fn route_mut(&mut self, key: &str) -> &mut Route {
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
        let route = self.route_mut(key);
        if !route.tasks.iter().any(|task| task.thread_id == thread_id) {
            route.tasks.insert(
                0,
                RouteTask {
                    thread_id: thread_id.to_string(),
                    title: title.to_string(),
                    created_at: now_ms(),
                    updated_at: now_ms(),
                },
            );
        }
        route.active_thread_id = Some(thread_id.to_string());
        self.save()
    }

    fn remove_task(&mut self, key: &str, thread_id: &str) -> Result<()> {
        let route = self.route_mut(key);
        route.tasks.retain(|task| task.thread_id != thread_id);
        if route.active_thread_id.as_deref() == Some(thread_id) {
            route.active_thread_id = route.tasks.first().map(|task| task.thread_id.clone());
        }
        self.save()
    }

    fn tasks(&mut self, key: &str) -> Vec<RouteTask> {
        self.route_mut(key).tasks.clone()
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
struct ThreadReply {
    frame_req_id: String,
    stream_id: String,
    content: String,
    started_at: u64,
}

struct QueuedFollowup {
    frame_req_id: String,
    stream_id: String,
    text: String,
}

struct BridgeState {
    routes: Mutex<RouteDb>,
    busy_threads: Mutex<HashSet<String>>,
    thread_replies: Mutex<HashMap<String, ThreadReply>>,
    queued_followups: Mutex<HashMap<String, VecDeque<QueuedFollowup>>>,
    reply_acks: Mutex<HashMap<String, oneshot::Sender<Value>>>,
    reply_locks: Mutex<HashMap<String, Arc<Mutex<()>>>>,
}

struct CodexAppServer {
    root_dir: PathBuf,
    config: BridgeConfig,
    stdin: Mutex<Option<ChildStdin>>,
    child: Mutex<Option<Child>>,
    next_id: AtomicU64,
    pending: Mutex<HashMap<u64, oneshot::Sender<Value>>>,
    notifications_tx: mpsc::UnboundedSender<Value>,
    notifications_rx: Mutex<Option<mpsc::UnboundedReceiver<Value>>>,
    requests_tx: mpsc::UnboundedSender<Value>,
    requests_rx: Mutex<Option<mpsc::UnboundedReceiver<Value>>>,
    active_turn_ids: Mutex<HashMap<String, String>>,
    started_login_method: AtomicU8,
    started_auth_state: AtomicU8,
}

impl CodexAppServer {
    fn new(root_dir: PathBuf, config: BridgeConfig) -> Arc<Self> {
        let (notifications_tx, notifications_rx) = mpsc::unbounded_channel();
        let (requests_tx, requests_rx) = mpsc::unbounded_channel();
        Arc::new(Self {
            root_dir,
            config,
            stdin: Mutex::new(None),
            child: Mutex::new(None),
            next_id: AtomicU64::new(1),
            pending: Mutex::new(HashMap::new()),
            notifications_tx,
            notifications_rx: Mutex::new(Some(notifications_rx)),
            requests_tx,
            requests_rx: Mutex::new(Some(requests_rx)),
            active_turn_ids: Mutex::new(HashMap::new()),
            started_login_method: AtomicU8::new(0),
            started_auth_state: AtomicU8::new(0),
        })
    }

    async fn start(self: &Arc<Self>) -> Result<()> {
        let login_method = effective_login_method(&self.config);
        let codex_home = isolated_codex_home_for(login_method);
        bootstrap_isolated_codex_home(&codex_home, Some(&self.config.openai_api_key), login_method)
            .with_context(|| format!("准备隔离 Codex 目录失败：{}", codex_home.display()))?;
        self.started_login_method
            .store(login_method.as_u8(), Ordering::SeqCst);
        self.started_auth_state
            .store(codex_auth_state(&codex_home).as_u8(), Ordering::SeqCst);
        let binary = find_codex_binary(&self.root_dir)?;
        let mut command = Command::new(&binary);
        clear_codex_parent_env(&mut command);
        command.env("CODEX_HOME", &codex_home);
        command.arg("app-server");
        for arg in
            codex_app_server_config_args(&self.config.api_base_url, &codex_home, login_method)
        {
            command.arg("-c").arg(arg);
        }
        command
            .args(["--listen", "stdio://"])
            .stdin(Stdio::piped())
            .stdout(Stdio::piped())
            .stderr(Stdio::piped())
            .current_dir(&self.config.cwd);

        eprintln!(
            "[codex] starting: {} with CODEX_HOME={} login_method={:?}",
            binary.display(),
            codex_home.display(),
            login_method
        );
        let mut child = command.spawn().context("启动 codex app-server 失败")?;
        let stdin = child
            .stdin
            .take()
            .context("codex app-server stdin 不可用")?;
        let stdout = child
            .stdout
            .take()
            .context("codex app-server stdout 不可用")?;
        let stderr = child.stderr.take();

        *self.stdin.lock().await = Some(stdin);
        *self.child.lock().await = Some(child);

        tokio::spawn(Self::read_stdout(
            stdout,
            Arc::clone(self),
            self.notifications_tx.clone(),
            self.requests_tx.clone(),
        ));
        if let Some(stderr) = stderr {
            tokio::spawn(async move {
                let mut lines = BufReader::new(stderr).lines();
                while let Ok(Some(line)) = lines.next_line().await {
                    eprintln!("[codex] {line}");
                }
            });
        }

        let result = self
            .request(
                "initialize",
                Some(json!({
                    "clientInfo": {
                        "name": "codex-desktop-wecom",
                        "title": APP_NAME,
                        "version": APP_VERSION
                    },
                    "capabilities": {
                        "experimentalApi": true
                    }
                })),
                Duration::from_secs(60),
            )
            .await?;
        self.notify("initialized", None).await?;
        eprintln!("[codex] initialized: {}", compact_json(&result, 240));
        Ok(())
    }

    async fn stop(&self) {
        *self.stdin.lock().await = None;
        self.pending.lock().await.clear();
        self.active_turn_ids.lock().await.clear();
        if let Some(mut child) = self.child.lock().await.take() {
            let _ = child.start_kill();
            let _ = timeout(Duration::from_secs(5), child.wait()).await;
        }
    }

    async fn restart_if_api_key_became_available(self: &Arc<Self>) -> Result<()> {
        let login_method = effective_login_method(&self.config);
        let codex_home = isolated_codex_home_for(login_method);
        bootstrap_isolated_codex_home(&codex_home, Some(&self.config.openai_api_key), login_method)
            .with_context(|| format!("准备隔离 Codex 目录失败：{}", codex_home.display()))?;
        let started_login_method = self.started_login_method.load(Ordering::SeqCst);
        let auth_state = codex_auth_state(&codex_home).as_u8();
        let started_auth_state = self.started_auth_state.load(Ordering::SeqCst);
        if login_method.as_u8() != started_login_method || auth_state != started_auth_state {
            eprintln!("[codex] isolated Codex auth changed; restarting app-server");
            self.stop().await;
            self.start().await?;
        }
        Ok(())
    }

    async fn read_stdout(
        stdout: tokio::process::ChildStdout,
        server: Arc<Self>,
        notifications_tx: mpsc::UnboundedSender<Value>,
        requests_tx: mpsc::UnboundedSender<Value>,
    ) {
        let mut lines = BufReader::new(stdout).lines();
        while let Ok(Some(line)) = lines.next_line().await {
            if line.trim().is_empty() {
                continue;
            }
            let Ok(value) = serde_json::from_str::<Value>(&line) else {
                eprintln!("[codex:bad-json] {line}");
                continue;
            };
            if value.get("id").is_some() && value.get("method").is_none() {
                if let Some(id) = value.get("id").and_then(value_id) {
                    if let Some(tx) = server.pending.lock().await.remove(&id) {
                        let _ = tx.send(value);
                    }
                }
                continue;
            }
            if value.get("id").is_some() && value.get("method").is_some() {
                let _ = requests_tx.send(value);
                continue;
            }
            if value.get("method").is_some() {
                server.track_notification(&value).await;
                let _ = notifications_tx.send(value);
            }
        }
    }

    async fn track_notification(&self, value: &Value) {
        let method = value.get("method").and_then(Value::as_str).unwrap_or("");
        let params = value.get("params").unwrap_or(&Value::Null);
        match method {
            "turn/started" => {
                if let (Some(thread_id), Some(turn_id)) = (
                    params.get("threadId").and_then(Value::as_str),
                    params
                        .get("turn")
                        .and_then(|turn| turn.get("id"))
                        .and_then(Value::as_str),
                ) {
                    self.active_turn_ids
                        .lock()
                        .await
                        .insert(thread_id.to_string(), turn_id.to_string());
                }
            }
            "turn/completed" => {
                if let Some(thread_id) = params.get("threadId").and_then(Value::as_str) {
                    self.active_turn_ids.lock().await.remove(thread_id);
                }
            }
            _ => {}
        }
    }

    async fn request(&self, method: &str, params: Option<Value>, wait: Duration) -> Result<Value> {
        let id = self.next_id.fetch_add(1, Ordering::SeqCst);
        let mut payload = json!({ "id": id, "method": method });
        if let Some(params) = params {
            payload["params"] = params;
        }
        let (tx, rx) = oneshot::channel();
        self.pending.lock().await.insert(id, tx);
        self.write_json(&payload).await?;
        let response = timeout(wait, rx)
            .await
            .context("等待 codex app-server 响应超时")?
            .context("codex app-server 响应通道关闭")?;
        if let Some(error) = response.get("error") {
            bail!("{}", protocol_error(error));
        }
        Ok(response.get("result").cloned().unwrap_or(Value::Null))
    }

    async fn notify(&self, method: &str, params: Option<Value>) -> Result<()> {
        let mut payload = json!({ "method": method });
        if let Some(params) = params {
            payload["params"] = params;
        }
        self.write_json(&payload).await
    }

    async fn respond(&self, id: u64, result: Value) -> Result<()> {
        self.write_json(&json!({ "id": id, "result": result }))
            .await
    }

    async fn write_json(&self, value: &Value) -> Result<()> {
        let mut guard = self.stdin.lock().await;
        let stdin = guard
            .as_mut()
            .context("codex app-server stdin 尚未准备好")?;
        stdin
            .write_all(serde_json::to_string(value)?.as_bytes())
            .await?;
        stdin.write_all(b"\n").await?;
        stdin.flush().await?;
        Ok(())
    }

    async fn start_thread(&self) -> Result<String> {
        let mut params = json!({
            "model": self.config.model,
            "cwd": self.config.cwd,
            "approvalPolicy": self.config.approval_policy,
            "approvalsReviewer": "user",
            "sandbox": self.config.sandbox_for_thread(),
            "config": {
                "model_reasoning_effort": self.config.reasoning_effort
            },
            "experimentalRawEvents": false,
            "persistExtendedHistory": true,
            "sessionStartSource": "startup"
        });
        self.config.insert_service_tier(&mut params);
        let result = self
            .request("thread/start", Some(params), Duration::from_secs(60))
            .await?;
        result
            .get("thread")
            .and_then(|thread| thread.get("id"))
            .and_then(Value::as_str)
            .map(str::to_string)
            .ok_or_else(|| {
                anyhow!(
                    "thread/start 没有返回 thread.id: {}",
                    compact_json(&result, 400)
                )
            })
    }

    async fn resume_thread(&self, thread_id: &str) -> Result<()> {
        let mut params = json!({
            "threadId": thread_id,
            "model": self.config.model,
            "cwd": self.config.cwd,
            "approvalPolicy": self.config.approval_policy,
            "approvalsReviewer": "user",
            "sandbox": self.config.sandbox_for_thread(),
            "config": {
                "model_reasoning_effort": self.config.reasoning_effort
            },
            "excludeTurns": false,
            "persistExtendedHistory": true
        });
        self.config.insert_service_tier(&mut params);
        self.request("thread/resume", Some(params), Duration::from_secs(60))
            .await?;
        Ok(())
    }

    async fn start_turn(&self, thread_id: &str, text: &str) -> Result<()> {
        let mut params = json!({
            "threadId": thread_id,
            "input": [{
                "type": "text",
                "text": text,
                "text_elements": []
            }],
            "cwd": self.config.cwd,
            "model": self.config.model,
            "approvalPolicy": self.config.approval_policy,
            "approvalsReviewer": "user",
            "sandboxPolicy": self.config.sandbox_for_turn(),
            "effort": self.config.reasoning_effort
        });
        self.config.insert_service_tier(&mut params);
        let result = self
            .request("turn/start", Some(params), Duration::from_secs(60))
            .await?;
        if let Some(turn_id) = result
            .get("turn")
            .and_then(|turn| turn.get("id"))
            .and_then(Value::as_str)
        {
            self.active_turn_ids
                .lock()
                .await
                .insert(thread_id.to_string(), turn_id.to_string());
        }
        Ok(())
    }

    async fn read_thread(&self, thread_id: &str) -> Result<Value> {
        self.request(
            "thread/read",
            Some(json!({ "threadId": thread_id, "includeTurns": true })),
            Duration::from_secs(30),
        )
        .await
    }

    async fn interrupt(&self, thread_id: &str) -> Result<bool> {
        let turn_id = self.active_turn_ids.lock().await.get(thread_id).cloned();
        let Some(turn_id) = turn_id else {
            return Ok(false);
        };
        self.request(
            "turn/interrupt",
            Some(json!({ "threadId": thread_id, "turnId": turn_id })),
            Duration::from_secs(30),
        )
        .await?;
        self.active_turn_ids.lock().await.remove(thread_id);
        Ok(true)
    }

    async fn take_notification_rx(&self) -> Result<mpsc::UnboundedReceiver<Value>> {
        self.notifications_rx
            .lock()
            .await
            .take()
            .ok_or_else(|| anyhow!("notification receiver already taken"))
    }

    async fn take_request_rx(&self) -> Result<mpsc::UnboundedReceiver<Value>> {
        self.requests_rx
            .lock()
            .await
            .take()
            .ok_or_else(|| anyhow!("request receiver already taken"))
    }
}

struct WeComCodexBridge {
    config: BridgeConfig,
    codex: Arc<CodexAppServer>,
    state: BridgeState,
    wecom_tx: Mutex<Option<mpsc::UnboundedSender<Value>>>,
}
