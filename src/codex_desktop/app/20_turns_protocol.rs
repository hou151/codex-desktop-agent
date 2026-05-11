async fn run_wecom_gateway(
    config: WeComBridgeConfig,
    event_tx: Sender<WeComEvent>,
    command_rx: Receiver<WeComCommand>,
) {
    let (async_command_tx, mut async_command_rx) =
        tokio::sync::mpsc::unbounded_channel::<WeComCommand>();
    thread::spawn(move || {
        while let Ok(command) = command_rx.recv() {
            let shutdown = matches!(command, WeComCommand::Shutdown);
            if async_command_tx.send(command).is_err() || shutdown {
                break;
            }
        }
    });

    let mut reconnect_delay = Duration::from_secs(1);
    loop {
        eprintln!("[wecom] connecting to {WECOM_WS_URL}");
        let _ = event_tx.send(WeComEvent::Status("WeCom connecting".to_string()));
        let connect_result = tokio::select! {
            result = tokio::time::timeout(Duration::from_secs(12), connect_async(WECOM_WS_URL)) => result,
            command = async_command_rx.recv() => {
                if matches!(command, Some(WeComCommand::Shutdown)) {
                    let _ = event_tx.send(WeComEvent::Status("WeCom stopped".to_string()));
                    return;
                }
                continue;
            }
        };

        match connect_result {
            Ok(Ok((ws, _))) => {
                reconnect_delay = Duration::from_secs(1);
                eprintln!("[wecom] connected");
                let _ = event_tx.send(WeComEvent::Status("WeCom connected".to_string()));
                let (mut write, mut read) = ws.split();
                if let Ok(text) = serde_json::to_string(&wecom_auth_value(&config)) {
                    if let Err(err) = write.send(WsMessage::Text(text.into())).await {
                        eprintln!("[wecom] auth send failed: {err}");
                        let _ = event_tx
                            .send(WeComEvent::Error(format!("企业微信认证发送失败：{err}")));
                        continue;
                    }
                    eprintln!("[wecom] auth sent");
                }

                let mut heartbeat = tokio::time::interval(Duration::from_secs(30));
                heartbeat.tick().await;
                loop {
                    tokio::select! {
                        _ = heartbeat.tick() => {
                            if let Ok(text) = serde_json::to_string(&wecom_heartbeat_value()) {
                                if let Err(err) = write.send(WsMessage::Text(text.into())).await {
                                    eprintln!("[wecom] heartbeat failed: {err}");
                                    let _ = event_tx.send(WeComEvent::Error(format!("企业微信心跳失败：{err}")));
                                    break;
                                }
                            }
                        }
                        command = async_command_rx.recv() => {
                            match command {
                                Some(WeComCommand::ReplyText { frame_req_id, text }) => {
                                    let value = wecom_reply_text_value(&frame_req_id, &text);
                                    if let Ok(text) = serde_json::to_string(&value) {
                                        if let Err(err) = write.send(WsMessage::Text(text.into())).await {
                                            eprintln!("[wecom] reply failed: {err}");
                                            let _ = event_tx.send(WeComEvent::Error(format!("企业微信回复失败：{err}")));
                                            break;
                                        }
                                    }
                                }
                                Some(WeComCommand::ReplyStream {
                                    frame_req_id,
                                    stream_id,
                                    content,
                                    finish,
                                }) => {
                                    let value = wecom_reply_stream_value(&frame_req_id, &stream_id, &content, finish);
                                    if let Ok(text) = serde_json::to_string(&value) {
                                        if let Err(err) = write.send(WsMessage::Text(text.into())).await {
                                            eprintln!("[wecom] stream reply failed: {err}");
                                            let _ = event_tx.send(WeComEvent::Error(format!("企业微信流式回复失败：{err}")));
                                            break;
                                        }
                                    }
                                }
                                Some(WeComCommand::Shutdown) | None => {
                                    let _ = event_tx.send(WeComEvent::Status("WeCom stopped".to_string()));
                                    return;
                                }
                            }
                        }
                        message = read.next() => {
                            match message {
                                Some(Ok(WsMessage::Text(text))) => {
                                    match serde_json::from_str::<Value>(text.as_ref()) {
                                        Ok(frame) => {
                                            eprintln!(
                                                "[wecom] frame cmd={} req={} msgtype={} event={} from={} chat={}",
                                                frame.get("cmd").and_then(Value::as_str).unwrap_or(""),
                                                wecom_frame_req_id(&frame),
                                                wecom_msgtype_from_frame(&frame),
                                                wecom_event_type_from_frame(&frame),
                                                wecom_sender_from_frame(&frame),
                                                wecom_chat_from_frame(&frame)
                                            );
                                            if let Some(reply) = handle_wecom_gateway_frame(&config, &event_tx, frame) {
                                                if let Ok(text) = serde_json::to_string(&reply) {
                                                    if let Err(err) = write.send(WsMessage::Text(text.into())).await {
                                                        eprintln!("[wecom] welcome reply failed: {err}");
                                                        let _ = event_tx.send(WeComEvent::Error(format!("企业微信欢迎消息发送失败：{err}")));
                                                        break;
                                                    }
                                                }
                                            }
                                        }
                                        Err(err) => {
                                            eprintln!("[wecom] bad json: {err}");
                                            let _ = event_tx.send(WeComEvent::Error(format!("企业微信消息解析失败：{err}")));
                                        }
                                    }
                                }
                                Some(Ok(WsMessage::Close(frame))) => {
                                    eprintln!("[wecom] closed: {frame:?}");
                                    let _ = event_tx.send(WeComEvent::Status(format!("WeCom closed: {frame:?}")));
                                    break;
                                }
                                Some(Ok(_)) => {}
                                Some(Err(err)) => {
                                    eprintln!("[wecom] read error: {err}");
                                    let _ = event_tx.send(WeComEvent::Error(format!("企业微信连接读取失败：{err}")));
                                    break;
                                }
                                None => {
                                    let _ = event_tx.send(WeComEvent::Status("WeCom disconnected".to_string()));
                                    break;
                                }
                            }
                        }
                    }
                }
            }
            Ok(Err(err)) => {
                eprintln!("[wecom] connect failed: {err}");
                let _ = event_tx.send(WeComEvent::Error(format!("企业微信连接失败：{err}")));
            }
            Err(_) => {
                eprintln!("[wecom] connect timeout");
                let _ = event_tx.send(WeComEvent::Error(
                    "企业微信连接超时，将自动重连".to_string(),
                ));
            }
        }

        let _ = event_tx.send(WeComEvent::Status(format!(
            "WeCom reconnecting in {}s",
            reconnect_delay.as_secs()
        )));
        tokio::select! {
            _ = tokio::time::sleep(reconnect_delay) => {}
            command = async_command_rx.recv() => {
                if matches!(command, Some(WeComCommand::Shutdown)) {
                    let _ = event_tx.send(WeComEvent::Status("WeCom stopped".to_string()));
                    return;
                }
            }
        }
        reconnect_delay = (reconnect_delay * 2).min(Duration::from_secs(30));
    }
}

