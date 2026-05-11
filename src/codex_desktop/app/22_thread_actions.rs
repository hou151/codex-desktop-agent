pub(crate) fn quota_window_summary(windows: &[RateLimitWindowInfo]) -> String {
    windows
        .iter()
        .map(|window| format!("{}{:.0}%", window.window, window.remaining_percent))
        .collect::<Vec<_>>()
        .join(" · ")
}

pub(crate) fn quota_menu_summary(display: Option<&RateLimitDisplay>, language: Language) -> String {
    display
        .map(|display| quota_window_summary(&display.windows))
        .filter(|summary| !summary.trim().is_empty())
        .unwrap_or_else(|| language.tr("quota_loading").to_string())
}

pub(crate) fn collect_rate_limit_windows(value: &Value, output: &mut Vec<RateLimitWindowInfo>) {
    if let Some(by_id) = value.get("rateLimitsByLimitId").and_then(Value::as_object) {
        for (id, snapshot) in by_id {
            collect_rate_limit_snapshot(id, snapshot, output);
        }
        return;
    }
    if let Some(rate_limits) = value.get("rateLimits") {
        collect_rate_limit_windows(rate_limits, output);
        return;
    }
    match value {
        Value::Array(items) => {
            for item in items {
                collect_rate_limit_windows(item, output);
            }
        }
        Value::Object(object) => {
            if object.contains_key("primary") || object.contains_key("usedPercent") {
                collect_rate_limit_snapshot("limit", value, output);
            } else {
                for (id, item) in object {
                    collect_rate_limit_snapshot(id, item, output);
                }
            }
        }
        _ => {}
    }
}

pub(crate) fn collect_rate_limit_snapshot(id: &str, value: &Value, output: &mut Vec<RateLimitWindowInfo>) {
    let name = value
        .get("limitName")
        .and_then(Value::as_str)
        .or_else(|| value.get("limitId").and_then(Value::as_str))
        .unwrap_or(id);
    if let Some(primary) = value.get("primary") {
        if let Some(info) = parse_rate_limit_window(name, primary) {
            output.push(info);
        }
    }
    if let Some(secondary) = value.get("secondary").filter(|item| !item.is_null()) {
        if let Some(info) = parse_rate_limit_window(name, secondary) {
            output.push(info);
        }
    }
    if value.get("usedPercent").is_some() || value.get("remainingPercent").is_some() {
        if let Some(info) = parse_rate_limit_window(name, value) {
            output.push(info);
        }
    }
}

pub(crate) fn parse_rate_limit_window(name: &str, value: &Value) -> Option<RateLimitWindowInfo> {
    let used_percent = value
        .get("usedPercent")
        .and_then(Value::as_f64)
        .map(normalize_percent)
        .or_else(|| {
            let remaining = value.get("remainingPercent").and_then(Value::as_f64)?;
            Some(100.0 - normalize_percent(remaining))
        })?;
    let remaining_percent = value
        .get("remainingPercent")
        .and_then(Value::as_f64)
        .map(normalize_percent)
        .unwrap_or_else(|| 100.0 - used_percent)
        .clamp(0.0, 100.0);
    let window_minutes = value.get("windowDurationMins").and_then(Value::as_u64);
    let reset_at = value
        .get("resetAt")
        .or_else(|| value.get("resetsAt"))
        .and_then(Value::as_str)
        .map(str::to_string);
    let window = window_minutes
        .map(format_window_minutes)
        .or_else(|| reset_at.as_deref().map(|reset| format!("reset {reset}")))
        .unwrap_or_else(|| "window".to_string());
    Some(RateLimitWindowInfo {
        name: name.to_string(),
        window,
        window_minutes,
        reset_at,
        remaining_percent,
    })
}

pub(crate) fn normalize_percent(value: f64) -> f32 {
    value as f32
}

pub(crate) fn format_window_minutes(minutes: u64) -> String {
    if minutes >= 10_080 && minutes.is_multiple_of(10_080) {
        format!("{}w", minutes / 10_080)
    } else if minutes >= 1_440 && minutes.is_multiple_of(1_440) {
        format!("{}d", minutes / 1_440)
    } else if minutes >= 60 && minutes.is_multiple_of(60) {
        format!("{}h", minutes / 60)
    } else if minutes >= 60 {
        format!("{}h {}m", minutes / 60, minutes % 60)
    } else {
        format!("{minutes}m")
    }
}

