pub(crate) fn language_translation_chunk_02(language: Language, key: &'static str) -> &'static str {
    match (language, key) {
            (Language::En, "enable_memory_desc") => {
                "Generate memories from chats and bring them into new chats"
            }
            (Language::Zh, "skip_tool_memory") => "跳过工具辅助对话",
            (Language::En, "skip_tool_memory") => "Skip tool-assisted chats",
            (Language::Zh, "skip_tool_memory_desc") => {
                "请勿从使用了 MCP 工具或网页搜索的对话中生成记忆"
            }
            (Language::En, "skip_tool_memory_desc") => {
                "Do not generate memories from chats that use MCP tools or web search"
            }
            (Language::Zh, "reset_memory_desc") => "删除所有 Codex 记忆",
            (Language::En, "reset_memory_desc") => "Delete all Codex memories",
            (Language::Zh, "server") => "服务器",
            (Language::En, "server") => "Server",
            (Language::Zh, "no_mcp_servers") => "未连接 MCP 服务器",
            (Language::En, "no_mcp_servers") => "No MCP servers connected",
            (Language::Zh, "add_server") => "添加服务器",
            (Language::En, "add_server") => "Add server",
            (Language::Zh, "server_name") => "服务器名称",
            (Language::En, "server_name") => "Server name",
            (Language::Zh, "command") => "命令",
            (Language::En, "command") => "Command",
            (Language::Zh, "optional_args") => "可选参数",
            (Language::En, "optional_args") => "Optional arguments",
            (Language::Zh, "hook_lifecycle_desc") => "通过配置和已启用的插件管理生命周期钩子",
            (Language::En, "hook_lifecycle_desc") => {
                "Manage lifecycle hooks through config and enabled plugins"
            }
            (Language::Zh, "no_hooks") => "未安装钩子",
            (Language::En, "no_hooks") => "No hooks installed",
            (Language::Zh, "trust") => "信任",
            (Language::En, "trust") => "Trust",
            (Language::Zh, "trusted") => "已信任",
            (Language::En, "trusted") => "Trusted",
            (Language::Zh, "untrusted") => "未信任",
            (Language::En, "untrusted") => "Untrusted",
            (Language::Zh, "installed_count") => "已安装",
            (Language::En, "installed_count") => "Installed",
            (Language::Zh, "computer_control_desc") => "管理 Codex 如何使用您电脑上的其他应用程序",
            (Language::En, "computer_control_desc") => {
                "Manage how Codex uses other applications on your computer"
            }
            (Language::Zh, "control") => "控制",
            (Language::En, "control") => "Control",
            (Language::Zh, "computer_use_unavailable") => "Computer Use 插件不可用",
            (Language::En, "computer_use_unavailable") => "Computer Use plugin unavailable",
            (Language::Zh, "common_usage_limit") => "通用使用限额",
            (Language::En, "common_usage_limit") => "Common usage limits",
            (Language::Zh, "five_hour_usage_limit") => "5 小时使用限额",
            (Language::En, "five_hour_usage_limit") => "5-hour usage limit",
            (Language::Zh, "weekly_usage_limit") => "每周使用限额",
            (Language::En, "weekly_usage_limit") => "Weekly usage limit",
            (Language::Zh, "reset_time") => "重置时间",
            (Language::En, "reset_time") => "Reset time",
            (Language::Zh, "credits") => "额度",
            (Language::En, "credits") => "Credits",
            (Language::Zh, "buy") => "购买",
            (Language::En, "buy") => "Buy",
            (Language::Zh, "set_up") => "设置",
            (Language::En, "set_up") => "Set up",
            (Language::Zh, "usage_buy_opened") => {
                "已打开 ChatGPT 账户管理页，并向当前账号请求额度购买邮件。"
            }
            (Language::En, "usage_buy_opened") => {
                "Opened the ChatGPT account page and requested a credits email for this account."
            }
            (Language::Zh, "usage_setup_opened") => {
                "已打开 ChatGPT 账户管理页，并向当前账号请求用量设置邮件。"
            }
            (Language::En, "usage_setup_opened") => {
                "Opened the ChatGPT account page and requested a usage setup email for this account."
            }
            (Language::Zh, "usage_action_failed") => "账户额度操作失败",
            (Language::En, "usage_action_failed") => "Account usage action failed",
            (Language::Zh, "search_plugins") => "搜索插件",
            (Language::En, "search_plugins") => "Search plugins",
            (Language::Zh, "built_by_openai") => "Built by OpenAI",
            (Language::En, "built_by_openai") => "Built by OpenAI",
            (Language::Zh, "all") => "全部",
            (Language::En, "all") => "All",
            (Language::Zh, "plugins_headline") => "让 Codex 按你的方式工作",
            (Language::En, "plugins_headline") => "Let Codex work your way",
            (Language::Zh, "context_panel") => "上下文",
            (Language::En, "context_panel") => "Context",
            (Language::Zh, "interface") => "界面",
            (Language::En, "interface") => "Interface",
            (Language::Zh, "theme") => "主题",
            (Language::En, "theme") => "Theme",
            (Language::Zh, "behavior") => "行为",
            (Language::En, "behavior") => "Behavior",
            (Language::Zh, "permissions") => "权限",
            (Language::En, "permissions") => "Permissions",
            (Language::Zh, "sign_out_account") => "退出当前账号",
            (Language::En, "sign_out_account") => "Sign out of this account",
            (Language::Zh, "account_status") => "账户状态",
            (Language::En, "account_status") => "Account status",
            (Language::Zh, "wecom_binding") => "企业微信绑定",
            (Language::En, "wecom_binding") => "Enterprise WeChat",
            (Language::Zh, "wecom_bot_id") => "Bot ID",
            (Language::En, "wecom_bot_id") => "Bot ID",
            (Language::Zh, "wecom_secret") => "Secret",
            (Language::En, "wecom_secret") => "Secret",
            (Language::Zh, "show_secret") => "显示",
            (Language::En, "show_secret") => "Show",
            (Language::Zh, "hide_secret") => "隐藏",
            (Language::En, "hide_secret") => "Hide",
            (Language::Zh, "wecom_service") => "桥接服务",
            (Language::En, "wecom_service") => "Bridge service",
            (Language::Zh, "wecom_config_path") => "配置文件",
            (Language::En, "wecom_config_path") => "Config file",
            (Language::Zh, "wecom_open_admin") => "打开企业微信后台",
            (Language::En, "wecom_open_admin") => "Open WeCom admin",
            (Language::Zh, "wecom_save_restart") => "保存并重启桥接",
            (Language::En, "wecom_save_restart") => "Save and restart",
            (Language::Zh, "wecom_empty_credentials") => "请输入 Bot ID 和 Secret。",
            (Language::En, "wecom_empty_credentials") => "Enter Bot ID and Secret.",
            (Language::Zh, "wecom_saving") => "正在保存企业微信绑定...",
            (Language::En, "wecom_saving") => "Saving WeCom binding...",
            (Language::Zh, "wecom_restart_ok") => "绑定已保存，桥接服务已重启。",
            (Language::En, "wecom_restart_ok") => "Binding saved and bridge restarted.",
            (Language::Zh, "wecom_bridge_verified") => {
                "桥接成功：服务运行中，企业微信已连接并认证。"
            }
            (Language::En, "wecom_bridge_verified") => {
                "Bridge ready: service is running, WeCom is connected and authenticated."
            }
            (Language::Zh, "wecom_bridge_pending") => {
                "桥接进行中：服务已运行，正在等待企业微信认证结果。"
            }
            (Language::En, "wecom_bridge_pending") => {
                "Bridge pending: service is running and waiting for WeCom authentication."
            }
            (Language::Zh, "wecom_auth_failed") => {
                "桥接失败：企业微信认证失败，请检查 Bot ID 和 Secret。"
            }
            (Language::En, "wecom_auth_failed") => {
                "Bridge failed: WeCom authentication failed. Check Bot ID and Secret."
            }
            (Language::Zh, "wecom_model_auth_failed") => {
                "桥接已连上企业微信，但模型认证 401，请检查 Codex API Key 或模型服务配置。"
            }
            (Language::En, "wecom_model_auth_failed") => {
                "WeCom is connected, but model auth returned 401. Check the Codex API key or model endpoint."
            }
            (Language::Zh, "wecom_service_inactive") => "桥接失败：后台服务没有运行。",
            (Language::En, "wecom_service_inactive") => "Bridge failed: background service is not running.",
            (Language::Zh, "workspace") => "工作区",
            (Language::En, "workspace") => "Workspace",
            (Language::Zh, "local_mode") => "本地模式",
            (Language::En, "local_mode") => "Local mode",
            (Language::Zh, "model") => "模型",
            (Language::En, "model") => "Model",
            (Language::Zh, "speed") => "速度",
            (Language::En, "speed") => "Speed",
            (Language::Zh, "reasoning_effort") => "推理等级",
            (Language::En, "reasoning_effort") => "Reasoning",
            (Language::Zh, "approval") => "审批",
            (Language::En, "approval") => "Approval",
            (Language::Zh, "sandbox") => "沙盒",
            (Language::En, "sandbox") => "Sandbox",
            (Language::Zh, "ready") => "就绪",
            (Language::En, "ready") => "Ready",
            (Language::Zh, "send") => "发送",
            (Language::En, "send") => "Send",
            (Language::Zh, "composer_hint") => "询问 Codex 任何问题。输入 @ 使用插件或提及文件",
            (Language::En, "composer_hint") => "Ask Codex anything. Type @ for plugins or files",
            (Language::Zh, "empty_title") => "AI 服务于人",
            (Language::En, "empty_title") => "AI in service of people",
            (Language::Zh, "empty_body") => "让 Codex 成为你的助手，从这里开始。",
            (Language::En, "empty_body") => "Let Codex become your assistant. Start here.",
            (Language::Zh, "loading_codex") => "正在启动 Codex",
            (Language::En, "loading_codex") => "Starting Codex",
            (Language::Zh, "connecting") => "正在连接",
            (Language::En, "connecting") => "Connecting",
            (Language::Zh, "connected") => "已连接",
            (Language::En, "connected") => "Connected",
            (Language::Zh, "sign_in") => "登录",
            (Language::En, "sign_in") => "Sign in",
            (Language::Zh, "signed_out") => "已退出",
            (Language::En, "signed_out") => "Signed out",
            (Language::Zh, "starting_thread") => "正在创建对话",
            (Language::En, "starting_thread") => "Starting thread",
            (Language::Zh, "opening_thread") => "正在打开对话",
            (Language::En, "opening_thread") => "Opening thread",
            (Language::Zh, "thinking") => "思考中",
            (Language::En, "thinking") => "Thinking",
            (Language::Zh, "thinking_elapsed") => "已思考",
            (Language::En, "thinking_elapsed") => "Thinking for",
            (Language::Zh, "thinking_finished") => "思考用时",
            (Language::En, "thinking_finished") => "Thought for",
            (Language::Zh, "sending") => "发送中",
            (Language::En, "sending") => "Sending",
            (Language::Zh, "error") => "错误",
            (Language::En, "error") => "Error",
            (Language::Zh, "codex_stopped") => "Codex 已停止",
            (Language::En, "codex_stopped") => "Codex stopped",
            (Language::Zh, "codex_unavailable") => "Codex 不可用",
            (Language::En, "codex_unavailable") => "Codex unavailable",
            (Language::Zh, "last_event") => "最近事件",
            (Language::En, "last_event") => "Last event",
            (Language::Zh, "allow") => "允许",
            (Language::En, "allow") => "Allow",
            (Language::Zh, "decline") => "拒绝",
            (Language::En, "decline") => "Decline",
            (Language::Zh, "account") => "账户",
            (Language::En, "account") => "Account",
            (Language::Zh, "sessions") => "会话",
            (Language::En, "sessions") => "Sessions",
            (Language::Zh, "no_sessions") => "暂无会话",
            (Language::En, "no_sessions") => "No sessions yet",
            (Language::Zh, "no_cwd") => "未设置工作区",
            (Language::En, "no_cwd") => "No workspace",
            (Language::Zh, "changes_changed") => "个文件已更改",
            (Language::En, "changes_changed") => "files changed",
            (Language::Zh, "view_changes") => "查看更改",
            (Language::En, "view_changes") => "View changes",
            (Language::Zh, "undo") => "撤销",
            (Language::En, "undo") => "Undo",
            (Language::Zh, "review") => "审核",
            (Language::En, "review") => "Review",
            (Language::Zh, "review_delivery") => "审核方式",
            (Language::En, "review_delivery") => "Review delivery",
            (Language::Zh, "ask_followup") => "要求后续变更",
            (Language::En, "ask_followup") => "Ask for follow-up changes",
            (Language::Zh, "full_access") => "完全访问权限",
            (Language::En, "full_access") => "Full access",
            (Language::Zh, "command_approval") => "命令审批",
            (Language::En, "command_approval") => "Command approval",
            (Language::Zh, "command_approval_body") => "Codex 想要运行一条 shell 命令。",
            (Language::En, "command_approval_body") => "Codex wants to run a shell command.",
            (Language::Zh, "file_approval") => "文件变更审批",
            (Language::En, "file_approval") => "File change approval",
            (Language::Zh, "file_approval_body") => "Codex 想要应用文件变更。",
            (Language::En, "file_approval_body") => "Codex wants to apply file changes.",
            (Language::Zh, "permission_approval") => "权限审批",
            (Language::En, "permission_approval") => "Permission approval",
            (Language::Zh, "permission_approval_body") => "Codex 正在请求额外权限。",
            (Language::En, "permission_approval_body") => {
                "Codex is asking for additional permissions."
            }
            (Language::Zh, "input_requested") => "需要输入",
            (Language::En, "input_requested") => "Input requested",
            (Language::Zh, "input_requested_body") => "工具请求额外输入。当前桌面版会返回空响应。",
            (Language::En, "input_requested_body") => {
                "A tool asked for additional input. This desktop build sends an empty response."
            }
            (Language::Zh, "tool_call") => "工具调用",
            (Language::En, "tool_call") => "Tool call",
            (Language::Zh, "tool_call_body") => "动态工具调用需要桌面端处理；不确定时请拒绝。",
            (Language::En, "tool_call_body") => {
                "A dynamic tool call needs a desktop-side handler. Decline unless you expect it."
            }
            (Language::Zh, "patch_approval") => "补丁审批",
            (Language::En, "patch_approval") => "Patch approval",
            (Language::Zh, "patch_approval_body") => "Codex 想要应用补丁。",
            (Language::En, "patch_approval_body") => "Codex wants to apply a patch.",
            (Language::Zh, "plan") => "计划",
            (Language::En, "plan") => "Plan",
            (Language::Zh, "reasoning") => "推理",
            (Language::En, "reasoning") => "Reasoning",
            (Language::Zh, "file_changes") => "文件变更",
            (Language::En, "file_changes") => "File changes",
            (Language::Zh, "no_patch_details") => "没有可用的补丁详情。",
            (Language::En, "no_patch_details") => "No patch details available.",
            (Language::Zh, "status") => "状态",
            (Language::En, "status") => "status",
            (Language::Zh, "compact") => "压缩上下文",
            (Language::En, "compact") => "Compact",
            (Language::Zh, "fork") => "分叉",
            (Language::En, "fork") => "Fork",
            (Language::Zh, "archive") => "归档",
            (Language::En, "archive") => "Archive",
            (Language::Zh, "unarchive") => "取消归档",
        _ => "",
    }
}