pub(crate) fn handle_wecom_gateway_frame(
    config: &WeComBridgeConfig,
    event_tx: &Sender<WeComEvent>,
    frame: Value,
) -> Option<Value> {
    let cmd = frame.get("cmd").and_then(Value::as_str).unwrap_or("");
    let frame_req_id = wecom_frame_req_id(&frame);
    if frame_req_id.starts_with("aibot_subscribe") {
        let errcode = frame.get("errcode").and_then(Value::as_i64).unwrap_or(-1);
        if errcode == 0 {
            eprintln!("[wecom] authenticated");
            let _ = event_tx.send(WeComEvent::Status("WeCom authenticated".to_string()));
        } else {
            let errmsg = frame
                .get("errmsg")
                .and_then(Value::as_str)
                .unwrap_or("unknown");
            eprintln!("[wecom] authentication failed: {errmsg}");
            let _ = event_tx.send(WeComEvent::Error(format!("企业微信认证失败：{errmsg}")));
        }
        return None;
    }
    if frame_req_id.starts_with("ping") {
        return None;
    }

    match cmd {
        "aibot_msg_callback"
            if frame
                .get("body")
                .and_then(|body| body.get("msgtype"))
                .and_then(Value::as_str)
                == Some("text") =>
        {
            let incoming = WeComIncomingText {
                frame_req_id,
                route_key: wecom_route_key_from_frame(&frame),
                sender: wecom_sender_from_frame(&frame),
                chat: wecom_chat_from_frame(&frame),
                text: wecom_text_from_frame(&frame),
            };
            let _ = event_tx.send(WeComEvent::Text(incoming));
            None
        }
        "aibot_msg_callback" => {
            eprintln!(
                "[wecom] ignored non-text message msgtype={}",
                wecom_msgtype_from_frame(&frame)
            );
            None
        }
        "aibot_event_callback" => {
            let event_type = wecom_event_type_from_frame(&frame);
            let user = wecom_sender_from_frame(&frame);
            let chat = wecom_chat_from_frame(&frame);
            if event_type == "enter_chat" && config.allows(&user, &chat) {
                Some(wecom_welcome_value(
                    &frame_req_id,
                    "Codex Desktop 已连接。发送 /help 查看命令，或直接发任务。",
                ))
            } else {
                if event_type == "enter_chat" {
                    eprintln!("[wecom] ignored enter_chat outside allowlist");
                }
                None
            }
        }
        _ => None,
    }
}

