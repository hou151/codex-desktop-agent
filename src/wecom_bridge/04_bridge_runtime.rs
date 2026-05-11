fn strip_direct_shell_suffix(text: &str) -> &str {
    let suffixes = [
        "，只回复最终结果",
        "，只返回最终结果",
        "，只回复结果",
        "，只返回结果",
        "，仅回复最终结果",
        "，并只回复最终结果",
        "，并只回复结果",
        ", only reply final result",
        ", only return final result",
        ", just reply final result",
        ", just return final result",
    ];
    let mut end = text.len();
    let lower = text.to_ascii_lowercase();
    for suffix in suffixes {
        let haystack = if suffix.is_ascii() {
            lower.as_str()
        } else {
            text
        };
        if let Some(index) = haystack.find(suffix) {
            end = end.min(index);
        }
    }
    &text[..end]
}

fn format_direct_shell_output(output: &std::process::Output) -> String {
    let stdout = String::from_utf8_lossy(&output.stdout).trim().to_string();
    let stderr = String::from_utf8_lossy(&output.stderr).trim().to_string();
    if output.status.success() {
        if !stdout.is_empty() {
            return tail_chars(&stdout, 6_000);
        }
        if !stderr.is_empty() {
            return tail_chars(&stderr, 6_000);
        }
        return "命令已完成。".to_string();
    }

    let code = output
        .status
        .code()
        .map(|code| code.to_string())
        .unwrap_or_else(|| "unknown".to_string());
    let mut message = format!("命令失败（退出码 {code}）。");
    if !stderr.is_empty() {
        message.push('\n');
        message.push_str(&tail_chars(&stderr, 4_000));
    }
    if !stdout.is_empty() {
        message.push_str("\n\n标准输出：\n");
        message.push_str(&tail_chars(&stdout, 2_000));
    }
    message
}

fn remote_task_prompt(text: &str) -> String {
    format!(
        "{text}\n\n企业微信远程回复要求：只在任务完成后给最终结果，不要粘贴完整命令日志、调试日志或流式过程。如果完成了构建、打包或生成文件，请在最终结果中列出可交付文件的绝对路径。"
    )
}

fn compact_final_reply(text: &str) -> String {
    let trimmed = text.trim();
    if trimmed.is_empty() {
        return "任务完成。".to_string();
    }
    let chars = trimmed.chars().count();
    if chars <= 6_000 {
        trimmed.to_string()
    } else {
        let head = trimmed.chars().take(5_600).collect::<String>();
        format!("{head}\n\n...结果较长，已截断；完整内容请在 Codex Desktop 中查看。")
    }
}

fn append_artifact_summary(message: &mut String, cwd: &str, started_at: u64) {
    let artifacts = collect_recent_artifacts(cwd, started_at);
    if artifacts.is_empty() {
        return;
    }
    message.push_str("\n\n构建产物：");
    for artifact in artifacts.into_iter().take(8) {
        message.push_str("\n- ");
        message.push_str(&artifact);
    }
}

fn collect_recent_artifacts(cwd: &str, started_at: u64) -> Vec<String> {
    let cwd = PathBuf::from(cwd);
    let mut roots = Vec::new();
    for relative in ["dist", "build", "target/release", "target", "."] {
        let path = cwd.join(relative);
        if path.exists() {
            roots.push(path);
        }
    }

    let mut seen = HashSet::new();
    let mut artifacts = Vec::new();
    for root in roots {
        collect_recent_artifacts_inner(&root, 0, started_at, &mut seen, &mut artifacts);
    }
    artifacts.sort_by(|left, right| right.1.cmp(&left.1));
    artifacts.into_iter().map(|(_, _, label)| label).collect()
}

fn collect_recent_artifacts_inner(
    path: &Path,
    depth: usize,
    started_at: u64,
    seen: &mut HashSet<PathBuf>,
    artifacts: &mut Vec<(PathBuf, u64, String)>,
) {
    if depth > 4 {
        return;
    }
    let Ok(entries) = std::fs::read_dir(path) else {
        return;
    };
    for entry in entries.flatten() {
        let path = entry.path();
        let Ok(metadata) = entry.metadata() else {
            continue;
        };
        if metadata.is_dir() {
            let name = path
                .file_name()
                .and_then(|name| name.to_str())
                .unwrap_or("");
            if matches!(name, ".git" | "debug" | "deps" | "incremental") {
                continue;
            }
            collect_recent_artifacts_inner(&path, depth + 1, started_at, seen, artifacts);
            continue;
        }
        if !metadata.is_file() || metadata.len() == 0 || !is_artifact_path(&path) {
            continue;
        }
        let modified_at = metadata
            .modified()
            .ok()
            .and_then(|time| time.duration_since(UNIX_EPOCH).ok())
            .map(|duration| duration.as_millis() as u64)
            .unwrap_or(0);
        if modified_at + 1_000 < started_at {
            continue;
        }
        let canonical = path.canonicalize().unwrap_or_else(|_| path.clone());
        if !seen.insert(canonical.clone()) {
            continue;
        }
        let label = format!(
            "{} ({})",
            canonical.display(),
            format_file_size(metadata.len())
        );
        artifacts.push((canonical, modified_at, label));
    }
}

