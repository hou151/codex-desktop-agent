pub(crate) fn language_translation_chunk_01(language: Language, key: &'static str) -> &'static str {
    match (language, key) {
            (Language::Zh, "api_key_account") => "API Key 账户",
            (Language::En, "api_key_account") => "API key account",
            (Language::Zh, "app_subtitle") => "独立 Codex 桌面端",
            (Language::En, "app_subtitle") => "Standalone Codex desktop",
            (Language::Zh, "app_detail") => "连接 Codex agent，处理项目、命令审批和文件变更。",
            (Language::En, "app_detail") => {
                "Connect to the Codex agent for project work, approvals, and file changes."
            }
            (Language::Zh, "login_title") => "使用 API Key 继续",
            (Language::En, "login_title") => "Continue with an API key",
            (Language::Zh, "login_title_account") => "选择 Codex 登录方式",
            (Language::En, "login_title_account") => "Choose how to sign in",
            (Language::Zh, "login_subtitle") => "加载后直接进入 Codex 聊天工作区。",
            (Language::En, "login_subtitle") => "Load Codex and go straight to the chat workspace.",
            (Language::Zh, "login_subtitle_account") => {
                "使用 API Key，或通过浏览器授权自己的 ChatGPT/Codex 账号。"
            }
            (Language::En, "login_subtitle_account") => {
                "Use an API key, or authorize your ChatGPT/Codex account in the browser."
            }
            (Language::Zh, "api_key") => "API Key",
            (Language::En, "api_key") => "API key",
            (Language::Zh, "login_method") => "登录方式",
            (Language::En, "login_method") => "Sign-in method",
            (Language::Zh, "chatgpt_account") => "ChatGPT 账号",
            (Language::En, "chatgpt_account") => "ChatGPT account",
            (Language::Zh, "chatgpt_login_help") => {
                "打开浏览器完成授权，令牌只保存在 Codex Desktop 的独立目录。"
            }
            (Language::En, "chatgpt_login_help") => {
                "Complete authorization in the browser. Tokens stay in Codex Desktop's isolated home."
            }
            (Language::Zh, "chatgpt_login") => "登录 ChatGPT 账号",
            (Language::En, "chatgpt_login") => "Sign in with ChatGPT",
            (Language::Zh, "opening_browser") => "正在打开浏览器授权...",
            (Language::En, "opening_browser") => "Opening browser authorization...",
            (Language::Zh, "open_auth_link") => "打开授权链接",
            (Language::En, "open_auth_link") => "Open auth link",
            (Language::Zh, "auth_code") => "授权码",
            (Language::En, "auth_code") => "Auth code",
            (Language::Zh, "chatgpt_login_waiting") => "浏览器授权完成后会自动进入工作区。",
            (Language::En, "chatgpt_login_waiting") => {
                "After browser authorization completes, the workspace opens automatically."
            }
            (Language::Zh, "chatgpt_login_success") => "账号授权成功，正在进入 Codex...",
            (Language::En, "chatgpt_login_success") => "Account authorized. Opening Codex...",
            (Language::Zh, "chatgpt_login_failed") => "账号授权失败",
            (Language::En, "chatgpt_login_failed") => "Account authorization failed",
            (Language::Zh, "api_base_url") => "API 地址",
            (Language::En, "api_base_url") => "API endpoint",
            (Language::Zh, "api_base_url_hint") => "模型加载和登录验证使用这个地址。",
            (Language::En, "api_base_url_hint") => {
                "Model loading and login validation use this endpoint."
            }
            (Language::Zh, "login_help") => "输入 API Key 后加载 Codex。",
            (Language::En, "login_help") => "Enter an API key to load Codex.",
            (Language::Zh, "load") => "加载 Codex",
            (Language::En, "load") => "Load Codex",
            (Language::Zh, "logging_in") => "正在登录 Codex...",
            (Language::En, "logging_in") => "Signing in to Codex...",
            (Language::Zh, "validating_key") => "正在验证 API Key...",
            (Language::En, "validating_key") => "Validating API key...",
            (Language::Zh, "key_valid_login") => "API Key 可用，正在登录 Codex...",
            (Language::En, "key_valid_login") => "API key works. Signing in to Codex...",
            (Language::Zh, "empty_key") => "请输入 API Key。",
            (Language::En, "empty_key") => "Enter an API key.",
            (Language::Zh, "key_storage") => "认证由 Codex CLI 保存，本应用不额外保存密钥。",
            (Language::En, "key_storage") => {
                "Credentials are stored by Codex CLI; this app does not keep another copy."
            }
            (Language::Zh, "new_chat") => "新对话",
            (Language::En, "new_chat") => "New chat",
            (Language::Zh, "chat_tab") => "聊天",
            (Language::En, "chat_tab") => "Chat",
            (Language::Zh, "codex_tab") => "CODEX",
            (Language::En, "codex_tab") => "CODEX",
            (Language::Zh, "new_thread") => "新建对话",
            (Language::En, "new_thread") => "New thread",
            (Language::Zh, "more") => "更多",
            (Language::En, "more") => "More",
            (Language::Zh, "refresh") => "刷新",
            (Language::En, "refresh") => "Refresh",
            (Language::Zh, "reload") => "重载",
            (Language::En, "reload") => "Reload",
            (Language::Zh, "logout") => "退出",
            (Language::En, "logout") => "Log out",
            (Language::Zh, "settings") => "设置",
            (Language::En, "settings") => "Settings",
            (Language::Zh, "codex_settings") => "Codex 设置",
            (Language::En, "codex_settings") => "Codex Settings",
            (Language::Zh, "settings_general") => "常规",
            (Language::En, "settings_general") => "General",
            (Language::Zh, "settings_configuration") => "配置",
            (Language::En, "settings_configuration") => "Configuration",
            (Language::Zh, "settings_personalization") => "个性化",
            (Language::En, "settings_personalization") => "Personalization",
            (Language::Zh, "settings_skills") => "Skills",
            (Language::En, "settings_skills") => "Skills",
            (Language::Zh, "settings_mcp_servers") => "MCP 服务器",
            (Language::En, "settings_mcp_servers") => "MCP servers",
            (Language::Zh, "settings_hooks") => "钩子",
            (Language::En, "settings_hooks") => "Hooks",
            (Language::Zh, "settings_computer_use") => "电脑操控",
            (Language::En, "settings_computer_use") => "Computer use",
            (Language::Zh, "settings_usage") => "使用情况",
            (Language::En, "settings_usage") => "Usage",
            (Language::Zh, "settings_plugins") => "插件",
            (Language::En, "settings_plugins") => "Plugins",
            (Language::Zh, "settings_language_desc") => "应用 UI 语言",
            (Language::En, "settings_language_desc") => "Application UI language",
            (Language::Zh, "require_ctrl_enter_long_text") => "需按 Ctrl + 回车键发送长文本提示",
            (Language::En, "require_ctrl_enter_long_text") => {
                "Require Ctrl + Enter for long prompts"
            }
            (Language::Zh, "require_ctrl_enter_long_text_desc") => {
                "启用后，长文本提示需按 Ctrl + 回车键发送。"
            }
            (Language::En, "require_ctrl_enter_long_text_desc") => {
                "When enabled, long prompts send with Ctrl + Enter."
            }
            (Language::Zh, "speed_desc") => {
                "选择聊天、子智能体和上下文压缩中的推理速度。快速模式会增加套餐用量。"
            }
            (Language::En, "speed_desc") => {
                "Controls reasoning speed for chats, subagents, and context compaction. Fast mode uses more quota."
            }
            (Language::Zh, "follow_up_desc") => {
                "在 Codex 运行时将后续操作加入队列，或引导当前运行。按 Ctrl+Enter 可对单条消息执行相反操作。"
            }
            (Language::En, "follow_up_desc") => {
                "Queue follow-ups while Codex runs, or steer the active turn. Ctrl+Enter sends the opposite action for one message."
            }
            (Language::Zh, "review_delivery_desc") => {
                "尽可能在当前对话中启动 /review，或发起单独的审查对话。"
            }
            (Language::En, "review_delivery_desc") => {
                "Start /review in the current chat when possible, or use a separate review chat."
            }
            (Language::Zh, "auth_and_bridge") => "账号与企业微信",
            (Language::En, "auth_and_bridge") => "Account and WeCom",
            (Language::Zh, "model_and_workspace") => "模型与工作区",
            (Language::En, "model_and_workspace") => "Model and workspace",
            (Language::Zh, "permission_desc") => "控制 Codex 执行命令和修改文件前是否需要确认。",
            (Language::En, "permission_desc") => {
                "Controls when Codex asks before running commands or changing files."
            }
            (Language::Zh, "workspace_desc") => "Codex 默认读取和修改的本地项目目录。",
            (Language::En, "workspace_desc") => "Local project folder Codex reads and edits by default.",
            (Language::Zh, "interface_desc") => "调整主题、通知和输入框高度。",
            (Language::En, "interface_desc") => "Adjust theme, notifications, and composer height.",
            (Language::Zh, "advanced_runtime") => "运行环境",
            (Language::En, "advanced_runtime") => "Runtime",
            (Language::Zh, "mcp_desc") => "查看当前可用的 MCP 服务器、资源和工具。",
            (Language::En, "mcp_desc") => "View available MCP servers, resources, and tools.",
            (Language::Zh, "hooks_desc") => "通过配置和已启用的插件管理生命周期钩子。",
            (Language::En, "hooks_desc") => {
                "Manage lifecycle hooks through config and enabled plugins."
            }
            (Language::Zh, "computer_use_desc") => "查看 Computer Use 可用性与相关应用访问状态。",
            (Language::En, "computer_use_desc") => {
                "View Computer Use availability and related app access status."
            }
            (Language::Zh, "usage_desc") => "查看账号额度、速率限制和上下文使用情况。",
            (Language::En, "usage_desc") => "View quota, rate limits, and context usage.",
            (Language::Zh, "plugins_desc") => "查看和管理 Codex 插件。",
            (Language::En, "plugins_desc") => "View and manage Codex plugins.",
            (Language::Zh, "skills_desc") => {
                "管理本地隔离的 Codex Skills。启用后可在聊天中直接使用。"
            }
            (Language::En, "skills_desc") => {
                "Manage isolated local Codex skills. Enabled skills can be used in chat."
            }
            (Language::Zh, "custom_skill") => "添加自定义 Skill",
            (Language::En, "custom_skill") => "Add custom skill",
            (Language::Zh, "custom_skill_desc") => {
                "导入 Markdown 文件，应用会生成标准 SKILL.md 并放入当前登录方式的隔离目录。"
            }
            (Language::En, "custom_skill_desc") => {
                "Import a Markdown file as a standard SKILL.md in the isolated home for the current sign-in mode."
            }
            (Language::Zh, "skill_name") => "Skill 名称",
            (Language::En, "skill_name") => "Skill name",
            (Language::Zh, "skill_md_path") => "Markdown 文件路径",
            (Language::En, "skill_md_path") => "Markdown file path",
            (Language::Zh, "import_skill") => "导入 Skill",
            (Language::En, "import_skill") => "Import skill",
            (Language::Zh, "initialize_default_skills") => "初始化默认 Skills",
            (Language::En, "initialize_default_skills") => "Initialize default skills",
            (Language::Zh, "open_skills_folder") => "打开 Skills 文件夹",
            (Language::En, "open_skills_folder") => "Open skills folder",
            (Language::Zh, "enabled_skills") => "已启用 Skills",
            (Language::En, "enabled_skills") => "Enabled skills",
            (Language::Zh, "use_skill") => "使用 Skill",
            (Language::En, "use_skill") => "Use skill",
            (Language::Zh, "installed_skills") => "已安装 Skills",
            (Language::En, "installed_skills") => "Installed skills",
            (Language::Zh, "search_skills") => "搜索 Skills",
            (Language::En, "search_skills") => "Search skills",
            (Language::Zh, "no_items") => "暂无项目",
            (Language::En, "no_items") => "No items yet",
            (Language::Zh, "learn_more") => "了解更多",
            (Language::En, "learn_more") => "Learn more",
            (Language::Zh, "language") => "语言",
            (Language::En, "language") => "Language",
            (Language::Zh, "follow_up_behavior") => "跟进行为",
            (Language::En, "follow_up_behavior") => "Follow-up behavior",
            (Language::Zh, "guide") => "引导",
            (Language::En, "guide") => "Guide",
            (Language::Zh, "code_review") => "代码审查",
            (Language::En, "code_review") => "Code review",
            (Language::Zh, "inline_view") => "行内视图",
            (Language::En, "inline_view") => "Inline view",
            (Language::Zh, "split_view") => "分离视图",
            (Language::En, "split_view") => "Split view",
            (Language::Zh, "config_policy_sandbox") => "配置审批策略和沙盒设置",
            (Language::En, "config_policy_sandbox") => {
                "Configure approval policies and sandbox settings"
            }
            (Language::Zh, "custom_config_toml") => "自定义 config.toml 设置",
            (Language::En, "custom_config_toml") => "Custom config.toml settings",
            (Language::Zh, "config_toml_desc") => "编辑你的配置以自定义代理行为",
            (Language::En, "config_toml_desc") => {
                "Edit your config to customize agent behavior"
            }
            (Language::Zh, "config_restart_hint") => "编辑后重启 Codex 以应用更改",
            (Language::En, "config_restart_hint") => "Restart Codex after editing to apply changes",
            (Language::Zh, "open_config_toml") => "打开 config.toml",
            (Language::En, "open_config_toml") => "Open config.toml",
            (Language::Zh, "open_source_license") => "打开源许可证",
            (Language::En, "open_source_license") => "Open source license",
            (Language::Zh, "third_party_notice") => "捆绑依赖项的第三方声明",
            (Language::En, "third_party_notice") => "Third-party notices for bundled dependencies",
            (Language::Zh, "view") => "查看",
            (Language::En, "view") => "View",
            (Language::Zh, "personality") => "个性",
            (Language::En, "personality") => "Personality",
            (Language::Zh, "personality_desc") => "选择 Codex 回复的默认语气",
            (Language::En, "personality_desc") => "Choose Codex's default response tone",
            (Language::Zh, "custom_instructions") => "自定义指令",
            (Language::En, "custom_instructions") => "Custom instructions",
            (Language::Zh, "custom_instructions_desc") => {
                "为你的项目向 Codex 提供额外说明和上下文。"
            }
            (Language::En, "custom_instructions_desc") => {
                "Give Codex extra project instructions and context."
            }
            (Language::Zh, "custom_instructions_hint") => {
                "例如：代码风格、测试要求、回复偏好、项目约束。"
            }
            (Language::En, "custom_instructions_hint") => {
                "For example: code style, testing rules, reply preferences, project constraints."
            }
            (Language::Zh, "memory_experimental") => "记忆（实验性）",
            (Language::En, "memory_experimental") => "Memory (experimental)",
            (Language::Zh, "memory_desc") => "设置 Codex 如何收集、保留和整合记忆。",
            (Language::En, "memory_desc") => "Control how Codex collects, keeps, and merges memories.",
            (Language::Zh, "enable_memory") => "启用记忆",
            (Language::En, "enable_memory") => "Enable memory",
            (Language::Zh, "enable_memory_desc") => "从聊天中生成新记忆，并将其带入新聊天",
        _ => "",
    }
}