pub(crate) fn wecom_auth_value(config: &WeComBridgeConfig) -> Value {
    json!({
        "cmd": "aibot_subscribe",
        "headers": { "req_id": wecom_req_id("aibot_subscribe") },
        "body": {
            "bot_id": config.bot_id,
            "secret": config.secret,
            "plug_version": APP_VERSION
        }
    })
}

pub(crate) fn wecom_heartbeat_value() -> Value {
    json!({
        "cmd": "ping",
        "headers": { "req_id": wecom_req_id("ping") }
    })
}

pub(crate) fn wecom_reply_text_value(frame_req_id: &str, text: &str) -> Value {
    wecom_reply_stream_value(frame_req_id, &wecom_req_id("stream"), text, true)
}

pub(crate) fn wecom_reply_stream_value(
    frame_req_id: &str,
    stream_id: &str,
    content: &str,
    finish: bool,
) -> Value {
    json!({
        "cmd": "aibot_respond_msg",
        "headers": { "req_id": frame_req_id },
        "body": {
            "msgtype": "stream",
            "stream": {
                "id": stream_id,
                "finish": finish,
                "content": content
            }
        }
    })
}

pub(crate) fn wecom_welcome_value(frame_req_id: &str, text: &str) -> Value {
    json!({
        "cmd": "aibot_respond_welcome_msg",
        "headers": { "req_id": frame_req_id },
        "body": {
            "msgtype": "text",
            "text": { "content": text }
        }
    })
}

pub(crate) fn wecom_frame_req_id(frame: &Value) -> String {
    frame
        .get("headers")
        .and_then(|headers| headers.get("req_id"))
        .and_then(Value::as_str)
        .unwrap_or("")
        .to_string()
}

pub(crate) fn wecom_text_from_frame(frame: &Value) -> String {
    frame
        .get("body")
        .and_then(|body| body.get("text"))
        .and_then(|text| text.get("content"))
        .and_then(Value::as_str)
        .unwrap_or("")
        .trim()
        .to_string()
}

pub(crate) fn wecom_msgtype_from_frame(frame: &Value) -> String {
    frame
        .get("body")
        .and_then(|body| body.get("msgtype"))
        .and_then(Value::as_str)
        .unwrap_or("")
        .to_string()
}

pub(crate) fn wecom_event_type_from_frame(frame: &Value) -> String {
    frame
        .get("body")
        .and_then(|body| body.get("event"))
        .and_then(|event| event.get("eventtype"))
        .and_then(Value::as_str)
        .unwrap_or("")
        .to_string()
}

pub(crate) fn wecom_route_key_from_frame(frame: &Value) -> String {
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
        format!("wecom:single:{}", wecom_sender_from_frame(frame))
    }
}