fn is_artifact_path(path: &Path) -> bool {
    let file_name = path
        .file_name()
        .and_then(|name| name.to_str())
        .unwrap_or("")
        .to_ascii_lowercase();
    let extension = path
        .extension()
        .and_then(|extension| extension.to_str())
        .unwrap_or("")
        .to_ascii_lowercase();
    matches!(
        extension.as_str(),
        "deb"
            | "rpm"
            | "appimage"
            | "apk"
            | "ipa"
            | "exe"
            | "msi"
            | "dmg"
            | "pkg"
            | "zip"
            | "7z"
            | "snap"
            | "tar"
            | "tgz"
            | "gz"
            | "xz"
            | "zst"
    ) || file_name.ends_with(".tar.gz")
        || file_name.ends_with(".tar.xz")
        || file_name.ends_with(".tar.zst")
}

fn format_file_size(bytes: u64) -> String {
    const UNITS: &[&str] = &["B", "KB", "MB", "GB"];
    let mut value = bytes as f64;
    let mut unit = 0;
    while value >= 1024.0 && unit + 1 < UNITS.len() {
        value /= 1024.0;
        unit += 1;
    }
    if unit == 0 {
        format!("{} {}", bytes, UNITS[unit])
    } else {
        format!("{value:.1} {}", UNITS[unit])
    }
}

fn command_execution_summary(item: &Value) -> String {
    let command = item.get("command").and_then(Value::as_str).unwrap_or("");
    if command.trim().is_empty() {
        return String::new();
    }
    let status = item.get("status").and_then(Value::as_str).unwrap_or("done");
    let output = item
        .get("aggregatedOutput")
        .and_then(Value::as_str)
        .unwrap_or("")
        .trim();
    let mut summary = format!("命令执行：{status}\n$ {command}");
    if !output.is_empty() {
        summary.push('\n');
        summary.push_str(&tail_chars(output, 4_000));
    }
    summary
}

fn last_agent_message_from_thread(result: &Value) -> Option<String> {
    let thread = result.get("thread").unwrap_or(result);
    let turns = thread.get("turns").and_then(Value::as_array)?;
    for turn in turns.iter().rev() {
        let Some(items) = turn.get("items").and_then(Value::as_array) else {
            continue;
        };
        for item in items.iter().rev() {
            if item.get("type").and_then(Value::as_str) != Some("agentMessage") {
                continue;
            }
            let text = item.get("text").and_then(Value::as_str)?.trim();
            if !text.is_empty() {
                return Some(text.to_string());
            }
        }
    }
    None
}

fn compact_json(value: &Value, limit: usize) -> String {
    let text = serde_json::to_string(value).unwrap_or_else(|_| value.to_string());
    if text.chars().count() <= limit {
        text
    } else {
        format!(
            "{}…",
            text.chars()
                .take(limit.saturating_sub(1))
                .collect::<String>()
        )
    }
}

fn protocol_error(error: &Value) -> String {
    error
        .get("message")
        .and_then(Value::as_str)
        .map(str::to_string)
        .unwrap_or_else(|| compact_json(error, 500))
}

fn is_missing_rollout_error(error: &anyhow::Error) -> bool {
    let message = error.to_string().to_ascii_lowercase();
    message.contains("no rollout found")
        || message.contains("thread not found")
        || message.contains("session not found")
}

fn approval_result(method: &str, accept: bool) -> Value {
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

fn summarize_approval(method: &str, params: &Value) -> String {
    if method == "item/commandExecution/requestApproval" {
        let command = params.get("command").and_then(Value::as_str).unwrap_or("");
        let cwd = params.get("cwd").and_then(Value::as_str).unwrap_or("");
        let reason = params.get("reason").and_then(Value::as_str).unwrap_or("");
        return format!("命令：{command}\n目录：{cwd}\n原因：{reason}");
    }
    format!("{method}: {}", compact_json(params, 800))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn thinking_status_does_not_show_a_stale_timer() {
        let started_at = now_ms().saturating_sub(65_000);
        assert_eq!(thinking_status(started_at), "思考中...");
    }

    #[test]
    fn final_reply_includes_elapsed_seconds() {
        let started_at = now_ms().saturating_sub(8_000);
        let reply = prepend_elapsed_summary("OK".to_string(), started_at);
        assert!(reply.starts_with("用时 "));
        assert!(reply.contains("秒\n\nOK"));
    }

    #[test]
    fn direct_shell_command_parses_chinese_fast_path() {
        assert_eq!(
            direct_shell_command("运行 bash 命令 sleep 8 && echo OK，只回复最终结果").as_deref(),
            Some("sleep 8 && echo OK")
        );
        assert_eq!(
            direct_shell_command("执行 shell 命令：pwd，只返回结果").as_deref(),
            Some("pwd")
        );
    }

    #[test]
    fn direct_shell_command_ignores_regular_chat() {
        assert!(direct_shell_command("帮我检查这个项目为什么构建慢").is_none());
    }
}
