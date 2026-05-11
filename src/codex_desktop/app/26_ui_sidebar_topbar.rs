#[cfg(test)]
mod tests {

    use super::*;

    #[test]
    fn parses_locale_language_prefixes() {
        assert_eq!(language_from_locale("zh_cn.utf-8"), Some(Language::Zh));
        assert_eq!(language_from_locale("en_us.utf-8"), Some(Language::En));
        assert_eq!(language_from_locale("ja_jp.utf-8"), None);
    }

    #[test]
    fn wraps_custom_skill_markdown_as_standard_skill() {
        let markdown = "# Workflow\n\nBuild a polished app.";
        let wrapped =
            skills_settings::normalize_custom_skill_markdown(markdown, "frontend-builder");
        assert!(wrapped.contains("name: \"frontend-builder\""));
        assert!(wrapped.contains("description:"));
        assert!(wrapped.contains("# Workflow"));
    }

    #[test]
    fn imports_custom_skill_text_into_isolated_home() {
        let path = std::env::temp_dir().join(format!("codex-desktop-skill-test-{}", now_ms()));
        let imported = skills_settings::install_custom_skill_text(
            "# Test Skill\n\nDo the work.",
            "My Skill!",
            &path,
        )
        .expect("install skill");
        assert_eq!(imported.name, "my-skill");
        let skill_md = path.join("skills").join("my-skill").join("SKILL.md");
        assert!(skill_md.is_file());
        let text = fs::read_to_string(skill_md).unwrap();
        assert!(text.contains("name: \"my-skill\""));
        let _ = fs::remove_dir_all(path);
    }

    #[test]
    fn parses_file_search_result() {
        let root = std::env::temp_dir().join("project");
        let root = root.display().to_string();
        let value = json!({
            "file_name": "main.rs",
            "path": "codex-desktop/src/main.rs",
            "root": root,
            "match_type": "file",
            "score": 109
        });
        let result = FileSearchResult::from_value(&value).expect("file search result");
        assert_eq!(result.file_name, "main.rs");
        assert_eq!(result.path, "codex-desktop/src/main.rs");
        assert_eq!(result.root, root);
        assert_eq!(result.score, 109);
    }

    #[test]
    fn summarizes_token_usage() {
        let value = json!({
            "total": {
                "totalTokens": 120,
                "inputTokens": 80,
                "cachedInputTokens": 20,
                "outputTokens": 40,
                "reasoningOutputTokens": 12
            },
            "modelContextWindow": 1000
        });
        assert_eq!(
            summarize_token_usage(Some(&value)),
            "tokens: 120/1000 in 80 out 40"
        );
    }

    #[test]
    fn counts_unified_diff_lines_like_codex_status() {
        let diff = "\
diff --git a/page_template.html b/page_template.html
--- a/page_template.html
+++ b/page_template.html
@@ -1,3 +1,4 @@
 keep
-old
+new
+another
diff --git a/app.py b/app.py
--- a/app.py
+++ b/app.py
@@ -8,2 +8,1 @@
-gone
 stay
";
        let summary = diff_summary_from_unified_diff(diff).expect("summary");
        assert_eq!(summary.files, 2);
        assert_eq!(summary.additions, 2);
        assert_eq!(summary.deletions, 2);
    }

    #[test]
    fn formats_turn_diff_status_like_live_edit_activity() {
        let diff = "\
diff --git a/codex_status_probe_done.txt b/codex_status_probe_done.txt
--- /dev/null
+++ b/codex_status_probe_done.txt
@@ -0,0 +1,2 @@
+done-01
+done-02
";
        assert_eq!(
            unified_diff_status(diff, true, Language::Zh).as_deref(),
            Some("正在编辑 codex_status_probe_done.txt +2 -0")
        );
    }

    #[test]
    fn formats_live_file_edit_status_with_counts() {
        let path = std::env::temp_dir()
            .join("project")
            .join("page_template.html")
            .display()
            .to_string();
        let changes = json!([
            {
                "path": path,
                "diff": "@@ -1 +1,2 @@\n-old\n+new\n+another\n"
            }
        ]);
        let entries = file_change_entries(Some(&changes));
        assert_eq!(
            file_change_status(&entries, 0, false, Language::Zh).as_deref(),
            Some("正在编辑 page_template.html +2 -1")
        );
    }

