pub(crate) async fn run() -> Result<()> {
    let args = Args::parse()?;
    if args.open_admin {
        open_wecom_admin();
    }

    let config_path = args.config.unwrap_or_else(default_config_path);
    let config = load_config(&config_path)?.normalized()?;
    let login_method = effective_login_method(&config);
    let root_dir = workspace_root();
    let state_path = args
        .state
        .unwrap_or_else(|| default_state_path_for(login_method));
    migrate_legacy_route_state_if_needed(&state_path)?;
    let routes = RouteDb::load(state_path);
    let codex = CodexAppServer::new(root_dir, config.clone());
    codex.start().await?;

    let bridge = WeComCodexBridge::new(config, Arc::clone(&codex), routes);
    let notifications = codex.take_notification_rx().await?;
    let requests = codex.take_request_rx().await?;
    tokio::spawn(Arc::clone(&bridge).codex_notification_loop(notifications));
    tokio::spawn(Arc::clone(&bridge).codex_request_loop(requests));

    let wecom_task = tokio::spawn(run_wecom_loop(Arc::clone(&bridge)));
    tokio::select! {
        result = wecom_task => {
            result.context("企业微信连接任务异常")??;
        }
        _ = tokio::signal::ctrl_c() => {
            eprintln!("received Ctrl-C, shutting down");
        }
    }
    codex.stop().await;
    Ok(())
}

async fn run_wecom_loop(bridge: Arc<WeComCodexBridge>) -> Result<()> {
    let mut reconnect_delay = Duration::from_secs(1);
    loop {
        eprintln!("[wecom] connecting to {WECOM_WS_URL}");
        match connect_async(WECOM_WS_URL).await {
            Ok((ws, _)) => {
                eprintln!("[wecom] connected");
                reconnect_delay = Duration::from_secs(1);
                let (mut write, mut read) = ws.split();
                let (tx, mut rx) = mpsc::unbounded_channel::<Value>();
                bridge.set_wecom_tx(tx).await;
                bridge.send_auth().await?;

                let writer = tokio::spawn(async move {
                    while let Some(value) = rx.recv().await {
                        let text = serde_json::to_string(&value)?;
                        write.send(Message::Text(text.into())).await?;
                    }
                    Result::<()>::Ok(())
                });

                let heartbeat_bridge = Arc::clone(&bridge);
                let heartbeat = tokio::spawn(async move {
                    loop {
                        sleep(Duration::from_secs(30)).await;
                        if heartbeat_bridge.send_heartbeat().await.is_err() {
                            break;
                        }
                    }
                });

                while let Some(message) = read.next().await {
                    match message {
                        Ok(Message::Text(text)) => match serde_json::from_str::<Value>(&text) {
                            Ok(value) => Arc::clone(&bridge).handle_wecom_frame(value).await,
                            Err(err) => eprintln!("[wecom:bad-json] {err}: {text}"),
                        },
                        Ok(Message::Binary(_)) => {}
                        Ok(Message::Close(frame)) => {
                            eprintln!("[wecom] closed: {frame:?}");
                            break;
                        }
                        Ok(_) => {}
                        Err(err) => {
                            eprintln!("[wecom] read error: {err}");
                            break;
                        }
                    }
                }
                bridge.clear_wecom_tx().await;
                heartbeat.abort();
                writer.abort();
            }
            Err(err) => {
                eprintln!("[wecom] connect failed: {err}");
            }
        }
        eprintln!("[wecom] reconnecting in {}s", reconnect_delay.as_secs());
        sleep(reconnect_delay).await;
        reconnect_delay = (reconnect_delay * 2).min(Duration::from_secs(30));
    }
}

#[derive(Default)]
struct Args {
    config: Option<PathBuf>,
    state: Option<PathBuf>,
    open_admin: bool,
    init_config: bool,
}

