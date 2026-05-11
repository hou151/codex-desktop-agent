# 企业微信直连桥接

这个桥接进程运行在本机，使用企业微信智能机器人 API 模式的 WebSocket 长连接接入，不需要公网回调服务器。实现是纯 Rust：Rust 进程直连 `wss://openws.work.weixin.qq.com`，再通过 stdio 控制本机 `codex app-server`。

推荐使用后台常驻模式：安装包里的 `codex-desktop-wecom` 作为唯一企业微信连接，桌面 App 不再抢连接。API Key 和 ChatGPT 账号会分别使用独立 Codex home，企业微信里发起的任务会变成对应授权方式下的真实 Codex 会话，回到电脑后可以在同一授权方式的桌面历史里继续。

## 准备企业微信机器人

1. 打开企业微信管理后台：<https://work.weixin.qq.com/wework_admin/frame#apps>
2. 进入「管理工具」或「应用管理」里的「智能机器人」。
3. 创建机器人，选择「API 模式」和「长连接」。
4. 复制 `Bot ID` 和 `Secret`。

## 配置

首次运行会生成配置模板，并用系统可见浏览器打开企业微信后台。源码开发时可以运行：

```bash
cargo run --bin wecom-bridge -- --open-admin
```

安装包版本可以运行：

```bash
codex-desktop-wecom --open-admin
```

配置文件位置：

```text
~/.config/codex-desktop/wecom-bridge.json
```

填入：

```json
{
  "bot_id": "your-bot-id",
  "secret": "your-bot-secret",
  "openai_api_key": "",
  "login_method": "auto",
  "cwd": ".",
  "model": "gpt-5.5",
  "reasoning_effort": "xhigh",
  "approval_policy": "on-request",
  "sandbox": "workspace-write",
  "remote_approval": "deny",
  "stream_interval_ms": 250,
  "desktop_gateway": false
}
```

`login_method` 可以填 `auto`、`apiKey` 或 `chatGpt`。桌面 App 保存企业微信绑定时会自动写入当前登录方式。`chatGpt` 会使用 `~/.local/share/codex-desktop/codex-home/chatgpt-account` 里的 ChatGPT/Codex 账号授权，不再走 `api_base_url` 里的自定义 provider。`apiKey` 会使用 `~/.local/share/codex-desktop/codex-home/api-key`，按 `api_base_url` 配置自定义 API provider 并启用 API Key 认证。

如果 `openai_api_key` 不为空，桥接会按 API Key 模式启动。没有明确配置时，`auto` 会优先跟随桌面 App 的 `settings.json` 登录方式；如果检测到 ChatGPT 账号授权文件，则使用 ChatGPT 账号模式。旧版本保存在 `~/.local/share/codex-desktop/codex-home/auth.json` 的授权会在首次启动时复制到对应的新目录。

两种授权方式的企业微信会话路由也相互隔离：API Key 使用 `~/.local/share/codex-desktop/wecom-routes-api-key.json`，ChatGPT 账号使用 `~/.local/share/codex-desktop/wecom-routes-chatgpt-account.json`。

`remote_approval` 默认为 `deny`，表示企业微信远程消息遇到命令或文件变更审批时会拒绝，避免手机端误授权。需要完全远程控制时可以改为 `accept`，但请只在可信企业成员和可信工作目录下使用。

`desktop_gateway: false` 表示桌面 App 不直接连接企业微信，而是由后台 `wecom-bridge` 统一处理消息。`stream_interval_ms` 控制流式回复节流，建议 250ms；过低会增加企业微信消息更新频率。

## 运行

```bash
codex-desktop-wecom
```

源码开发时也可以运行：

```bash
cargo run --bin wecom-bridge
```

后台运行：

```bash
systemctl --user enable --now codex-desktop-wecom.service
```

企业微信里可用命令：

```text
/new <任务>                  新建 Codex 会话并执行
/list                        查看当前聊天下的会话
/use <序号或 thread_id>       切换默认会话
/status                      查看当前会话
/stop                        中断当前运行轮次
/help                        查看帮助
```

普通文本会发送到当前 Codex 会话；如果当前聊天还没有会话，会自动创建一个。