    #[test]
    fn parses_patch_apply_changes_from_codex_event() {
        let path = std::env::temp_dir()
            .join("project")
            .join("codex_status_probe.txt")
            .display()
            .to_string();
        let mut changes = serde_json::Map::new();
        changes.insert(
            path,
            json!({
                "type": "add",
                "content": "probe-01\nprobe-02\nprobe-03\n"
            }),
        );
        let changes = Value::Object(changes);
        let entries = file_change_entries(Some(&changes));
        let summary = diff_summary_from_entries(&entries);
        assert_eq!(summary.files, 1);
        assert_eq!(summary.additions, 3);
        assert_eq!(summary.deletions, 0);
        assert_eq!(
            file_change_status(&entries, 0, false, Language::Zh).as_deref(),
            Some("正在编辑 codex_status_probe.txt +3 -0")
        );
    }

    #[test]
    fn preserves_patch_counts_when_later_file_event_has_no_diff() {
        let path = std::env::temp_dir()
            .join("project")
            .join("codex_status_probe.txt")
            .display()
            .to_string();
        let mut rich_map = serde_json::Map::new();
        rich_map.insert(
            path.clone(),
            json!({
                "type": "add",
                "content": "probe-01\nprobe-02\n"
            }),
        );
        let rich_changes = Value::Object(rich_map);
        let empty_changes = json!([
            {
                "path": path,
                "type": "add"
            }
        ]);
        let mut activity = TurnActivity::new();
        activity.record_file_changes(Some(&rich_changes), false, Language::Zh);
        activity.record_file_changes(Some(&empty_changes), false, Language::Zh);
        assert_eq!(
            activity.steps.last().map(String::as_str),
            Some("正在编辑 codex_status_probe.txt +2 -0")
        );
    }

    #[test]
    fn extracts_shell_script_from_exec_event_command_array() {
        let event = json!({
            "command": ["/bin/bash", "-lc", "sleep 8"],
            "call_id": "call_1"
        });
        assert_eq!(event_command_text(&event), "sleep 8");
        assert_eq!(event_activity_item_id(&event), "call_1");
    }

    #[test]
    fn recognizes_stale_thread_archive_errors() {
        assert!(thread_not_found_error("thread not found"));
        assert!(thread_not_found_error("No such thread: abc"));
        assert!(thread_not_found_error(
            "no rollout found for thread id 019df741-7e10-7850-a34b-88a38b3a1880"
        ));
        assert!(thread_not_found_error("404 {\"message\":\"not_found\"}"));
        assert!(thread_not_found_error("没有找到这个会话"));
        assert!(!thread_not_found_error("401 Unauthorized"));
        assert!(!thread_not_found_error("network disconnected"));
    }

    #[test]
    fn vscode_extension_settings_are_all_represented() {
        let keys = vscode_codex_extension_settings()
            .iter()
            .map(|setting| setting.name)
            .collect::<Vec<_>>();
        assert_eq!(
            keys,
            vec![
                "chatgpt.cliExecutable",
                "chatgpt.openOnStartup",
                "chatgpt.followUpQueueMode",
                "chatgpt.composerEnterBehavior",
                "chatgpt.reviewDelivery",
                "chatgpt.localeOverride",
                "chatgpt.runCodexInWindowsSubsystemForLinux",
            ]
        );
    }

    #[test]
    fn custom_cli_executable_takes_priority() {
        let path = std::env::temp_dir().join(format!("codex-desktop-cli-test-{}", now_ms()));
        fs::write(&path, "codex").unwrap();
        assert_eq!(
            find_codex_binary(&path.display().to_string()),
            Some(path.clone())
        );
        let _ = fs::remove_file(path);
    }

