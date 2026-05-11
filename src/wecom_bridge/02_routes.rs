impl WeComCodexBridge {
    fn new(config: BridgeConfig, codex: Arc<CodexAppServer>, routes: RouteDb) -> Arc<Self> {
        Arc::new(Self {
            config,
            codex,
            state: BridgeState {
                routes: Mutex::new(routes),
                busy_threads: Mutex::new(HashSet::new()),
                thread_replies: Mutex::new(HashMap::new()),
                queued_followups: Mutex::new(HashMap::new()),
                reply_acks: Mutex::new(HashMap::new()),
                reply_locks: Mutex::new(HashMap::new()),
            },
            wecom_tx: Mutex::new(None),
        })
    }

    async fn set_wecom_tx(&self, tx: mpsc::UnboundedSender<Value>) {
        *self.wecom_tx.lock().await = Some(tx);
    }

    async fn clear_wecom_tx(&self) {
        *self.wecom_tx.lock().await = None;
    }

    async fn send_wecom(&self, value: Value) -> Result<()> {
        let tx = self
            .wecom_tx
            .lock()
            .await
            .clone()
            .context("企业微信 WebSocket 尚未连接")?;
        tx.send(value)
            .map_err(|_| anyhow!("企业微信发送通道已关闭"))
    }

    async fn reply_lock(&self, req_id: &str) -> Arc<Mutex<()>> {
        let mut locks = self.state.reply_locks.lock().await;
        locks
            .entry(req_id.to_string())
            .or_insert_with(|| Arc::new(Mutex::new(())))
            .clone()
    }

    async fn send_wecom_reply(&self, req_id: &str, value: Value) -> Result<()> {
        let lock = self.reply_lock(req_id).await;
        let _guard = lock.lock().await;
        let (tx, rx) = oneshot::channel();
        self.state
            .reply_acks
            .lock()
            .await
            .insert(req_id.to_string(), tx);
        if let Err(err) = self.send_wecom(value).await {
            self.state.reply_acks.lock().await.remove(req_id);
            return Err(err);
        }

        let frame = match timeout(Duration::from_secs(5), rx).await {
            Ok(Ok(frame)) => frame,
            Ok(Err(_)) => return Err(anyhow!("企业微信回复回执通道已关闭：{req_id}")),
            Err(_) => {
                self.state.reply_acks.lock().await.remove(req_id);
                return Err(anyhow!("等待企业微信回复回执超时：{req_id}"));
            }
        };
        let errcode = frame.get("errcode").and_then(Value::as_i64).unwrap_or(0);
        if errcode != 0 {
            let errmsg = frame
                .get("errmsg")
                .and_then(Value::as_str)
                .unwrap_or("unknown");
            return Err(anyhow!(
                "企业微信回复回执错误：errcode={errcode}, errmsg={errmsg}"
            ));
        }
        Ok(())
    }

    async fn resolve_reply_ack(&self, frame: &Value) -> bool {
        let req_id = frame_req_id(frame);
        let Some(tx) = self.state.reply_acks.lock().await.remove(&req_id) else {
            return false;
        };
        let _ = tx.send(frame.clone());
        true
    }

    async fn send_auth(&self) -> Result<()> {
        self.send_wecom(json!({
            "cmd": "aibot_subscribe",
            "headers": { "req_id": req_id("aibot_subscribe") },
            "body": {
                "bot_id": self.config.bot_id,
                "secret": self.config.secret,
                "plug_version": APP_VERSION
            }
        }))
        .await
    }

    async fn send_heartbeat(&self) -> Result<()> {
        self.send_wecom(json!({
            "cmd": "ping",
            "headers": { "req_id": req_id("ping") }
        }))
        .await
    }

    async fn reply_stream(
        &self,
        frame_req_id: &str,
        stream_id: &str,
        content: &str,
        finish: bool,
    ) -> Result<()> {
        self.send_wecom_reply(
            frame_req_id,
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
            }),
        )
        .await
    }

    async fn reply_text(&self, frame_req_id: &str, text: &str) -> Result<()> {
        self.reply_stream(frame_req_id, &req_id("stream"), text, true)
            .await
    }

    async fn reply_welcome(&self, frame_req_id: &str, text: &str) -> Result<()> {
        self.send_wecom(json!({
            "cmd": "aibot_respond_welcome_msg",
            "headers": { "req_id": frame_req_id },
            "body": {
                "msgtype": "text",
                "text": { "content": text }
            }
        }))
        .await
    }

    fn allowed(&self, frame: &Value) -> bool {
        let user = sender_from_frame(frame);
        let chat = chat_from_frame(frame);
        (self.config.allow_users.is_empty()
            || self.config.allow_users.iter().any(|item| item == &user))
            && (self.config.allow_chats.is_empty()
                || self.config.allow_chats.iter().any(|item| item == &chat))
    }

    async fn handle_wecom_frame(self: Arc<Self>, frame: Value) {
        let cmd = frame.get("cmd").and_then(Value::as_str).unwrap_or("");
        let frame_req_id = frame_req_id(&frame);
        if frame_req_id.starts_with("aibot_subscribe") {
            let errcode = frame.get("errcode").and_then(Value::as_i64).unwrap_or(-1);
            if errcode == 0 {
                eprintln!("[wecom] authenticated");
            } else {
                eprintln!(
                    "[wecom] authentication failed: {}",
                    frame
                        .get("errmsg")
                        .and_then(Value::as_str)
                        .unwrap_or("unknown")
                );
            }
            return;
        }
        if frame_req_id.starts_with("ping") {
            return;
        }
        if cmd.is_empty() && self.resolve_reply_ack(&frame).await {
            return;
        }
        let msgtype = frame
            .get("body")
            .and_then(|body| body.get("msgtype"))
            .and_then(Value::as_str)
            .unwrap_or("");
        let event_type = frame
            .get("body")
            .and_then(|body| body.get("event"))
            .and_then(|event| event.get("eventtype"))
            .and_then(Value::as_str)
            .unwrap_or("");
        eprintln!(
            "[wecom] frame cmd={cmd} req={frame_req_id} msgtype={msgtype} event={event_type} from={} chat={}",
            sender_from_frame(&frame),
            chat_from_frame(&frame)
        );

        match cmd {
            "aibot_msg_callback" => {
                if msgtype == "text" {
                    let bridge = Arc::clone(&self);
                    tokio::spawn(async move {
                        if let Err(err) = bridge.handle_text(frame).await {
                            eprintln!("[bridge:error] {err:#}");
                        }
                    });
                } else {
                    eprintln!("[wecom] ignored non-text message msgtype={msgtype}");
                }
            }
            "aibot_event_callback" => {
                if event_type == "enter_chat" && self.allowed(&frame) {
                    let _ = self
                        .reply_welcome(
                            &frame_req_id,
                            "Codex Desktop 已连接。发送 /help 查看命令，或直接发任务。",
                        )
                        .await;
                } else if event_type == "enter_chat" {
                    eprintln!("[wecom] ignored enter_chat outside allowlist");
                }
            }
            _ => {}
        }
    }

    async fn handle_text(self: Arc<Self>, frame: Value) -> Result<()> {
        let frame_req_id = frame_req_id(&frame);
        if !self.allowed(&frame) {
            self.reply_text(&frame_req_id, "此用户/会话未在 allowlist 中。")
                .await?;
            return Ok(());
        }
        let text = text_from_frame(&frame);
        if text.trim().is_empty() {
            return Ok(());
        }
        self.codex.restart_if_api_key_became_available().await?;
        let route_key = route_key_from_frame(&frame);
        eprintln!("[wecom] {route_key}: {text}");
        if let Some(command) = direct_shell_command(&text) {
            return self.handle_direct_shell_task(&frame_req_id, &command).await;
        }
        if text.starts_with('/') {
            self.handle_command(&frame_req_id, &route_key, &text).await
        } else {
            self.handle_task(&frame_req_id, &route_key, &text, false)
                .await
        }
    }

    async fn handle_direct_shell_task(
        self: &Arc<Self>,
        frame_req_id: &str,
        command: &str,
    ) -> Result<()> {
        let thread_id = format!("direct:{frame_req_id}");
        let stream_id = req_id("stream");
        self.begin_thinking_stream(thread_id.clone(), frame_req_id, &stream_id)
            .await?;
        eprintln!("[wecom:direct] $ {command}");
        let content = match self.run_direct_shell_command(command).await {
            Ok(output) => output,
            Err(err) => format!("命令执行失败：{err:#}"),
        };
        self.append_stream(&thread_id, &content, true).await
    }

    async fn run_direct_shell_command(&self, command: &str) -> Result<String> {
        #[cfg(windows)]
        let mut child = {
            let mut command_builder = Command::new("cmd");
            command_builder.arg("/C").arg(command);
            command_builder
        };
        #[cfg(not(windows))]
        let mut child = {
            let mut command_builder = Command::new("/bin/bash");
            command_builder.arg("-lc").arg(command);
            command_builder
        };

        let output = timeout(
            Duration::from_secs(30 * 60),
            child
                .current_dir(&self.config.cwd)
                .stdin(Stdio::null())
                .stdout(Stdio::piped())
                .stderr(Stdio::piped())
                .output(),
        )
        .await
        .context("命令执行超时")?
        .context("启动命令失败")?;
        Ok(format_direct_shell_output(&output))
    }

    async fn handle_command(
        self: &Arc<Self>,
        frame_req_id: &str,
        route_key: &str,
        text: &str,
    ) -> Result<()> {
        let (cmd, rest) = text
            .split_once(char::is_whitespace)
            .map(|(cmd, rest)| (cmd.trim().to_ascii_lowercase(), rest.trim().to_string()))
            .unwrap_or_else(|| (text.trim().to_ascii_lowercase(), String::new()));

        match cmd.as_str() {
            "/help" | "/?" => {
                self.reply_text(
                    frame_req_id,
                    "Codex Desktop 企微桥接命令：\n/new <任务>  新建 Codex 会话并执行\n/list       查看当前聊天的会话\n/use <序号或thread_id>  切换默认会话\n/status     查看当前会话\n/stop       中断当前运行轮次\n普通文本会发送到当前会话；没有当前会话时会自动新建。",
                )
                .await
            }
            "/new" => {
                if rest.is_empty() {
                    let thread_id = self.codex.start_thread().await?;
                    self.state
                        .routes
                        .lock()
                        .await
                        .add_task(route_key, &thread_id, "New chat")?;
                    self.reply_text(frame_req_id, &format!("已新建 Codex 会话：{thread_id}"))
                        .await
                } else {
                    self.handle_task(frame_req_id, route_key, &rest, true).await
                }
            }
            "/list" => {
                let mut routes = self.state.routes.lock().await;
                let active = routes.active_thread(route_key);
                let tasks = routes.tasks(route_key);
                drop(routes);
                if tasks.is_empty() {
                    self.reply_text(frame_req_id, "当前聊天还没有 Codex 会话。发送 /new <任务> 创建。")
                        .await?;
                    return Ok(());
                }
                let mut lines = vec!["当前聊天的 Codex 会话：".to_string()];
                for (index, task) in tasks.iter().enumerate() {
                    let marker = if Some(task.thread_id.clone()) == active {
                        "*"
                    } else {
                        " "
                    };
                    lines.push(format!(
                        "{marker} {}. {}\n   {}",
                        index + 1,
                        task.title,
                        task.thread_id
                    ));
                }
                self.reply_text(frame_req_id, &lines.join("\n")).await
            }
            "/use" => {
                let mut routes = self.state.routes.lock().await;
                let Some(thread_id) = routes.resolve_task(route_key, &rest) else {
                    drop(routes);
                    self.reply_text(frame_req_id, "没有找到这个会话。用 /list 查看可选项。")
                        .await?;
                    return Ok(());
                };
                routes.set_active(route_key, &thread_id)?;
                drop(routes);
                self.reply_text(frame_req_id, &format!("已切换到：{thread_id}"))
                    .await
            }
            "/status" => {
                let active = self.state.routes.lock().await.active_thread(route_key);
                let Some(active) = active else {
                    self.reply_text(frame_req_id, "当前没有活动会话。").await?;
                    return Ok(());
                };
                let state = if self.state.busy_threads.lock().await.contains(&active) {
                    "运行中"
                } else {
                    "空闲"
                };
                self.reply_text(
                    frame_req_id,
                    &format!("当前会话：{active}\n状态：{state}\n工作目录：{}", self.config.cwd),
                )
                .await
            }
            "/stop" => {
                let active = self.state.routes.lock().await.active_thread(route_key);
                let Some(active) = active else {
                    self.reply_text(frame_req_id, "当前没有活动会话。").await?;
                    return Ok(());
                };
                let stopped = self.codex.interrupt(&active).await?;
                self.state.busy_threads.lock().await.remove(&active);
                self.reply_text(
                    frame_req_id,
                    if stopped {
                        "已发送中断。"
                    } else {
                        "当前没有可中断的运行轮次。"
                    },
                )
                .await
            }
            _ => self.reply_text(frame_req_id, "未知命令。发送 /help 查看命令。").await,
        }
    }

    async fn handle_task(
        self: &Arc<Self>,
        frame_req_id: &str,
        route_key: &str,
        text: &str,
        force_new: bool,
    ) -> Result<()> {
        let mut routes = self.state.routes.lock().await;
        let mut thread_id = if force_new {
            None
        } else {
            routes.active_thread(route_key)
        };
        if let Some(existing) = &thread_id {
            if self.state.busy_threads.lock().await.contains(existing) {
                let stream_id = req_id("stream");
                self.reply_stream(
                    frame_req_id,
                    &stream_id,
                    "当前 Codex 会话还在运行，这条消息已排队。",
                    false,
                )
                .await?;
                self.state
                    .queued_followups
                    .lock()
                    .await
                    .entry(existing.clone())
                    .or_default()
                    .push_back(QueuedFollowup {
                        frame_req_id: frame_req_id.to_string(),
                        stream_id,
                        text: text.to_string(),
                    });
                drop(routes);
                return Ok(());
            }
        }
        if thread_id.is_none() {
            let new_thread_id = self.codex.start_thread().await?;
            routes.add_task(route_key, &new_thread_id, &compact_title(text))?;
            thread_id = Some(new_thread_id);
        } else if let Some(existing) = thread_id.clone() {
            match self.codex.resume_thread(&existing).await {
                Ok(()) => {
                    routes.set_active(route_key, &existing)?;
                }
                Err(err) if is_missing_rollout_error(&err) => {
                    eprintln!("[wecom] stale route thread={existing}; creating a new Codex thread");
                    routes.remove_task(route_key, &existing)?;
                    let new_thread_id = self.codex.start_thread().await?;
                    routes.add_task(route_key, &new_thread_id, &compact_title(text))?;
                    thread_id = Some(new_thread_id);
                }
                Err(err) => return Err(err),
            }
        }
        drop(routes);

        let thread_id = thread_id.context("missing thread id after routing")?;
        let stream_id = req_id("stream");
        self.begin_thinking_stream(thread_id.clone(), frame_req_id, &stream_id)
            .await?;
        self.state
            .busy_threads
            .lock()
            .await
            .insert(thread_id.clone());
        if let Err(err) = self
            .codex
            .start_turn(&thread_id, &remote_task_prompt(text))
            .await
        {
            self.state.busy_threads.lock().await.remove(&thread_id);
            self.append_stream(&thread_id, &format!("启动 Codex 任务失败：{err:#}"), true)
                .await?;
        }
        Ok(())
    }

    async fn run_next_queued_followup(self: &Arc<Self>, thread_id: &str) -> Result<()> {
        let next = {
            let mut queues = self.state.queued_followups.lock().await;
            let next = queues
                .get_mut(thread_id)
                .and_then(|queue| queue.pop_front());
            if queues.get(thread_id).is_some_and(VecDeque::is_empty) {
                queues.remove(thread_id);
            }
            next
        };
        let Some(next) = next else {
            return Ok(());
        };

        self.begin_thinking_stream(thread_id.to_string(), &next.frame_req_id, &next.stream_id)
            .await?;
        self.state
            .busy_threads
            .lock()
            .await
            .insert(thread_id.to_string());
        if let Err(err) = self
            .codex
            .start_turn(thread_id, &remote_task_prompt(&next.text))
            .await
        {
            self.state.busy_threads.lock().await.remove(thread_id);
            self.append_stream(thread_id, &format!("启动排队任务失败：{err:#}"), true)
                .await?;
        }
        Ok(())
    }

    async fn codex_notification_loop(self: Arc<Self>, mut rx: mpsc::UnboundedReceiver<Value>) {
        while let Some(value) = rx.recv().await {
            let method = value.get("method").and_then(Value::as_str).unwrap_or("");
            let params = value.get("params").unwrap_or(&Value::Null);
            let thread_id = params.get("threadId").and_then(Value::as_str).unwrap_or("");
            match method {
                "turn/started" => {
                    if !thread_id.is_empty() {
                        eprintln!("[codex:event] turn/started thread={thread_id}");
                    }
                }
                "item/completed" => {
                    let Some(item) = params.get("item") else {
                        continue;
                    };
                    let item_type = item.get("type").and_then(Value::as_str).unwrap_or("");
                    eprintln!("[codex:event] item/completed type={item_type} thread={thread_id}");
                    if thread_id.is_empty() {
                        continue;
                    }
                    match item_type {
                        "agentMessage" => {
                            if let Some(text) = item.get("text").and_then(Value::as_str) {
                                let _ = self.append_completed_agent_message(thread_id, text).await;
                            }
                        }
                        "commandExecution" => {
                            let summary = command_execution_summary(item);
                            if !summary.trim().is_empty() {
                                eprintln!("[codex:command] {}", summary.replace('\n', " | "));
                            }
                        }
                        _ => {}
                    }
                }
                "item/agentMessage/delta" => {
                    if let Some(delta) = params.get("delta").and_then(Value::as_str) {
                        if !thread_id.is_empty() {
                            let _ = self.append_stream(thread_id, delta, false).await;
                        }
                    }
                }
                "turn/completed" => {
                    if !thread_id.is_empty() {
                        eprintln!("[codex:event] turn/completed thread={thread_id}");
                        if self.stream_is_empty(thread_id).await {
                            match self.codex.read_thread(thread_id).await {
                                Ok(result) => {
                                    if let Some(text) = last_agent_message_from_thread(&result) {
                                        let _ = self.append_stream(thread_id, &text, false).await;
                                    }
                                }
                                Err(err) => {
                                    eprintln!("[codex:event] thread/read fallback failed: {err:#}");
                                }
                            }
                        }
                        let _ = self.finish_stream(thread_id).await;
                        self.state.busy_threads.lock().await.remove(thread_id);
                        let _ = self.run_next_queued_followup(thread_id).await;
                    }
                }
                "error" => {
                    if !thread_id.is_empty() {
                        let _ = self
                            .append_stream(
                                thread_id,
                                &format!("\n错误：{}", protocol_error(params)),
                                true,
                            )
                            .await;
                        self.state.busy_threads.lock().await.remove(thread_id);
                        let _ = self.run_next_queued_followup(thread_id).await;
                    }
                }
                _ => {}
            }
        }
    }

    async fn codex_request_loop(self: Arc<Self>, mut rx: mpsc::UnboundedReceiver<Value>) {
        while let Some(value) = rx.recv().await {
            let Some(id) = value.get("id").and_then(value_id) else {
                continue;
            };
            let method = value.get("method").and_then(Value::as_str).unwrap_or("");
            let params = value.get("params").unwrap_or(&Value::Null);
            let thread_id = params.get("threadId").and_then(Value::as_str).unwrap_or("");
            if !thread_id.is_empty() {
                let detail = summarize_approval(method, params);
                eprintln!(
                    "[codex:approval] remote_approval={} {}",
                    self.config.remote_approval,
                    detail.replace('\n', " | ")
                );
            }
            let accept = self.config.remote_approval == "accept";
            let result = approval_result(method, accept);
            if let Err(err) = self.codex.respond(id, result).await {
                eprintln!("[codex:approval] failed to respond: {err:#}");
            }
        }
    }

    async fn begin_thinking_stream(
        self: &Arc<Self>,
        thread_id: String,
        frame_req_id: &str,
        stream_id: &str,
    ) -> Result<()> {
        let started_at = now_ms();
        self.state.thread_replies.lock().await.insert(
            thread_id.clone(),
            ThreadReply {
                frame_req_id: frame_req_id.to_string(),
                stream_id: stream_id.to_string(),
                content: String::new(),
                started_at,
            },
        );
        self.send_thinking_status(&thread_id).await?;
        Ok(())
    }

    async fn send_thinking_status(&self, thread_id: &str) -> Result<()> {
        let replies = self.state.thread_replies.lock().await;
        let Some(reply) = replies.get(thread_id) else {
            return Ok(());
        };
        let frame_req_id = reply.frame_req_id.clone();
        let stream_id = reply.stream_id.clone();
        let content = thinking_status(reply.started_at);
        drop(replies);
        self.reply_stream(&frame_req_id, &stream_id, &content, false)
            .await
    }

    async fn append_stream(&self, thread_id: &str, delta: &str, finish: bool) -> Result<()> {
        let mut replies = self.state.thread_replies.lock().await;
        let Some(reply) = replies.get_mut(thread_id) else {
            return Ok(());
        };
        reply.content.push_str(delta);
        if !finish {
            return Ok(());
        }
        let frame_req_id = reply.frame_req_id.clone();
        let stream_id = reply.stream_id.clone();
        let started_at = reply.started_at;
        let mut content = compact_final_reply(&reply.content);
        if finish {
            replies.remove(thread_id);
        }
        drop(replies);
        content = prepend_elapsed_summary(content, started_at);
        append_artifact_summary(&mut content, &self.config.cwd, started_at);
        self.reply_stream(&frame_req_id, &stream_id, &content, finish)
            .await
    }

    async fn append_completed_agent_message(&self, thread_id: &str, text: &str) -> Result<()> {
        let mut replies = self.state.thread_replies.lock().await;
        let Some(reply) = replies.get_mut(thread_id) else {
            return Ok(());
        };
        let current = reply.content.trim();
        let completed = text.trim();
        let addition = if completed.is_empty() || current == completed {
            String::new()
        } else if let Some(stripped) = completed.strip_prefix(current) {
            stripped.to_string()
        } else if current.is_empty() {
            completed.to_string()
        } else {
            format!("\n\n{completed}")
        };
        drop(replies);
        if addition.is_empty() {
            Ok(())
        } else {
            self.append_stream(thread_id, &addition, false).await
        }
    }

    async fn stream_is_empty(&self, thread_id: &str) -> bool {
        self.state
            .thread_replies
            .lock()
            .await
            .get(thread_id)
            .map(|reply| reply.content.trim().is_empty())
            .unwrap_or(false)
    }

    async fn finish_stream(&self, thread_id: &str) -> Result<()> {
        {
            let mut replies = self.state.thread_replies.lock().await;
            if let Some(reply) = replies.get_mut(thread_id) {
                if reply.content.trim().is_empty() {
                    reply.content = "任务完成。".to_string();
                }
            }
        }
        self.append_stream(thread_id, "", true).await
    }
}

