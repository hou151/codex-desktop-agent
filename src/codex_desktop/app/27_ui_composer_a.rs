#[cfg(test)]
mod tests_more {
    use super::*;

    #[test]
    fn makes_relative_context_path_absolute() {
        let root = std::env::temp_dir().join("project");
        let path = make_absolute_path(&root.display().to_string(), "src/main.rs");
        assert_eq!(path, root.join("src").join("main.rs"));
    }

    #[test]
    fn decodes_base64_lossy() {
        let raw = general_purpose::STANDARD.encode("hello");
        assert_eq!(decode_base64_lossy(&raw), "hello");
    }

    #[test]
    fn collects_nested_strings() {
        let value = json!({ "voices": ["alloy", { "more": ["verse"] }] });
        let values = collect_strings(Some(&value));
        assert!(values.contains(&"alloy".to_string()));
        assert!(values.contains(&"verse".to_string()));
    }

    #[test]
    fn sandbox_full_access_turn_policy_is_effective() {
        let root = std::env::temp_dir().join("project");
        let value = SandboxMode::DangerFullAccess.as_turn_policy(&root.display().to_string());
        assert_eq!(
            value.get("type").and_then(Value::as_str),
            Some("dangerFullAccess")
        );
    }

    #[test]
    fn reasoning_effort_protocol_matches_app_server() {
        assert_eq!(ReasoningEffort::Low.as_protocol(), "low");
        assert_eq!(ReasoningEffort::Medium.as_protocol(), "medium");
        assert_eq!(ReasoningEffort::High.as_protocol(), "high");
        assert_eq!(ReasoningEffort::XHigh.as_protocol(), "xhigh");
    }

    #[test]
    fn user_input_items_include_local_image() {
        let root = std::env::temp_dir().join("project");
        let image_path = root.join("image.png").display().to_string();
        let input = PendingUserInput::new(
            "look".to_string(),
            vec!["image.png".to_string()],
            Vec::new(),
            None,
        );
        let items = user_input_items(&input, &root.display().to_string());
        let array = items.as_array().expect("input items");
        assert_eq!(array.len(), 2);
        assert_eq!(array[0].get("type").and_then(Value::as_str), Some("text"));
        assert_eq!(
            array[1].get("type").and_then(Value::as_str),
            Some("localImage")
        );
        assert_eq!(
            array[1].get("path").and_then(Value::as_str),
            Some(image_path.as_str())
        );
    }

    #[test]
    fn user_input_items_include_file_and_workspace_context() {
        let root = std::env::temp_dir().join("project");
        let context = format!("cwd: {}", root.display());
        let path = std::env::temp_dir().join(format!("codex-desktop-{}.txt", now()));
        fs::write(&path, "hello from attachment").expect("write attachment");
        let input = PendingUserInput::new(
            "read this".to_string(),
            Vec::new(),
            vec![path.display().to_string()],
            Some(context),
        );
        let items = user_input_items(&input, &root.display().to_string());
        let array = items.as_array().expect("input items");
        assert_eq!(array.len(), 1);
        let text = array[0].get("text").and_then(Value::as_str).expect("text");
        assert!(text.contains("read this"));
        assert!(text.contains("Included workspace context"));
        assert!(text.contains("hello from attachment"));
        let _ = fs::remove_file(path);
    }

    #[test]
    fn user_message_display_hides_workspace_context() {
        let root = std::env::temp_dir().join("project");
        let attachment = std::env::temp_dir().join("a.rs");
        let raw_text = format!(
            "你好\n\nIncluded workspace context:\n```text\ncwd: {}\nmodel: gpt-5.5\n```\n\nAttached files:\n- {}",
            root.display(),
            attachment.display()
        );
        let value = json!([
            {
                "type": "text",
                "text": raw_text
            }
        ]);
        let text = user_input_text(Some(&value)).expect("user text");
        assert_eq!(
            text,
            format!("你好\n\nAttached files:\n- {}", attachment.display())
        );
        assert!(!text.contains("Included workspace context"));
        assert!(!text.contains("model: gpt-5.5"));
    }