    #[test]
    fn wecom_route_removal_clears_active_and_tasks() {
        let path =
            std::env::temp_dir().join(format!("codex-desktop-wecom-routes-test-{}.json", now_ms()));
        let mut db = WeComRouteDb::load(path.clone());
        db.add_task("wecom:single:a", "thread-a", "A").unwrap();
        db.add_task("wecom:single:a", "thread-b", "B").unwrap();
        db.add_task("wecom:single:b", "thread-a", "A").unwrap();

        assert!(db.contains_thread("thread-a"));
        db.remove_task_by_thread("thread-a").unwrap();
        assert!(!db.contains_thread("thread-a"));
        assert!(db.contains_thread("thread-b"));
        assert_eq!(
            db.store
                .routes
                .get("wecom:single:a")
                .and_then(|route| route.active_thread_id.as_deref()),
            Some("thread-b")
        );
        let _ = fs::remove_file(path);
    }

    #[test]
    fn context_usage_prefers_last_turn_tokens() {
        let value = json!({
            "total": {
                "totalTokens": 30000,
                "inputTokens": 28000,
                "outputTokens": 2000
            },
            "last": {
                "totalTokens": 120,
                "inputTokens": 90,
                "outputTokens": 30
            },
            "modelContextWindow": 1000
        });
        assert_eq!(
            summarize_token_usage(Some(&value)),
            "tokens: 120/1000 in 28000 out 2000"
        );
        let usage = parse_context_usage_summary(&summarize_token_usage(Some(&value)))
            .expect("context usage");
        assert_eq!(usage.used_tokens, 120);
    }

