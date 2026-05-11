pub(crate) fn language_translation_chunk_04(language: Language, key: &'static str) -> &'static str {
    match (language, key) {
            (Language::Zh, "vscode_settings_hint") => {
                "这些项目对应 VS Code 扩展公开的 chatgpt.* 设置。"
            }
            (Language::En, "vscode_settings_hint") => {
                "These match the chatgpt.* settings exposed by the VS Code extension."
            }
            (Language::Zh, "cli_executable") => "Codex CLI 可执行文件",
            (Language::En, "cli_executable") => "Codex CLI executable",
            (Language::Zh, "cli_executable_hint") => {
                "留空时使用打包内置 Codex；填写路径后会优先从该路径启动 app-server。"
            }
            (Language::En, "cli_executable_hint") => {
                "Leave empty to use the bundled Codex; a path here is used first for app-server."
            }
            (Language::Zh, "apply_restart") => "应用并重启",
            (Language::En, "apply_restart") => "Apply and restart",
            (Language::Zh, "open_on_startup") => "启动时聚焦 Codex",
            (Language::En, "open_on_startup") => "Focus Codex on startup",
            (Language::Zh, "open_on_startup_hint") => {
                "对应 VS Code 的 openOnStartup；桌面端启动后默认进入 Codex 主界面。"
            }
            (Language::En, "open_on_startup_hint") => {
                "Matches VS Code openOnStartup; desktop already opens to the Codex workspace."
            }
            (Language::Zh, "open_on_startup_enabled") => "已成功加入系统自启动。",
            (Language::En, "open_on_startup_enabled") => "Added to system startup successfully.",
            (Language::Zh, "open_on_startup_disabled") => "已从系统自启动移除。",
            (Language::En, "open_on_startup_disabled") => "Removed from system startup.",
            (Language::Zh, "open_on_startup_failed") => "系统自启动设置失败",
            (Language::En, "open_on_startup_failed") => "System startup setup failed",
            (Language::Zh, "desktop_notifications_enabled") => "桌面通知已开启。",
            (Language::En, "desktop_notifications_enabled") => "Desktop notifications enabled.",
            (Language::Zh, "desktop_notifications_disabled") => "桌面通知已关闭。",
            (Language::En, "desktop_notifications_disabled") => "Desktop notifications disabled.",
            (Language::Zh, "prevent_sleep_enabled") => "防止睡眠已开启。",
            (Language::En, "prevent_sleep_enabled") => "Prevent sleep enabled.",
            (Language::Zh, "prevent_sleep_disabled") => "防止睡眠已关闭。",
            (Language::En, "prevent_sleep_disabled") => "Prevent sleep disabled.",
            (Language::Zh, "locale_override") => "界面语言",
            (Language::En, "locale_override") => "UI language",
            (Language::Zh, "locale_override_hint") => "对应 localeOverride，自动模式会读取系统语言。",
            (Language::En, "locale_override_hint") => {
                "Matches localeOverride. Auto follows the system locale."
            }
            (Language::Zh, "run_codex_in_wsl") => "Windows 使用 WSL 运行 Codex",
            (Language::En, "run_codex_in_wsl") => "Run Codex in WSL on Windows",
            (Language::Zh, "run_codex_in_wsl_hint") => {
                "对应 runCodexInWindowsSubsystemForLinux；Linux 版本仅保存该选项。"
            }
            (Language::En, "run_codex_in_wsl_hint") => {
                "Matches runCodexInWindowsSubsystemForLinux; Linux builds only store the option."
            }
            (Language::Zh, "memory") => "记忆",
            (Language::En, "memory") => "Memory",
            (Language::Zh, "memory_enabled") => "启用记忆",
            (Language::En, "memory_enabled") => "Memory on",
            (Language::Zh, "memory_disabled") => "关闭记忆",
            (Language::En, "memory_disabled") => "Memory off",
            (Language::Zh, "reset_memory") => "重置记忆",
            (Language::En, "reset_memory") => "Reset memory",
            (Language::Zh, "windows_sandbox") => "Windows 沙盒",
            (Language::En, "windows_sandbox") => "Windows sandbox",
            (Language::Zh, "setup_elevated") => "管理员设置",
            (Language::En, "setup_elevated") => "Elevated setup",
            (Language::Zh, "setup_unelevated") => "普通设置",
            (Language::En, "setup_unelevated") => "User setup",
            (Language::Zh, "git_diff_remote") => "远端差异",
            (Language::En, "git_diff_remote") => "Remote diff",
            (Language::Zh, "unsubscribe") => "退订",
            (Language::En, "unsubscribe") => "Unsubscribe",
            (Language::Zh, "metadata") => "元数据",
            (Language::En, "metadata") => "Metadata",
            (Language::Zh, "elicitation_up") => "请求计数+",
            (Language::En, "elicitation_up") => "Elicitation +",
            (Language::Zh, "elicitation_down") => "请求计数-",
            (Language::En, "elicitation_down") => "Elicitation -",
            (Language::Zh, "experimental") => "实验功能",
            (Language::En, "experimental") => "Experimental",
            (Language::Zh, "collaboration") => "协作模式",
            (Language::En, "collaboration") => "Collaboration",
            (Language::Zh, "default_mode") => "默认",
            (Language::En, "default_mode") => "Default",
            (Language::Zh, "terminal") => "终端",
            (Language::En, "terminal") => "Terminal",
            (Language::Zh, "thread_shell") => "线程终端",
            (Language::En, "thread_shell") => "Thread shell",
            (Language::Zh, "clean_terminals") => "清理后台终端",
            (Language::En, "clean_terminals") => "Clean terminals",
            (Language::Zh, "resize") => "调整大小",
            (Language::En, "resize") => "Resize",
            (Language::Zh, "files") => "文件",
            (Language::En, "files") => "Files",
            (Language::Zh, "realtime") => "实时",
            (Language::En, "realtime") => "Realtime",
            (Language::Zh, "run") => "运行",
            (Language::En, "run") => "Run",
            (Language::Zh, "terminate") => "终止",
            (Language::En, "terminate") => "Terminate",
            (Language::Zh, "stdin") => "输入",
            (Language::En, "stdin") => "stdin",
            (Language::Zh, "close_stdin") => "关闭输入",
            (Language::En, "close_stdin") => "Close stdin",
            (Language::Zh, "install") => "安装",
            (Language::En, "install") => "Install",
            (Language::Zh, "uninstall") => "卸载",
            (Language::En, "uninstall") => "Uninstall",
            (Language::Zh, "oauth_login") => "OAuth 登录",
            (Language::En, "oauth_login") => "OAuth login",
            (Language::Zh, "open_url") => "打开链接",
            (Language::En, "open_url") => "Open URL",
            (Language::Zh, "read") => "读取",
            (Language::En, "read") => "Read",
            (Language::Zh, "save") => "保存",
            (Language::En, "save") => "Save",
            (Language::Zh, "create_dir") => "新建目录",
            (Language::En, "create_dir") => "Create directory",
            (Language::Zh, "copy") => "复制",
            (Language::En, "copy") => "Copy",
            (Language::Zh, "copy_to") => "复制到",
            (Language::En, "copy_to") => "Copy to",
            (Language::Zh, "remove") => "删除",
            (Language::En, "remove") => "Remove",
            (Language::Zh, "watch") => "监听",
            (Language::En, "watch") => "Watch",
            (Language::Zh, "unwatch") => "取消监听",
            (Language::En, "unwatch") => "Unwatch",
            (Language::Zh, "parent") => "上级",
            (Language::En, "parent") => "Parent",
            (Language::Zh, "start") => "开始",
            (Language::En, "start") => "Start",
            (Language::Zh, "stop") => "停止",
            (Language::En, "stop") => "Stop",
            (Language::Zh, "no_results") => "没有结果",
            (Language::En, "no_results") => "No results",
            (Language::Zh, "filter") => "筛选",
            (Language::En, "filter") => "Filter",
            (Language::Zh, "invalid_json") => "JSON 参数无效。",
            (Language::En, "invalid_json") => "Invalid JSON arguments.",
            (Language::Zh, "path") => "路径",
            (Language::En, "path") => "Path",
            (Language::Zh, "name") => "名称",
            (Language::En, "name") => "Name",
        _ => "",
    }
}
