impl CodexDesktopApp {
fn reply_wecom_text(&self, frame_req_id: &str, text: &str) {
        let _ = self.wecom_tx.send(WeComCommand::ReplyText {
            frame_req_id: frame_req_id.to_string(),
            text: text.to_string(),
        });
    }

    fn reply_wecom_stream(&self, frame_req_id: &str, stream_id: &str, content: &str, finish: bool) {
        let _ = self.wecom_tx.send(WeComCommand::ReplyStream {
            frame_req_id: frame_req_id.to_string(),
            stream_id: stream_id.to_string(),
            content: content.to_string(),
            finish,
        });
    }

    fn append_wecom_stream(&mut self, thread_id: &str, delta: &str, finish: bool) {
        let interval = self
            .wecom_config
            .as_ref()
            .map(|config| config.stream_interval_ms)
            .unwrap_or(DEFAULT_WECOM_STREAM_INTERVAL_MS)
            .max(MIN_WECOM_STREAM_INTERVAL_MS);
        let Some(reply) = self.wecom_replies.get_mut(thread_id) else {
            return;
        };
        if !delta.trim().is_empty() {
            reply.final_started = true;
        }
        reply.content.push_str(delta);
        let elapsed = now_ms().saturating_sub(reply.last_sent_at);
        if !finish && elapsed < interval {
            return;
        }
        reply.last_sent_at = now_ms();
        let frame_req_id = reply.frame_req_id.clone();
        let stream_id = reply.stream_id.clone();
        let content = tail_chars(&reply.content, 12_000);
        if finish {
            self.wecom_replies.remove(thread_id);
        }
        self.reply_wecom_stream(&frame_req_id, &stream_id, &content, finish);
    }

    fn append_completed_wecom_agent_message(&mut self, thread_id: &str, text: &str) {
        let Some(reply) = self.wecom_replies.get_mut(thread_id) else {
            return;
        };
        let completed = text.trim();
        if completed.is_empty() {
            return;
        }
        reply.final_started = true;
        reply.content = completed.to_string();
        reply.last_sent_at = now_ms();
        let frame_req_id = reply.frame_req_id.clone();
        let stream_id = reply.stream_id.clone();
        let content = tail_chars(&reply.content, 12_000);
        self.reply_wecom_stream(&frame_req_id, &stream_id, &content, false);
    }

    fn finish_wecom_stream(&mut self, thread_id: &str) {
        if !self.wecom_replies.contains_key(thread_id) {
            return;
        }
        let needs_final = self
            .wecom_replies
            .get(thread_id)
            .is_some_and(|reply| !reply.final_started);
        if needs_final {
            if let Some(text) = self.last_assistant_message(thread_id) {
                self.append_completed_wecom_agent_message(thread_id, &text);
            }
        }
        let needs_fallback = self
            .wecom_replies
            .get(thread_id)
            .is_some_and(|reply| !reply.final_started || reply.content.trim().is_empty());
        if needs_fallback {
            self.append_completed_wecom_agent_message(thread_id, "任务完成。");
        }
        self.append_wecom_stream(thread_id, "", true);
    }

    fn last_assistant_message(&self, thread_id: &str) -> Option<String> {
        self.threads
            .iter()
            .find(|thread| thread.id == thread_id)?
            .messages
            .iter()
            .rev()
            .find(|message| message.role == Role::Assistant && !message.content.trim().is_empty())
            .map(|message| message.content.clone())
    }

    fn handle_wecom_item_completed(&mut self, params: &Value) {
        let thread_id = params.get("threadId").and_then(Value::as_str).unwrap_or("");
        let Some(item) = params.get("item") else {
            return;
        };
        if item.get("type").and_then(Value::as_str) == Some("agentMessage") {
            if let Some(text) = item.get("text").and_then(Value::as_str) {
                self.append_completed_wecom_agent_message(thread_id, text);
            }
        }
    }

    fn wecom_auto_approval_result(&mut self, method: &str, value: &Value) -> Option<Value> {
        let config = self.wecom_config.as_ref()?;
        let params = value.get("params").unwrap_or(&Value::Null);
        let thread_id = params.get("threadId").and_then(Value::as_str)?;
        if !self.wecom_replies.contains_key(thread_id) {
            return None;
        }
        let accept = config.remote_approval == "accept";
        let detail = summarize_wecom_approval(method, params);
        self.append_wecom_stream(
            thread_id,
            &format!(
                "\n\n远程审批：{}。\n{}",
                if accept {
                    "已自动允许"
                } else {
                    "已自动拒绝"
                },
                detail
            ),
            false,
        );
        Some(wecom_approval_result(method, accept))
    }

    fn handle_protocol_value(&mut self, value: Value) {
        if value.get("type").and_then(Value::as_str) == Some("event_msg") {
            if let Some(payload) = value.get("payload") {
                if let Some(event_type) = payload.get("type").and_then(Value::as_str) {
                    let wrapped = json!({ "params": payload });
                    self.handle_notification(event_type, &wrapped);
                    return;
                }
            }
        }

        let method = value
            .get("method")
            .and_then(Value::as_str)
            .map(str::to_string);
        let id = value.get("id").and_then(request_id_from_value);
        match (method, id) {
            (Some(method), Some(id)) => self.handle_server_request(id, &method, &value),
            (Some(method), None) => self.handle_notification(&method, &value),
            (None, Some(id)) => self.handle_response(id, &value),
            (None, None) => {}
        }
    }

    }