    #[test]
    fn extracts_api_error_message() {
        let body =
            r#"{"error":{"message":"Incorrect API key provided.","type":"invalid_request_error"}}"#;
        assert_eq!(
            api_error_message(body),
            "Incorrect API key provided.".to_string()
        );
        assert_eq!(
            api_error_message(r#"{"code":"INVALID_API_KEY","message":"Invalid API key"}"#),
            "Invalid API key".to_string()
        );
    }

    #[test]
    fn recognizes_auth_error_messages() {
        assert!(looks_like_auth_error("Incorrect API key provided."));
        assert!(looks_like_auth_error("unauthorized"));
        assert!(!looks_like_auth_error("Method Not Allowed"));
    }

    #[test]
    fn builds_responses_validation_url() {
        let url = responses_validation_url("https://api.example.test/custom")
            .expect("validation url");
        assert_eq!(url.as_str(), "https://api.example.test/custom/responses");
        let already_responses =
            responses_validation_url("https://api.example.test/v1/responses").expect("url");
        assert_eq!(
            already_responses.as_str(),
            "https://api.example.test/v1/responses"
        );
        let chat_completions =
            responses_validation_url("https://api.example.test/v1/chat/completions")
                .expect("url");
        assert_eq!(chat_completions.as_str(), "https://api.example.test/v1/responses");
    }

    #[test]
    fn builds_model_list_candidate_urls() {
        let urls = model_list_candidate_urls("https://api.example.test/custom").unwrap();
        let urls = urls.iter().map(|url| url.as_str()).collect::<Vec<_>>();
        assert_eq!(urls[0], "https://api.example.test/custom/models");
        assert!(urls.contains(&"https://api.example.test/custom/v1/models"));
        assert!(urls.contains(&"https://api.example.test/custom/openai/v1/models"));
    }

    #[test]
    fn chatgpt_login_uses_account_auth_without_custom_provider() {
        let codex_home = std::env::temp_dir().join(format!(
            "codex-desktop-chatgpt-config-{}-{}",
            std::process::id(),
            now()
        ));
        let args = codex_app_server_config_args(
            "https://api.example.test/custom",
            &codex_home,
            LoginAuthMethod::ChatGpt,
        );
        assert_eq!(
            args,
            vec![codex_config_string("forced_login_method", "chatgpt")]
        );
    }

    #[test]
    fn api_key_login_uses_isolated_api_auth_file() {
        let codex_home = std::env::temp_dir().join(format!(
            "codex-desktop-api-config-{}-{}",
            std::process::id(),
            now()
        ));
        write_api_key_auth_file(&codex_home, "sk-test").expect("write auth");
        let args = codex_app_server_config_args(
            "https://api.example.test/custom",
            &codex_home,
            LoginAuthMethod::ApiKey,
        );
        assert!(args.contains(&codex_config_string("forced_login_method", "api")));
        assert!(args.contains(&codex_config_string("cli_auth_credentials_store", "file")));
        assert!(args.contains(&format!(
            "model_providers.{DEFAULT_MODEL_PROVIDER_ID}.requires_openai_auth=true"
        )));
        let _ = fs::remove_dir_all(codex_home);
    }

    #[test]
    fn login_auth_modes_use_distinct_codex_homes() {
        assert_ne!(
            LoginAuthMethod::ApiKey.codex_home_dir_name(),
            LoginAuthMethod::ChatGpt.codex_home_dir_name()
        );
        let root = std::env::temp_dir().join(format!(
            "codex-desktop-auth-switch-{}-{}",
            std::process::id(),
            now()
        ));
        let api_home = root.join(LoginAuthMethod::ApiKey.codex_home_dir_name());
        let chatgpt_home = root.join(LoginAuthMethod::ChatGpt.codex_home_dir_name());
        fs::create_dir_all(&chatgpt_home).expect("create home");
        let api_auth_path = api_home.join("auth.json");
        let chatgpt_auth_path = chatgpt_home.join("auth.json");

        fs::write(
            &chatgpt_auth_path,
            br#"{"tokens":{"id_token":"account-token"}}"#,
        )
        .expect("write account auth");
        write_api_key_auth_file(&api_home, "sk-test").expect("write api auth");

        ensure_isolated_auth_matches_method(&chatgpt_home, LoginAuthMethod::ChatGpt)
            .expect("chatgpt auth");
        ensure_isolated_auth_matches_method(&api_home, LoginAuthMethod::ApiKey).expect("api auth");

        assert!(chatgpt_auth_path.exists());
        assert!(api_auth_path.exists());

        let _ = fs::remove_dir_all(root);
    }

    #[test]
    fn parses_provider_model_ids() {
        let body = r#"{
            "data": [
                {"id": "gpt-5.5", "object": "model"},
                {"model": "gpt-5.4-mini"},
                {"slug": "gpt-5.3-codex"}
            ],
            "models": ["gpt-5.2"]
        }"#;
        let models = parse_model_ids(body);
        assert_eq!(
            models,
            vec!["gpt-5.5", "gpt-5.4-mini", "gpt-5.3-codex", "gpt-5.2"]
        );
    }

    #[test]
    fn selects_supported_validation_model() {
        let models = vec!["gpt-5.4".to_string(), "gpt-5.5".to_string()];
        assert_eq!(select_validation_model("gpt-5.4", &models), "gpt-5.4");
        assert_eq!(select_validation_model("provider-custom", &models), "gpt-5.4");
    }

    #[test]
    fn localizes_api_key_validation_errors() {
        let message = api_key_validation_error_message(
            Language::Zh,
            &ApiKeyValidationError::Invalid("bad key".to_string()),
        );
        assert!(message.contains("API Key 无效"));
        assert!(message.contains("bad key"));
    }

    #[test]
    fn parses_context_usage_summary_for_footer() {
        let usage = parse_context_usage_summary("tokens: 217000/258000 in 150 out 20")
            .expect("context usage");
        assert_eq!(usage.used_tokens, 217000);
        assert_eq!(usage.total_tokens, 258000);
        assert!(usage.has_live_data);
        assert_eq!(format_token_count(usage.used_tokens), "217k");
        assert_eq!(format_token_count(usage.total_tokens), "258k");
    }

    #[test]
    fn estimates_context_usage_when_live_usage_is_missing() {
        let thread = CodexThread {
            id: "thread".to_string(),
            title: "title".to_string(),
            preview: String::new(),
            cwd: String::new(),
            status: String::new(),
            updated_at: 0,
            messages: vec![
                Message::new(Role::User, "hello world"),
                Message::new(Role::Assistant, "done"),
                Message::new(Role::System, "hidden process detail"),
            ],
            loaded: true,
            archived: false,
        };
        let estimate = estimate_thread_context_tokens(&thread);
        assert!(estimate > 0);
        assert!(estimate < 10);
    }