#[allow(dead_code)]
pub(crate) fn format_token_count(tokens: u64) -> String {
    if tokens >= 1_000_000 {
        let value = tokens as f64 / 1_000_000.0;
        if tokens.is_multiple_of(1_000_000) {
            format!("{value:.0}m")
        } else {
            format!("{value:.1}m")
        }
    } else if tokens >= 1_000 {
        format!("{}k", (tokens + 500) / 1_000)
    } else {
        tokens.to_string()
    }
}

pub(crate) fn summarize_rate_limit_snapshot(value: &Value) -> String {
    let name = value
        .get("limitName")
        .and_then(Value::as_str)
        .or_else(|| value.get("limitId").and_then(Value::as_str))
        .unwrap_or("limit");
    let primary = value
        .get("primary")
        .map(summarize_rate_limit_window)
        .unwrap_or_else(|| "primary unknown".to_string());
    let secondary = value
        .get("secondary")
        .filter(|item| !item.is_null())
        .map(summarize_rate_limit_window);
    if let Some(secondary) = secondary {
        format!("{name}: {primary}; {secondary}")
    } else {
        format!("{name}: {primary}")
    }
}

pub(crate) fn summarize_rate_limit_window(value: &Value) -> String {
    let used = value
        .get("usedPercent")
        .and_then(Value::as_f64)
        .unwrap_or(0.0);
    let duration = value
        .get("windowDurationMins")
        .and_then(Value::as_u64)
        .map(|mins| format!("{mins}m"))
        .unwrap_or_else(|| "window".to_string());
    format!("{used:.1}% used / {duration}")
}

pub(crate) fn summarize_plan_update(value: &Value) -> String {
    let mut lines = Vec::new();
    if let Some(explanation) = value.get("explanation").and_then(Value::as_str) {
        if !explanation.trim().is_empty() {
            lines.push(explanation.to_string());
        }
    }
    if let Some(plan) = value.get("plan").and_then(Value::as_array) {
        for step in plan {
            let label = step.get("step").and_then(Value::as_str).unwrap_or("");
            let status = step
                .get("status")
                .and_then(Value::as_str)
                .unwrap_or("pending");
            if !label.trim().is_empty() {
                lines.push(format!("[{status}] {label}"));
            }
        }
    }
    lines.join("\n")
}

pub(crate) fn compact_json(value: &Value, limit: usize) -> String {
    truncate_chars(&value.to_string(), limit)
}

pub(crate) fn decode_base64_lossy(raw: &str) -> String {
    general_purpose::STANDARD
        .decode(raw)
        .map(|bytes| String::from_utf8_lossy(&bytes).to_string())
        .unwrap_or_else(|_| raw.to_string())
}

pub(crate) fn collect_strings(value: Option<&Value>) -> Vec<String> {
    let mut values = Vec::new();
    collect_strings_inner(value.unwrap_or(&Value::Null), &mut values);
    values.sort();
    values.dedup();
    values
}

pub(crate) fn collect_strings_inner(value: &Value, values: &mut Vec<String>) {
    match value {
        Value::String(raw) => values.push(raw.to_string()),
        Value::Array(items) => {
            for item in items {
                collect_strings_inner(item, values);
            }
        }
        Value::Object(map) => {
            for value in map.values() {
                collect_strings_inner(value, values);
            }
        }
        _ => {}
    }
}

pub(crate) fn shell_command_args(command: &str) -> Vec<String> {
    #[cfg(target_os = "windows")]
    {
        vec!["cmd".to_string(), "/C".to_string(), command.to_string()]
    }
    #[cfg(not(target_os = "windows"))]
    {
        vec!["bash".to_string(), "-lc".to_string(), command.to_string()]
    }
}

pub(crate) fn truncate_chars(value: &str, limit: usize) -> String {
    if value.chars().count() <= limit {
        return value.to_string();
    }
    let mut output = value.chars().take(limit).collect::<String>();
    output.push_str("\n...[truncated]");
    output
}

pub(crate) fn make_absolute_path(cwd: &str, path: &str) -> PathBuf {
    let path = expand_tilde(path);
    if path.is_absolute() {
        path
    } else {
        PathBuf::from(cwd).join(path)
    }
}