    #[test]
    fn sent_message_summary_hides_workspace_context_marker() {
        let root = std::env::temp_dir().join("project");
        let input = PendingUserInput::new(
            "你好".to_string(),
            Vec::new(),
            Vec::new(),
            Some(format!("cwd: {}", root.display())),
        );
        let summary = input.summary(Language::Zh);
        assert_eq!(summary, "你好");
        assert!(!summary.contains("已包含工作区上下文"));
    }

    #[test]
    fn pending_user_message_dedupes_only_current_turn() {
        let pending = vec![Message::new(Role::User, "你好")];
        assert!(pending_user_message_already_visible(&pending, "你好"));

        let answered = vec![
            Message::new(Role::User, "你好"),
            Message::new(Role::Assistant, "你好，需要我帮你做什么？"),
        ];
        assert!(!pending_user_message_already_visible(&answered, "你好"));
    }

    #[test]
    fn user_message_display_hides_wecom_remote_instructions() {
        let value = json!([
            {
                "type": "text",
                "text": "codex bridge test\n\n企业微信远程回复要求：只在任务完成后给最终结果，不要粘贴完整命令日志。"
            }
        ]);
        let text = user_input_text(Some(&value)).expect("user text");
        assert_eq!(text, "codex bridge test");
        assert!(!text.contains("企业微信远程回复要求"));
    }

    #[test]
    fn shell_command_args_use_platform_shell() {
        let args = shell_command_args("echo ok");
        #[cfg(target_os = "windows")]
        assert_eq!(args, vec!["cmd", "/C", "echo ok"]);
        #[cfg(not(target_os = "windows"))]
        assert_eq!(args, vec!["bash", "-lc", "echo ok"]);
    }

    #[test]
    fn message_bubble_metrics_fit_common_widths() {
        for available in [260.0, 520.0, 900.0, 1400.0] {
            let (width, gap) = message_bubble_metrics(available);
            assert!(width <= 1080.0);
            assert!(width + gap as f32 + 20.0 <= available.max(152.0));
        }
    }

    #[test]
    fn composer_width_scales_with_window_until_wide_limit() {
        let narrow = composer_width_for_main(400.0);
        let compact = composer_width_for_main(640.0);
        let medium = composer_width_for_main(1000.0);
        let wide = composer_width_for_main(1800.0);
        assert!(narrow < compact);
        assert!(narrow <= 380.0);
        assert!(compact < medium);
        assert!(medium < wide);
        assert_eq!(wide, 1480.0);
    }

    #[test]
    fn chat_layout_preserves_visible_chat_at_min_width() {
        let (sidebar, topbar, composer) = chat_layout_metrics(820.0, false, false);
        assert!(820.0 - sidebar >= 560.0);
        assert!(topbar <= 80.0);
        assert!(composer >= 136.0);

        let (_, _, composer_with_image) = chat_layout_metrics(820.0, true, false);
        assert!(composer_with_image > composer);

        let (_, _, composer_with_add_panel) = chat_layout_metrics(820.0, false, true);
        assert!(composer_with_add_panel > composer);
    }

    #[test]
    fn chat_record_scrollbar_stays_on_upper_chat_panel() {
        let content = egui::Rect::from_min_max(egui::pos2(10.0, 20.0), egui::pos2(810.0, 720.0));
        let rect = chat_record_scrollbar_rect(content, 600.0);
        assert_eq!(rect.top(), 28.0);
        assert_eq!(rect.bottom(), 582.0);
        assert_eq!(rect.left(), content.left());
        assert_eq!(rect.right(), content.right());

        let compact = chat_record_scrollbar_rect(content, 80.0);
        assert!(compact.height() >= 96.0);
        assert!(compact.bottom() <= content.bottom() - 8.0);
    }
}