pub(crate) fn wecom_sender_from_frame(frame: &Value) -> String {
    frame
        .get("body")
        .and_then(|body| body.get("from"))
        .and_then(|from| from.get("userid"))
        .and_then(Value::as_str)
        .unwrap_or("unknown")
        .to_string()
}

pub(crate) fn wecom_chat_from_frame(frame: &Value) -> String {
    frame
        .get("body")
        .and_then(|body| body.get("chatid"))
        .and_then(Value::as_str)
        .unwrap_or("")
        .to_string()
}

pub(crate) fn wecom_req_id(prefix: &str) -> String {
    format!(
        "{}_{}_{}",
        prefix,
        now_ms(),
        WECOM_REQ_COUNTER.fetch_add(1, Ordering::SeqCst)
    )
}

pub(crate) fn wecom_thinking_status(seconds: u64) -> String {
    format!("思考中\n{seconds}秒")
}

pub(crate) fn now_ms() -> u64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .unwrap_or_default()
        .as_millis() as u64
}

pub(crate) fn file_modified_ms(path: &Path) -> Option<u64> {
    fs::metadata(path)
        .ok()?
        .modified()
        .ok()?
        .duration_since(UNIX_EPOCH)
        .ok()
        .map(|duration| duration.as_millis() as u64)
}

pub(crate) fn compact_title(text: &str) -> String {
    text.lines()
        .next()
        .unwrap_or("New chat")
        .trim()
        .chars()
        .take(56)
        .collect::<String>()
}

pub(crate) fn tail_chars(text: &str, limit: usize) -> String {
    let chars = text.chars().count();
    if chars <= limit {
        text.to_string()
    } else {
        text.chars().skip(chars - limit).collect()
    }
}

pub(crate) fn wecom_approval_result(method: &str, accept: bool) -> Value {
    match method {
        "item/commandExecution/requestApproval" | "item/fileChange/requestApproval" => {
            json!({ "decision": if accept { "accept" } else { "decline" } })
        }
        "item/permissions/requestApproval" => json!({ "permissions": {}, "scope": "turn" }),
        "item/tool/requestUserInput" => json!({ "answers": {} }),
        "item/tool/call" => json!({ "success": false, "contentItems": [] }),
        "mcpServer/elicitation/request" => {
            json!({ "action": if accept { "accept" } else { "decline" }, "content": null, "_meta": null })
        }
        "execCommandApproval" | "applyPatchApproval" => {
            json!({ "decision": if accept { "approved" } else { "denied" } })
        }
        _ => json!({}),
    }
}

pub(crate) fn summarize_wecom_approval(method: &str, params: &Value) -> String {
    if method == "item/commandExecution/requestApproval" {
        let command = params.get("command").and_then(Value::as_str).unwrap_or("");
        let cwd = params.get("cwd").and_then(Value::as_str).unwrap_or("");
        let reason = params.get("reason").and_then(Value::as_str).unwrap_or("");
        return format!("命令：{command}\n目录：{cwd}\n原因：{reason}");
    }
    format!("{method}: {}", compact_json(params, 800))
}