    #[test]
    fn selected_history_thread_must_resume_before_sending() {
        let mut resumed = HashSet::new();
        assert!(selected_thread_needs_resume("thread", Some(true), &resumed));

        resumed.insert("thread".to_string());
        assert!(!selected_thread_needs_resume(
            "thread",
            Some(true),
            &resumed
        ));
        assert!(selected_thread_needs_resume(
            "thread",
            Some(false),
            &resumed
        ));
        assert!(selected_thread_needs_resume("thread", None, &resumed));
    }

    #[test]
    fn extracts_quota_remaining_from_rate_limits() {
        let value = json!({
            "rateLimitsByLimitId": {
                "gpt-5": {
                    "limitName": "gpt-5",
                    "primary": { "usedPercent": 25.0, "windowDurationMins": 300 },
                    "secondary": { "usedPercent": 60.0, "windowDurationMins": 10080 }
                }
            }
        });
        let display = rate_limit_display_from_value(&value, Language::Zh).expect("display");
        assert_eq!(display.remaining_percent, 40.0);
        assert!(display.label.contains("40"));
        assert_eq!(display.windows.len(), 2);
    }

    #[test]
    fn treats_rate_limit_used_percent_as_percent_not_ratio() {
        let value = json!({
            "rateLimits": {
                "limitId": "codex",
                "primary": { "usedPercent": 1, "windowDurationMins": 300 },
                "secondary": { "usedPercent": 9, "windowDurationMins": 10080 }
            }
        });
        let display = rate_limit_display_from_value(&value, Language::Zh).expect("display");
        assert_eq!(quota_window_summary(&display.windows), "5h99% · 1w91%");
        assert!(display.label.contains("5h99%"));
        assert!(display.label.contains("1w91%"));
    }

    #[test]
    fn quota_menu_keeps_visible_placeholder_while_loading() {
        assert_eq!(quota_menu_summary(None, Language::Zh), "获取中");

        let display = RateLimitDisplay {
            label: "剩余额度 5h99% · 1w91%".to_string(),
            remaining_percent: 91.0,
            windows: vec![
                RateLimitWindowInfo {
                    name: "primary".to_string(),
                    window: "5h".to_string(),
                    window_minutes: Some(300),
                    reset_at: None,
                    remaining_percent: 99.0,
                },
                RateLimitWindowInfo {
                    name: "secondary".to_string(),
                    window: "1w".to_string(),
                    window_minutes: Some(10_080),
                    reset_at: None,
                    remaining_percent: 91.0,
                },
            ],
        };
        assert_eq!(
            quota_menu_summary(Some(&display), Language::Zh),
            "5h99% · 1w91%"
        );
    }

    #[test]
    fn api_key_model_menu_hides_quota() {
        let settings = Settings {
            login_method: LoginAuthMethod::ApiKey,
            model: "gpt-5.5".to_string(),
            reasoning_effort: ReasoningEffort::XHigh,
            ..Settings::default()
        };
        let display = RateLimitDisplay {
            label: "剩余额度 5h99% · 1w91%".to_string(),
            remaining_percent: 91.0,
            windows: vec![],
        };
        let label = model_menu_summary(&settings, Some(&display), Language::Zh, false);
        assert_eq!(label, "gpt-5.5 / 超高");
        assert!(!label.contains("剩余额度"));
        assert!(!label.contains("5h"));
    }