impl Args {
    fn parse() -> Result<Self> {
        let mut args = Args::default();
        let mut iter = env::args().skip(1);
        while let Some(arg) = iter.next() {
            match arg.as_str() {
                "--config" => {
                    args.config = Some(
                        iter.next()
                            .map(PathBuf::from)
                            .context("--config 需要路径参数")?,
                    );
                }
                "--state" => {
                    args.state = Some(
                        iter.next()
                            .map(PathBuf::from)
                            .context("--state 需要路径参数")?,
                    );
                }
                "--open-admin" => args.open_admin = true,
                "--init-config" => args.init_config = true,
                "--help" | "-h" => {
                    println!(
                        "{APP_NAME}\n\nUsage:\n  cargo run --bin wecom-bridge -- [--open-admin] [--config PATH] [--state PATH]\n\nOptions:\n  --open-admin   用可见浏览器打开企业微信管理后台\n  --config PATH  指定配置文件，默认 ~/.config/codex-desktop/wecom-bridge.json\n  --state PATH   指定路由状态文件，默认按登录方式使用 ~/.local/share/codex-desktop/wecom-routes-*.json"
                    );
                    std::process::exit(0);
                }
                other => bail!("未知参数：{other}"),
            }
        }
        Ok(args)
    }
}

fn load_config(path: &Path) -> Result<BridgeConfig> {
    if !path.exists() {
        write_config_template(path)?;
        bail!(
            "已生成配置模板：{}\n请填入企业微信智能机器人 API 模式长连接的 bot_id 和 secret。",
            path.display()
        );
    }
    let text = std::fs::read_to_string(path)
        .with_context(|| format!("读取配置失败：{}", path.display()))?;
    serde_json::from_str::<BridgeConfig>(&text)
        .with_context(|| format!("解析配置失败：{}", path.display()))
}

fn write_config_template(path: &Path) -> Result<()> {
    if let Some(parent) = path.parent() {
        std::fs::create_dir_all(parent)?;
    }
    let config = BridgeConfig {
        bot_id: "replace-with-wecom-ai-bot-id".to_string(),
        secret: "replace-with-wecom-ai-bot-secret".to_string(),
        openai_api_key: String::new(),
        login_method: default_login_method(),
        cwd: cleaned_cwd(""),
        model: default_model(),
        reasoning_effort: default_reasoning_effort(),
        service_tier: default_service_tier(),
        approval_policy: default_approval_policy(),
        sandbox: default_sandbox(),
        api_base_url: default_api_base_url(),
        allow_users: Vec::new(),
        allow_chats: Vec::new(),
        remote_approval: default_remote_approval(),
        stream_interval_ms: default_stream_interval_ms(),
    };
    std::fs::write(path, serde_json::to_vec_pretty(&config)?)?;
    Ok(())
}

fn default_config_path() -> PathBuf {
    config_dir().join("wecom-bridge.json")
}

fn default_state_path_for(login_method: LoginAuthMethod) -> PathBuf {
    data_dir().join(login_method.route_state_file_name())
}

fn legacy_route_state_paths(target: &Path) -> Vec<PathBuf> {
    let mut paths = Vec::new();
    for path in [
        data_dir().join("wecom-routes.json"),
        config_dir().join("wecom-routes.json"),
    ] {
        if path != target && !paths.iter().any(|existing| existing == &path) {
            paths.push(path);
        }
    }
    paths
}

fn migrate_legacy_route_state_if_needed(target: &Path) -> Result<()> {
    if target.exists() {
        return Ok(());
    }
    if login_specific_route_state_exists(target) {
        return Ok(());
    }
    let mut migrated = RouteStore::default();
    for path in legacy_route_state_paths(target) {
        let Some(store) = std::fs::read_to_string(path)
            .ok()
            .and_then(|text| serde_json::from_str::<RouteStore>(&text).ok())
        else {
            continue;
        };
        merge_route_store(&mut migrated, store);
    }
    if migrated.routes.is_empty() {
        return Ok(());
    }
    if let Some(parent) = target.parent() {
        std::fs::create_dir_all(parent)?;
    }
    std::fs::write(target, serde_json::to_vec_pretty(&migrated)?)?;
    Ok(())
}

fn login_specific_route_state_exists(target: &Path) -> bool {
    [LoginAuthMethod::ApiKey, LoginAuthMethod::ChatGpt]
        .iter()
        .map(|method| default_state_path_for(*method))
        .any(|path| path != target && path.exists())
}