pub(crate) fn is_image_path(path: &Path) -> bool {
    path.extension()
        .and_then(|extension| extension.to_str())
        .map(|extension| {
            matches!(
                extension.to_ascii_lowercase().as_str(),
                "png" | "jpg" | "jpeg" | "webp" | "gif" | "bmp" | "tif" | "tiff"
            )
        })
        .unwrap_or(false)
}

pub(crate) fn pick_attachment_paths(language: Language) -> std::result::Result<Vec<String>, String> {
    #[cfg(target_os = "linux")]
    {
        let output = Command::new("zenity")
            .arg("--file-selection")
            .arg("--multiple")
            .arg("--separator=\n")
            .arg(format!("--title={}", language.tr("select_files")))
            .output();
        picker_command_result(output, language)
    }
    #[cfg(target_os = "windows")]
    {
        let script = r#"
Add-Type -AssemblyName System.Windows.Forms
$dialog = New-Object System.Windows.Forms.OpenFileDialog
$dialog.Multiselect = $true
$dialog.Title = 'Select files'
if ($dialog.ShowDialog() -eq [System.Windows.Forms.DialogResult]::OK) {
  $dialog.FileNames -join "`n"
}
"#;
        let output = Command::new("powershell")
            .arg("-NoProfile")
            .arg("-STA")
            .arg("-Command")
            .arg(script)
            .output();
        return picker_command_result(output, language);
    }
    #[cfg(not(any(target_os = "linux", target_os = "windows")))]
    {
        Err(language.tr("file_picker_unavailable").to_string())
    }
}

pub(crate) fn picker_command_result(
    output: std::io::Result<std::process::Output>,
    language: Language,
) -> std::result::Result<Vec<String>, String> {
    match output {
        Ok(output) if output.status.success() => Ok(String::from_utf8_lossy(&output.stdout)
            .lines()
            .map(str::trim)
            .filter(|line| !line.is_empty())
            .map(str::to_string)
            .collect()),
        Ok(output) if output.status.code() == Some(1) => Ok(Vec::new()),
        Ok(output) => {
            let stderr = String::from_utf8_lossy(&output.stderr);
            let details = stderr.trim();
            if details.is_empty() {
                Err(language.tr("file_picker_unavailable").to_string())
            } else {
                Err(format!(
                    "{}: {details}",
                    language.tr("file_picker_unavailable")
                ))
            }
        }
        Err(err) => Err(format!("{}: {err}", language.tr("file_picker_unavailable"))),
    }
}

#[derive(Debug, Clone)]
pub(crate) struct FileChangeEntry {
    path: String,
    stats: DiffLineStats,
}

pub(crate) fn file_change_entries(value: Option<&Value>) -> Vec<FileChangeEntry> {
    match value {
        Some(Value::Array(changes)) => changes
            .iter()
            .map(|change| FileChangeEntry {
                path: file_change_path(change),
                stats: file_change_stats(change),
            })
            .collect(),
        Some(Value::Object(changes)) => changes
            .iter()
            .map(|(path, change)| FileChangeEntry {
                path: path.to_string(),
                stats: file_change_stats(change),
            })
            .collect(),
        _ => Vec::new(),
    }
}

pub(crate) fn file_change_path(change: &Value) -> String {
    for key in ["path", "filePath", "newPath", "name"] {
        if let Some(path) = change.get(key).and_then(Value::as_str) {
            if !path.trim().is_empty() {
                return path.to_string();
            }
        }
    }
    "unknown".to_string()
}

pub(crate) fn file_change_stats(change: &Value) -> DiffLineStats {
    for key in ["diff", "unified_diff", "patch"] {
        if let Some(diff) = change.get(key).and_then(Value::as_str) {
            return diff_line_stats(diff);
        }
    }
    match change.get("type").and_then(Value::as_str) {
        Some("add") => DiffLineStats::new(change_content_line_count(change), 0),
        Some("delete") => DiffLineStats::new(0, change_content_line_count(change)),
        _ => DiffLineStats::new(0, 0),
    }
}

pub(crate) fn change_content_line_count(change: &Value) -> usize {
    ["content", "old_content", "oldContent"]
        .into_iter()
        .find_map(|key| change.get(key).and_then(Value::as_str))
        .map(|content| content.lines().count())
        .unwrap_or(0)
}