pub(crate) fn has_configured_api_key(codex_home: &Path) -> bool {
    let path = codex_home.join("auth.json");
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

pub(crate) fn normalize_api_base_url(url: &str) -> String {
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

pub(crate) fn codex_app_server_config_args(
    api_base_url: &str,
    codex_home: &Path,
    login_method: LoginAuthMethod,
) -> Vec<String> {
    if login_method == LoginAuthMethod::ChatGpt {
        return vec![codex_config_string("forced_login_method", "chatgpt")];
    }
    let base_url = normalize_api_base_url(api_base_url);
    let requires_openai_auth = has_configured_api_key(codex_home);
    if base_url.is_empty() {
        let mut args = Vec::new();
        if requires_openai_auth {
            args.push(codex_config_string("forced_login_method", "api"));
            args.push(codex_config_string("cli_auth_credentials_store", "file"));
        }
        return args;
    }
    let provider_prefix = format!("model_providers.{DEFAULT_MODEL_PROVIDER_ID}");
    let mut args = vec![
        codex_config_string("model_provider", DEFAULT_MODEL_PROVIDER_ID),
        codex_config_string(
            &format!("{provider_prefix}.name"),
            &model_provider_config_name(&base_url),
        ),
        codex_config_string(&format!("{provider_prefix}.base_url"), &base_url),
        codex_config_string(&format!("{provider_prefix}.wire_api"), DEFAULT_WIRE_API),
        format!("{provider_prefix}.requires_openai_auth={requires_openai_auth}"),
    ];
    if requires_openai_auth {
        args.push(codex_config_string("forced_login_method", "api"));
        args.push(codex_config_string("cli_auth_credentials_store", "file"));
    }
    args
}

pub(crate) fn codex_config_string(key: &str, value: &str) -> String {
    let quoted = serde_json::to_string(value).unwrap_or_else(|_| format!("\"{value}\""));
    format!("{key}={quoted}")
}

pub(crate) fn clear_codex_parent_env(command: &mut Command) {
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

pub(crate) fn command_for_codex_launch(launch: &Option<PathBuf>) -> Command {
    if let Some(path) = launch {
        Command::new(path)
    } else {
        Command::new("codex")
    }
}

pub(crate) fn suppress_child_console(command: &mut Command) {
    #[cfg(windows)]
    {
        command.creation_flags(CREATE_NO_WINDOW);
    }
    #[cfg(not(windows))]
    {
        let _ = command;
    }
}

pub(crate) fn codex_launch_location(launch: &Option<PathBuf>, use_wsl: bool) -> String {
    if use_wsl {
        "wsl.exe --exec codex".to_string()
    } else {
        launch
            .as_ref()
            .map(|path| path.display().to_string())
            .unwrap_or_else(|| "codex in PATH".to_string())
    }
}

pub(crate) fn run_app_server(
    rx: Receiver<ServerCommand>,
    events: Sender<ServerEvent>,
    agent_product: AgentProduct,
    api_base_url: String,
    login_method: LoginAuthMethod,
    cli_executable: String,
    run_codex_in_wsl: bool,
) {
    if agent_product != AgentProduct::Codex {
        let _ = events.send(ServerEvent::Failed(format!(
            "{} runtime is reserved but not implemented yet.",
            agent_product.display_name()
        )));
        return;
    }
    let codex_home = isolated_agent_home_for(agent_product, login_method);
    if let Err(err) = bootstrap_isolated_codex_home(&codex_home, login_method) {
        let _ = events.send(ServerEvent::Failed(format!(
            "Could not prepare isolated Codex home {}: {err}",
            codex_home.display()
        )));
        return;
    }
    if let Err(err) = ensure_isolated_auth_matches_method(&codex_home, login_method) {
        let _ = events.send(ServerEvent::Failed(format!(
            "Could not prepare isolated Codex auth {}: {err}",
            codex_home.display()
        )));
        return;
    }
    let launch = find_codex_binary(&cli_executable);
    let use_wsl = cfg!(windows) && run_codex_in_wsl;
    #[cfg(not(windows))]
    if run_codex_in_wsl {
        let _ = events.send(ServerEvent::Stderr(
            "runCodexInWindowsSubsystemForLinux is set but this build is not Windows; using the native bundled Codex binary.".to_string(),
        ));
    }

    #[cfg(windows)]
    let mut command = if use_wsl {
        let mut command = Command::new("wsl.exe");
        let script = format!(
            "export CODEX_HOME=\"$HOME/.local/share/codex-desktop/codex-home/{}\"; mkdir -p \"$CODEX_HOME\"; exec codex \"$@\"",
            login_method.codex_home_dir_name()
        );
        command.args(["--exec", "sh", "-lc"]);
        command.arg(script);
        command.arg("codex");
        command
    } else {
        command_for_codex_launch(&launch)
    };

    #[cfg(not(windows))]
    let mut command = command_for_codex_launch(&launch);

    clear_codex_parent_env(&mut command);
    if !use_wsl {
        command.env("CODEX_HOME", &codex_home);
    }
    command.arg("app-server");
    for config_arg in codex_app_server_config_args(&api_base_url, &codex_home, login_method) {
        command.arg("-c").arg(config_arg);
    }
    command.args(["--listen", "stdio://"]);
    command
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped());
    suppress_child_console(&mut command);

    let mut child = match command.spawn() {
        Ok(child) => child,
        Err(err) => {
            let location = codex_launch_location(&launch, use_wsl);
            let _ = events.send(ServerEvent::Failed(format!(
                "Could not start Codex app-server from {location}: {err}"
            )));
            return;
        }
    };

    let location = codex_launch_location(&launch, use_wsl);
    let _ = events.send(ServerEvent::Started(location));

    let Some(mut stdin) = child.stdin.take() else {
        let _ = events.send(ServerEvent::Failed(
            "Codex app-server stdin is unavailable".to_string(),
        ));
        return;
    };
    let Some(stdout) = child.stdout.take() else {
        let _ = events.send(ServerEvent::Failed(
            "Codex app-server stdout is unavailable".to_string(),
        ));
        return;
    };
    let stderr = child.stderr.take();

    let event_tx = events.clone();
    thread::spawn(move || {
        let reader = BufReader::new(stdout);
        for line in reader.lines() {
            match line {
                Ok(line) if line.trim().is_empty() => {}
                Ok(line) => match serde_json::from_str::<Value>(&line) {
                    Ok(value) => {
                        let _ = event_tx.send(ServerEvent::Json(value));
                    }
                    Err(err) => {
                        let _ = event_tx.send(ServerEvent::Stderr(format!(
                            "Invalid app-server JSON: {err}: {line}"
                        )));
                    }
                },
                Err(err) => {
                    let _ = event_tx.send(ServerEvent::Stderr(format!(
                        "Could not read app-server stdout: {err}"
                    )));
                    break;
                }
            }
        }
    });

    if let Some(stderr) = stderr {
        let event_tx = events.clone();
        thread::spawn(move || {
            let reader = BufReader::new(stderr);
            for line in reader.lines().map_while(Result::ok) {
                let _ = event_tx.send(ServerEvent::Stderr(line));
            }
        });
    }

    for command in rx {
        match command {
            ServerCommand::Send(value) => match serde_json::to_string(&value) {
                Ok(line) => {
                    if writeln!(stdin, "{line}").is_err() {
                        break;
                    }
                    let _ = stdin.flush();
                }
                Err(err) => {
                    let _ = events.send(ServerEvent::Stderr(format!(
                        "Could not encode request: {err}"
                    )));
                }
            },
            ServerCommand::Shutdown => break,
        }
    }

    drop(stdin);
    match child.wait() {
        Ok(status) => {
            let _ = events.send(ServerEvent::Exited(format!(
                "Codex app-server exited: {status}"
            )));
        }
        Err(err) => {
            let _ = events.send(ServerEvent::Exited(format!(
                "Codex app-server wait failed: {err}"
            )));
        }
    }
}

pub(crate) fn find_codex_binary(cli_executable: &str) -> Option<PathBuf> {
    let mut candidates = Vec::new();
    let trimmed_cli = cli_executable.trim();
    if !trimmed_cli.is_empty() {
        candidates.push(PathBuf::from(trimmed_cli));
    }
    if let Ok(path) = std::env::var("CODEX_APP_SERVER_BIN") {
        candidates.push(PathBuf::from(path));
    }
    if let Ok(exe) = std::env::current_exe() {
        if let Some(parent) = exe.parent() {
            candidates.push(parent.join("codex"));
            candidates.push(parent.join("codex.exe"));
            candidates.push(parent.join("bin").join("codex"));
            candidates.push(parent.join("bin").join("codex.exe"));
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
    if let Some(home) = dirs::home_dir() {
        candidates.push(home.join(".local/lib/codex-desktop/codex"));
    }
    candidates.into_iter().find(|path| is_executable_file(path))
}

pub(crate) fn is_executable_file(path: &Path) -> bool {
    path.is_file()
}

pub(crate) fn request_id_from_value(value: &Value) -> Option<u64> {
    value
        .as_u64()
        .or_else(|| value.as_str().and_then(|raw| raw.parse::<u64>().ok()))
}