fn merge_route_store(target: &mut RouteStore, source: RouteStore) {
    for (key, mut source_route) in source.routes {
        let route = target.routes.entry(key).or_default();
        if route.active_thread_id.is_none() {
            route.active_thread_id = source_route.active_thread_id.take();
        }
        let mut seen = route
            .tasks
            .iter()
            .map(|task| task.thread_id.clone())
            .collect::<HashSet<_>>();
        for task in source_route.tasks {
            if seen.insert(task.thread_id.clone()) {
                route.tasks.push(task);
            }
        }
        route.tasks.sort_by(|a, b| b.updated_at.cmp(&a.updated_at));
    }
}

fn config_dir() -> PathBuf {
    env::var_os("XDG_CONFIG_HOME")
        .map(PathBuf::from)
        .or_else(|| dirs::home_dir().map(|home| home.join(".config")))
        .unwrap_or_else(|| PathBuf::from("."))
        .join("codex-desktop")
}

fn data_dir() -> PathBuf {
    env::var_os("XDG_DATA_HOME")
        .map(PathBuf::from)
        .or_else(|| dirs::home_dir().map(|home| home.join(".local/share")))
        .unwrap_or_else(|| PathBuf::from("."))
        .join("codex-desktop")
}

fn isolated_codex_home_root() -> PathBuf {
    data_dir().join("codex-home")
}

fn isolated_codex_home_for(login_method: LoginAuthMethod) -> PathBuf {
    isolated_codex_home_root().join(login_method.codex_home_dir_name())
}

fn bootstrap_isolated_codex_home(
    codex_home: &Path,
    configured_api_key: Option<&str>,
    login_method: LoginAuthMethod,
) -> Result<()> {
    std::fs::create_dir_all(codex_home)?;
    migrate_legacy_auth_if_needed(codex_home, login_method)?;
    ensure_isolated_auth_matches_method(codex_home, configured_api_key, login_method)?;
    Ok(())
}

fn migrate_legacy_auth_if_needed(codex_home: &Path, login_method: LoginAuthMethod) -> Result<()> {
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
            std::fs::create_dir_all(parent)?;
        }
        std::fs::copy(&legacy_auth, &target_auth)?;
        set_private_file_permissions(&target_auth);
    }
    Ok(())
}

fn ensure_isolated_auth_matches_method(
    codex_home: &Path,
    configured_api_key: Option<&str>,
    login_method: LoginAuthMethod,
) -> Result<()> {
    let isolated_auth = codex_home.join("auth.json");
    match login_method {
        LoginAuthMethod::ApiKey => {
            if let Some(api_key) = configured_api_key
                .map(str::trim)
                .filter(|key| !key.is_empty())
            {
                write_api_key_auth_file(&isolated_auth, api_key)?;
            } else if isolated_auth.exists() && !auth_file_has_api_key(&isolated_auth) {
                std::fs::remove_file(isolated_auth)?;
            }
        }
        LoginAuthMethod::ChatGpt => {
            if auth_file_has_api_key(&isolated_auth) {
                std::fs::remove_file(isolated_auth)?;
            }
        }
    }
    Ok(())
}

fn write_api_key_auth_file(path: &Path, api_key: &str) -> Result<()> {
    if let Some(parent) = path.parent() {
        std::fs::create_dir_all(parent)?;
    }
    let value = json!({
        "OPENAI_API_KEY": api_key.trim(),
        "auth_mode": "apikey"
    });
    std::fs::write(path, serde_json::to_vec_pretty(&value)?)?;
    set_private_file_permissions(path);
    Ok(())
}

#[cfg(unix)]
fn set_private_file_permissions(path: &Path) {
    let _ = std::fs::set_permissions(path, std::fs::Permissions::from_mode(0o600));
}

#[cfg(not(unix))]
fn set_private_file_permissions(_path: &Path) {}

fn workspace_root() -> PathBuf {
    env::current_exe()
        .ok()
        .and_then(|exe| exe.parent().map(Path::to_path_buf))
        .or_else(|| env::current_dir().ok())
        .unwrap_or_else(|| PathBuf::from("."))
}