pub(crate) fn diff_line_stats(diff: &str) -> DiffLineStats {
    let mut additions = 0usize;
    let mut deletions = 0usize;
    for line in diff.lines() {
        if line.starts_with("+++") || line.starts_with("---") {
            continue;
        }
        if line.starts_with('+') {
            additions += 1;
        } else if line.starts_with('-') {
            deletions += 1;
        }
    }
    DiffLineStats::new(additions, deletions)
}

pub(crate) fn diff_summary_from_unified_diff(diff: &str) -> Option<DiffSummary> {
    let stats = diff_line_stats(diff);
    let mut files = diff
        .lines()
        .filter(|line| line.starts_with("diff --git "))
        .count();
    if files == 0 {
        files = diff
            .lines()
            .filter(|line| line.starts_with("+++ ") && !line.starts_with("+++ /dev/null"))
            .count();
    }
    if files == 0 && !stats.is_empty() {
        files = 1;
    }
    let summary = DiffSummary {
        files,
        additions: stats.additions,
        deletions: stats.deletions,
    };
    (!summary.is_empty()).then_some(summary)
}

pub(crate) fn unified_diff_status(diff: &str, turn_running: bool, language: Language) -> Option<String> {
    let summary = diff_summary_from_unified_diff(diff)?;
    let paths = unified_diff_paths(diff);
    let counts = diff_count_text(summary.additions, summary.deletions);
    let completed = !turn_running;
    Some(match (language, completed, paths.as_slice()) {
        (Language::Zh, false, [path]) => format!("正在编辑 {} {counts}", compact_status_path(path)),
        (Language::Zh, false, _) => format!("正在编辑 {} 个文件 {counts}", summary.files),
        (Language::Zh, true, [path]) => format!("已编辑 {} {counts}", compact_status_path(path)),
        (Language::Zh, true, _) => format!("已编辑 {} 个文件 {counts}", summary.files),
        (Language::En, false, [path]) => format!("Editing {} {counts}", compact_status_path(path)),
        (Language::En, false, _) => format!("Editing {} files {counts}", summary.files),
        (Language::En, true, [path]) => format!("Edited {} {counts}", compact_status_path(path)),
        (Language::En, true, _) => format!("Edited {} files {counts}", summary.files),
    })
}

pub(crate) fn unified_diff_paths(diff: &str) -> Vec<String> {
    let mut paths = Vec::new();
    for line in diff.lines() {
        if let Some(rest) = line.strip_prefix("diff --git ") {
            let mut parts = rest.split_whitespace();
            let _old = parts.next();
            if let Some(new_path) = parts.next() {
                paths.push(new_path.trim_start_matches("b/").to_string());
            }
            continue;
        }
        if paths.is_empty() {
            if let Some(path) = line
                .strip_prefix("+++ ")
                .filter(|path| !path.starts_with("/dev/null"))
            {
                paths.push(path.trim_start_matches("b/").to_string());
            }
        }
    }
    paths.sort();
    paths.dedup();
    paths
}

pub(crate) fn file_change_status(
    entries: &[FileChangeEntry],
    command_count: usize,
    completed: bool,
    language: Language,
) -> Option<String> {
    if entries.is_empty() {
        return None;
    }
    let summary = diff_summary_from_entries(entries);
    let counts = diff_count_text(summary.additions, summary.deletions);
    Some(match (language, completed, entries.len()) {
        (Language::Zh, false, 1) => format!(
            "正在编辑 {} {counts}",
            compact_status_path(&entries[0].path)
        ),
        (Language::Zh, false, count) => format!("正在编辑 {count} 个文件 {counts}"),
        (Language::Zh, true, 1) => {
            format!("已编辑 {} {counts}", compact_status_path(&entries[0].path))
        }
        (Language::Zh, true, count) if command_count > 0 => format!(
            "已编辑 {count} 个文件, {}",
            command_count_status(command_count, language)
        ),
        (Language::Zh, true, count) => format!("已编辑 {count} 个文件 {counts}"),
        (Language::En, false, 1) => {
            format!("Editing {} {counts}", compact_status_path(&entries[0].path))
        }
        (Language::En, false, count) => format!("Editing {count} files {counts}"),
        (Language::En, true, 1) => {
            format!("Edited {} {counts}", compact_status_path(&entries[0].path))
        }
        (Language::En, true, count) if command_count > 0 => format!(
            "Edited {count} files, {}",
            command_count_status(command_count, language)
        ),
        (Language::En, true, count) => format!("Edited {count} files {counts}"),
    })
}