    #[test]
    fn chatgpt_model_menu_uses_official_primary_choices() {
        let raw = vec![
            "gpt-5.2".to_string(),
            "gpt-5.4".to_string(),
            "gpt-5.4-mini".to_string(),
            "gpt-5.5".to_string(),
        ];
        assert_eq!(
            visible_model_choices(&raw, LoginAuthMethod::ChatGpt),
            vec!["gpt-5.5".to_string(), "gpt-5.4".to_string()]
        );
        assert_eq!(
            visible_model_choices(&raw, LoginAuthMethod::ApiKey),
            vec![
                "gpt-5.2".to_string(),
                "gpt-5.4".to_string(),
                "gpt-5.4-mini".to_string(),
                "gpt-5.5".to_string()
            ]
        );

        let mut settings = Settings {
            login_method: LoginAuthMethod::ChatGpt,
            model: "provider-custom-model".to_string(),
            service_tier: ServiceTier::Fast,
            ..Settings::default()
        };
        normalize_selected_model(&mut settings, &raw);
        assert_eq!(settings.model, "gpt-5.5");
        assert_eq!(
            service_tier_param(&settings),
            Some(Value::String("fast".to_string()))
        );
    }

    #[test]
    fn api_key_composer_model_menu_is_compact_and_keeps_current() {
        let raw = vec![
            "text-embedding-3-small".to_string(),
            "tts-1".to_string(),
            "rerank-v3".to_string(),
            "gpt-5.2".to_string(),
            "gpt-5.4-mini".to_string(),
            "gpt-5.5".to_string(),
            "qwen-max".to_string(),
            "deepseek-chat".to_string(),
            "claude-sonnet-4.5".to_string(),
            "gemini-2.5-pro".to_string(),
            "mistral-large".to_string(),
            "llama-3.3-70b-instruct".to_string(),
            "glm-4.6".to_string(),
            "custom-chat-model".to_string(),
            "provider-private-model".to_string(),
        ];
        let settings = Settings {
            login_method: LoginAuthMethod::ApiKey,
            model: "provider-private-model".to_string(),
            ..Settings::default()
        };
        let choices = composer_model_choices(&settings, &raw);
        assert!(choices.len() <= MAX_COMPOSER_MODEL_CHOICES);
        assert_eq!(choices.first().map(String::as_str), Some("provider-private-model"));
        assert!(choices.iter().any(|model| model == "gpt-5.5"));
        assert!(!choices.iter().any(|model| model.contains("embedding")));
        assert!(!choices.iter().any(|model| model == "tts-1"));
    }

    #[test]
    fn composer_editor_height_grows_inside_scroll_region() {
        let short = "一句话";
        let long = (0..40)
            .map(|index| format!("第 {index} 行用于测试长输入不会覆盖底部控制区"))
            .collect::<Vec<_>>()
            .join("\n");

        assert_eq!(composer_editor_visual_rows(short, 760.0), 4);
        assert!(composer_editor_visual_rows(&long, 760.0) >= 40);
        assert!(composer_editor_content_height(&long, 760.0) > 500.0);
    }

    #[test]
    fn summarizes_plan_update() {
        let value = json!({
            "explanation": "work",
            "plan": [
                { "step": "read", "status": "completed" },
                { "step": "patch", "status": "in_progress" }
            ]
        });
        let summary = summarize_plan_update(&value);
        assert!(summary.contains("work"));
        assert!(summary.contains("[completed] read"));
        assert!(summary.contains("[in_progress] patch"));
    }

    #[test]
    fn thread_history_keeps_process_items_out_of_chat_messages() {
        let turns = vec![json!({
            "items": [
                { "id": "u1", "type": "userMessage", "content": [{ "type": "text", "text": "build it" }] },
                { "id": "r1", "type": "reasoning", "summary": ["checking files"] },
                { "id": "c1", "type": "commandExecution", "command": "cargo test", "status": "completed", "aggregatedOutput": "lots" },
                { "id": "f1", "type": "fileChange", "changes": [{ "path": "src/main.rs", "type": "modify" }] },
                { "id": "a1", "type": "agentMessage", "text": "Done." }
            ]
        })];
        let messages = messages_from_turns(&turns);
        assert_eq!(messages.len(), 2);
        assert_eq!(messages[0].role, Role::User);
        assert_eq!(messages[1].role, Role::Assistant);
        assert!(messages.iter().all(Message::visible_in_chat));
    }

    }