fn cleaned_cwd(cwd: &str) -> String {
    let trimmed = cwd.trim();
    if trimmed.is_empty() {
        env::current_dir()
            .unwrap_or_else(|_| dirs::home_dir().unwrap_or_else(|| PathBuf::from(".")))
            .display()
            .to_string()
    } else if let Some(rest) = trimmed.strip_prefix("~/") {
        dirs::home_dir()
            .unwrap_or_else(|| PathBuf::from("."))
            .join(rest)
            .display()
            .to_string()
    } else {
        PathBuf::from(trimmed).display().to_string()
    }
}

fn open_wecom_admin() {
    let url = "https://work.weixin.qq.com/wework_admin/frame#apps";
    match std::process::Command::new("xdg-open").arg(url).spawn() {
        Ok(_) => eprintln!("Opened visible browser: {url}"),
        Err(_) => eprintln!("Open this URL in your browser: {url}"),
    }
}

fn find_codex_binary(root_dir: &Path) -> Result<PathBuf> {
    let mut candidates = Vec::new();
    if let Some(path) = env::var_os("CODEX_APP_SERVER_BIN") {
        candidates.push(PathBuf::from(path));
    }
    if let Ok(exe) = env::current_exe() {
        if let Some(parent) = exe.parent() {
            candidates.push(parent.join("codex"));
            candidates.push(parent.join("codex.exe"));
            candidates.push(
                parent
                    .join("..")
                    .join("lib")
                    .join("codex-desktop")
                    .join("codex"),
            );
            candidates.push(
                parent
                    .join("..")
                    .join("lib")
                    .join("codex-desktop")
                    .join("codex.exe"),
            );
        }
    }
    candidates.extend([root_dir.join("packaging/vendor/codex")]);
    if let Some(home) = dirs::home_dir() {
        candidates.push(home.join(".local/lib/codex-desktop/codex"));
    }
    for candidate in candidates {
        if candidate.is_file() {
            return Ok(candidate);
        }
    }
    if let Some(path) = find_in_path("codex") {
        return Ok(path);
    }
    bail!("找不到 codex app-server 二进制。请设置 CODEX_APP_SERVER_BIN。")
}

fn find_in_path(name: &str) -> Option<PathBuf> {
    env::var_os("PATH").and_then(|paths| {
        env::split_paths(&paths)
            .map(|path| path.join(name))
            .find(|candidate| candidate.is_file())
    })
}

fn codex_app_server_config_args(
    api_base_url: &str,
    codex_home: &Path,
    login_method: LoginAuthMethod,
) -> Vec<String> {
    if login_method == LoginAuthMethod::ChatGpt {
        return vec!["forced_login_method=\"chatgpt\"".to_string()];
    }
    let base_url = normalize_api_base_url(api_base_url);
    let requires_openai_auth = has_configured_api_key(codex_home);
    if !requires_openai_auth {
        eprintln!(
            "[codex] no API key configured in isolated Codex home: {}; using configured provider without auth",
            codex_home.display()
        );
    }
    if base_url.is_empty() {
        let mut args = Vec::new();
        if requires_openai_auth {
            args.push("forced_login_method=\"api\"".to_string());
            args.push("cli_auth_credentials_store=\"file\"".to_string());
        }
        return args;
    }
    let provider_prefix = format!("model_providers.{DEFAULT_MODEL_PROVIDER_ID}");
    let mut args = vec![
        format!("model_provider={}", json_string(DEFAULT_MODEL_PROVIDER_ID)),
        format!(
            "{provider_prefix}.name={}",
            json_string(&model_provider_config_name(&base_url))
        ),
        format!("{provider_prefix}.base_url={}", json_string(&base_url)),
        format!(
            "{provider_prefix}.wire_api={}",
            json_string(DEFAULT_WIRE_API)
        ),
        format!("{provider_prefix}.requires_openai_auth={requires_openai_auth}"),
    ];
    if requires_openai_auth {
        args.push("forced_login_method=\"api\"".to_string());
        args.push("cli_auth_credentials_store=\"file\"".to_string());
    }
    args
}