pub(crate) fn diff_summary_from_entries(entries: &[FileChangeEntry]) -> DiffSummary {
    let mut additions = 0usize;
    let mut deletions = 0usize;
    for entry in entries {
        additions += entry.stats.additions;
        deletions += entry.stats.deletions;
    }
    DiffSummary {
        files: entries.len(),
        additions,
        deletions,
    }
}

pub(crate) fn diff_count_text(additions: usize, deletions: usize) -> String {
    format!("+{additions} -{deletions}")
}

pub(crate) fn compact_status_path(path: &str) -> String {
    let file_name = Path::new(path)
        .file_name()
        .and_then(|name| name.to_str())
        .unwrap_or(path);
    compact_activity_text(file_name, 42)
}

pub(crate) fn command_running_status(command: &str, language: Language) -> String {
    match language {
        Language::Zh => format!("正在运行 {}", compact_activity_text(command, 120)),
        Language::En => format!("Running {}", compact_activity_text(command, 120)),
    }
}

pub(crate) fn command_count_status(count: usize, language: Language) -> String {
    match language {
        Language::Zh => format!("已运行 {count} 条命令"),
        Language::En if count == 1 => "Ran 1 command".to_string(),
        Language::En => format!("Ran {count} commands"),
    }
}

pub(crate) fn codex_event_payload(params: &Value) -> &Value {
    params
        .get("payload")
        .or_else(|| params.get("event"))
        .unwrap_or(params)
}

pub(crate) fn event_activity_item_id(params: &Value) -> String {
    ["itemId", "item_id", "call_id", "process_id"]
        .into_iter()
        .find_map(|key| params.get(key).and_then(Value::as_str))
        .unwrap_or("")
        .to_string()
}

pub(crate) fn event_command_text(params: &Value) -> String {
    if let Some(command) = params.get("command").and_then(Value::as_str) {
        return command.to_string();
    }
    if let Some(cmd) = params
        .get("parsed_cmd")
        .and_then(Value::as_array)
        .and_then(|items| items.first())
        .and_then(|item| item.get("cmd"))
        .and_then(Value::as_str)
    {
        return cmd.to_string();
    }
    if let Some(command) = params.get("command").and_then(Value::as_array) {
        if command.len() >= 3
            && command
                .get(command.len() - 2)
                .and_then(Value::as_str)
                .is_some_and(|arg| arg == "-lc" || arg == "-c")
        {
            if let Some(script) = command.last().and_then(Value::as_str) {
                return script.to_string();
            }
        }
        return command
            .iter()
            .filter_map(Value::as_str)
            .collect::<Vec<_>>()
            .join(" ");
    }
    "command".to_string()
}

pub(crate) fn display_json_atom(value: &Value) -> String {
    value
        .as_str()
        .map(str::to_string)
        .unwrap_or_else(|| value.to_string())
}

pub(crate) fn thread_status_label(value: Option<&Value>) -> String {
    let Some(value) = value else {
        return "unknown".to_string();
    };
    if let Some(status) = value.as_str() {
        return status.to_string();
    }
    value
        .get("type")
        .and_then(Value::as_str)
        .map(|status| match status {
            "notLoaded" => "not loaded".to_string(),
            "systemError" => "system error".to_string(),
            other => other.to_string(),
        })
        .unwrap_or_else(|| display_json_atom(value))
}

pub(crate) fn protocol_error(value: &Value) -> String {
    value
        .get("message")
        .and_then(Value::as_str)
        .or_else(|| value.get("error").and_then(Value::as_str))
        .map(str::to_string)
        .unwrap_or_else(|| value.to_string())
}

pub(crate) fn thread_not_found_error(message: &str) -> bool {
    let lower = message.to_ascii_lowercase();
    lower.contains("not found")
        || lower.contains("not_found")
        || lower.contains("no rollout found")
        || lower.contains("no such thread")
        || lower.contains("unknown thread")
        || lower.contains("thread not")
        || lower.contains("does not exist")
        || lower.contains("404")
        || lower.contains("不存在")
        || lower.contains("没有找到")
}
