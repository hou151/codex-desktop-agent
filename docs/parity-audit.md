# Codex Desktop Parity Audit

Date: 2026-04-28

This app is a standalone Rust desktop client that talks to the official
`codex app-server` protocol and bundles official Codex binaries when available.
It is not a perfect clone of the official OpenAI Codex app or the VS Code
extension.

## Sources Checked

- OpenAI Codex app announcement:
  https://openai.com/index/introducing-the-codex-app/
- OpenAI Codex app features:
  https://developers.openai.com/codex/app/features
- OpenAI Codex IDE extension features:
  https://developers.openai.com/codex/ide/features
- Official bundled Codex app-server binary:
  `codex app-server --help`

## Current Status

| Area | Status | Notes |
| --- | --- | --- |
| API key login | Implemented | Uses `account/login/start` with API key. |
| Account/session persistence | Implemented | Delegated to Codex CLI/app-server storage. |
| Threads list/start/resume/read | Implemented | Uses `thread/list`, `thread/start`, `thread/resume`, `thread/read`. |
| Streaming messages | Implemented | Handles agent deltas, command output, reasoning, plans, file-change updates. |
| Model switcher | Implemented | Defaults to `gpt-5.5`, loads `model/list`. |
| Reasoning effort | Implemented | Low, medium, high, xhigh are sent via `effort`. |
| Approval modes | Implemented | On request, on failure, never. Granular approval UI is not yet exposed. |
| Sandbox/full access | Implemented | Read-only, workspace-write, danger-full-access. |
| Follow-up mode | Implemented | Queue, steer, interrupt setting added. |
| Composer enter behavior | Implemented | Enter sends or Cmd/Ctrl+Enter sends. |
| `+` menu | Implemented | Context, local image paths, files, terminal, plugins/capabilities, realtime. |
| Context file add | Implemented | File search and manual file injection. |
| Image input | Partial | Local image path attachment is supported. Drag/drop and previews are not. |
| Context compaction | Implemented | Calls `thread/compact/start`. |
| Fork/thread rollback/archive/rename | Implemented | Basic app-server actions. |
| Diff view | Partial | Shows aggregated diff. Missing inline diff comments and hunk/file stage/revert UI. |
| Code review | Partial | Starts review, but review pane/comment workflow is minimal. |
| Terminal | Partial | Local command execution, thread shell command, and background terminal cleanup are exposed. Not yet identical to official terminal drawer. |
| Terminal resize | Implemented | `command/exec/resize` is exposed for running PTY sessions. |
| File browser | Partial | Read/write/create/copy/remove/watch/metadata implemented. Artifact preview is not. |
| Plugins | Partial | List/read/install/uninstall and marketplace add/remove/upgrade implemented. Full store UX/auth flows are not. |
| Skills | Partial | List and enable/disable implemented. Skill creation/editing UI is not. |
| MCP | Partial | Status, reload, OAuth start, resource read, and tool call implemented. Full configuration editor is not. |
| Apps/connectors | Partial | List and install URL open implemented. Full config/auth UX is not. |
| Collaboration modes | Partial | App-server presets can be selected. Official Local/Worktree/Cloud UX is not complete. |
| Auth/config diagnostics | Implemented | `getAuthStatus` and `configRequirements/read` are exposed. |
| Config editor | Partial | `config/value/write` and `config/batchWrite` UI exists. Full config requirements/editor UX is not. |
| External agent config import | Partial | Detect/import flow is exposed. Selection and conflict-resolution UX are minimal. |
| Conversation summary | Implemented | `getConversationSummary` is exposed for the selected thread. |
| Thread protocol tools | Partial | Loaded thread list, turns list, metadata update, unsubscribe, and elicitation counters are exposed. |
| Feedback upload | Implemented | `feedback/upload` with logs can be triggered from the capability center. |
| Add-credits nudges | Implemented | `account/sendAddCreditsNudgeEmail` supports credits and usage-limit nudges. |
| Fuzzy search sessions | Implemented | Session start/update/stop are exposed in add-context search. |
| Advanced protocol panel | Implemented | Any public app-server method can be invoked by method name and JSON params. |
| Device-key APIs | Not exposed | `device/key/*` is intentionally not wrapped in friendly UI because it signs structured payloads and needs a clear security model. It remains callable through advanced protocol. |
| Realtime audio append | Not exposed | `thread/realtime/appendAudio` needs microphone/audio capture and encoding UI. Text realtime remains implemented. It remains callable through advanced protocol. |
| Worktrees | Missing | Official app has built-in worktree mode and branch actions. |
| Cloud delegation | Missing | IDE/cloud handoff and remote environments are not implemented. |
| Automations | Missing | Official scheduled/project/thread automations are not implemented in this client. |
| In-app browser | Missing | No browser preview, comments, or browser-use workflow. |
| Computer Use | Missing | No screen/click/type automation for desktop apps. |
| Voice dictation | Missing | Realtime text exists; microphone dictation is not implemented. |
| Image generation UX | Partial | Can invoke skills by text if installed, but no dedicated UI. |
| Memories | Partial | Memory reset and per-thread mode set implemented. Full memory browser/editor is not. |
| Notifications | Partial | Linux `notify-send` desktop notification toggle added. Windows native notifications are not. |
| Prevent sleep | Partial | Linux `systemd-inhibit` toggle added. Windows native sleep inhibition is not. |
| IDE sync/auto context | Missing | VS Code active-file auto context is not available outside VS Code. |
| VS Code commands | Partial | Equivalent new thread/add file behavior exists. VS Code-specific commands are not applicable. |
| Windows 10/11 build | Implemented | MSVC exe, zip, and NSIS setup are produced; Linux builder downloads local NSIS when needed. |
| Ubuntu 24.04 deb | Implemented | `.deb` is built and includes the Linux Codex app-server binary. |
| Ubuntu 22.04 deb | Partial | Script exists; requires Docker/Podman or a 22.04 build host. |

## Verdict

The app is a functional standalone Codex desktop client built on the official
Codex app-server protocol. It is not a perfect clone of the official Codex app
or VS Code extension. The largest gaps are official worktree/cloud workflows,
automations, rich Git review controls, in-app browser, Computer Use, voice
dictation, image drag/drop previews, and IDE auto-context synchronization.