fn has_configured_api_key(codex_home: &Path) -> bool {
    auth_file_has_api_key(&codex_home.join("auth.json"))
}

fn auth_file_has_api_key(path: &Path) -> bool {
    let Ok(text) = std::fs::read_to_string(path) else {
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

fn auth_file_has_non_api_auth(path: &Path) -> bool {
    let Ok(text) = std::fs::read_to_string(path) else {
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

fn codex_auth_state(codex_home: &Path) -> CodexAuthState {
    let path = codex_home.join("auth.json");
    let Ok(text) = std::fs::read_to_string(path) else {
        return CodexAuthState::Missing;
    };
    let Ok(value) = serde_json::from_str::<Value>(&text) else {
        return CodexAuthState::Other;
    };
    if value
        .get("OPENAI_API_KEY")
        .and_then(Value::as_str)
        .is_some_and(|key| !key.trim().is_empty())
    {
        return CodexAuthState::ApiKey;
    }
    match &value {
        Value::Object(object) if !object.is_empty() => CodexAuthState::Account,
        Value::Array(items) if !items.is_empty() => CodexAuthState::Account,
        _ => CodexAuthState::Other,
    }
}

fn settings_login_method() -> Option<LoginAuthMethod> {
    let text = std::fs::read_to_string(config_dir().join("settings.json")).ok()?;
    let value = serde_json::from_str::<Value>(&text).ok()?;
    value
        .get("login_method")
        .and_then(Value::as_str)
        .and_then(parse_login_method)
}

fn effective_login_method(config: &BridgeConfig) -> LoginAuthMethod {
    if !config.openai_api_key.trim().is_empty() {
        return LoginAuthMethod::ApiKey;
    }
    if let Some(method) = parse_login_method(&config.login_method) {
        return method;
    }
    if let Some(method) = settings_login_method() {
        return method;
    }
    let api_auth_path = isolated_codex_home_for(LoginAuthMethod::ApiKey).join("auth.json");
    if auth_file_has_api_key(&api_auth_path) {
        LoginAuthMethod::ApiKey
    } else {
        let account_auth_path = isolated_codex_home_for(LoginAuthMethod::ChatGpt).join("auth.json");
        let legacy_auth_path = isolated_codex_home_root().join("auth.json");
        if auth_file_has_non_api_auth(&account_auth_path)
            || auth_file_has_non_api_auth(&legacy_auth_path)
        {
            LoginAuthMethod::ChatGpt
        } else {
            LoginAuthMethod::ApiKey
        }
    }
}

fn normalize_login_method_label(raw: &str) -> String {
    let trimmed = raw.trim();
    if trimmed.is_empty() {
        return default_login_method();
    }
    parse_login_method(trimmed)
        .map(|method| match method {
            LoginAuthMethod::ApiKey => "apiKey".to_string(),
            LoginAuthMethod::ChatGpt => "chatGpt".to_string(),
        })
        .unwrap_or_else(|| "auto".to_string())
}

fn parse_login_method(raw: &str) -> Option<LoginAuthMethod> {
    match raw.trim().to_ascii_lowercase().as_str() {
        "api" | "apikey" | "api_key" | "api-key" => Some(LoginAuthMethod::ApiKey),
        "chatgpt" | "chat_gpt" | "chat-gpt" | "account" => Some(LoginAuthMethod::ChatGpt),
        _ => None,
    }
}

fn normalize_api_base_url(url: &str) -> String {
    let mut trimmed = url.trim().trim_end_matches('/').to_string();
    if trimmed.is_empty() {
        String::new()
    } else {
        for suffix in ["/chat/completions", "/responses", "/models"] {
            if trimmed.to_ascii_lowercase().ends_with(suffix) {
                let new_len = trimmed.len().saturating_sub(suffix.len());
                trimmed.truncate(new_len);
                trimmed = trimmed.trim_end_matches('/').to_string();
                break;
            }
        }
        if trimmed.is_empty() {
            String::new()
        } else {
            trimmed
        }
    }
}

fn model_provider_config_name(base_url: &str) -> String {
    reqwest::Url::parse(&normalize_api_base_url(base_url))
        .ok()
        .and_then(|url| url.host_str().map(provider_label_from_host))
        .unwrap_or_else(|| "API".to_string())
}

fn provider_label_from_host(host: &str) -> String {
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

fn json_string(value: &str) -> String {
    serde_json::to_string(value).unwrap_or_else(|_| format!("\"{value}\""))
}

fn now_ms() -> u64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .unwrap_or_default()
        .as_millis() as u64
}

fn req_id(prefix: &str) -> String {
    format!(
        "{}_{}_{}",
        prefix,
        now_ms(),
        REQ_COUNTER.fetch_add(1, Ordering::SeqCst)
    )
}

fn value_id(value: &Value) -> Option<u64> {
    value
        .as_u64()
        .or_else(|| value.as_str().and_then(|text| text.parse().ok()))
}

fn frame_req_id(frame: &Value) -> String {
    frame
        .get("headers")
        .and_then(|headers| headers.get("req_id"))
        .and_then(Value::as_str)
        .unwrap_or("")
        .to_string()
}

fn text_from_frame(frame: &Value) -> String {
    frame
        .get("body")
        .and_then(|body| body.get("text"))
        .and_then(|text| text.get("content"))
        .and_then(Value::as_str)
        .unwrap_or("")
        .trim()
        .to_string()
}

fn route_key_from_frame(frame: &Value) -> String {
    let body = frame.get("body").unwrap_or(&Value::Null);
    let chattype = body
        .get("chattype")
        .and_then(Value::as_str)
        .unwrap_or("single");
    if chattype == "group" {
        format!(
            "wecom:group:{}",
            body.get("chatid")
                .and_then(Value::as_str)
                .unwrap_or("unknown")
        )
    } else {
        format!("wecom:single:{}", sender_from_frame(frame))
    }
}

fn sender_from_frame(frame: &Value) -> String {
    frame
        .get("body")
        .and_then(|body| body.get("from"))
        .and_then(|from| from.get("userid"))
        .and_then(Value::as_str)
        .unwrap_or("unknown")
        .to_string()
}

fn chat_from_frame(frame: &Value) -> String {
    frame
        .get("body")
        .and_then(|body| body.get("chatid"))
        .and_then(Value::as_str)
        .unwrap_or("")
        .to_string()
}

fn compact_title(text: &str) -> String {
    text.lines()
        .next()
        .unwrap_or("New chat")
        .trim()
        .chars()
        .take(56)
        .collect::<String>()
}

fn tail_chars(text: &str, limit: usize) -> String {
    let chars = text.chars().count();
    if chars <= limit {
        text.to_string()
    } else {
        text.chars().skip(chars - limit).collect()
    }
}

fn thinking_status(_started_at: u64) -> String {
    "思考中...".to_string()
}

fn prepend_elapsed_summary(message: String, started_at: u64) -> String {
    let elapsed = now_ms().saturating_sub(started_at) / 1_000;
    if message.trim().is_empty() {
        format!("用时 {elapsed}秒\n\n任务完成。")
    } else {
        format!("用时 {elapsed}秒\n\n{message}")
    }
}

fn direct_shell_command(text: &str) -> Option<String> {
    let trimmed = text.trim();
    let lower = trimmed.to_ascii_lowercase();
    let prefixes = [
        "运行 bash 命令",
        "执行 bash 命令",
        "运行 shell 命令",
        "执行 shell 命令",
        "run bash command",
        "run shell command",
        "execute bash command",
        "execute shell command",
    ];
    for prefix in prefixes {
        let matched = trimmed.starts_with(prefix) || lower.starts_with(prefix);
        if !matched {
            continue;
        }
        let rest = trimmed[prefix.len()..]
            .trim_start_matches(|ch: char| ch.is_whitespace() || matches!(ch, ':' | '：'));
        let command = strip_direct_shell_suffix(rest)
            .trim()
            .trim_matches('`')
            .trim()
            .to_string();
        return (!command.is_empty()).then_some(command);
    }
    None
}
