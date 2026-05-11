# Agent Product Architecture

This project currently ships the Codex runtime only. The code now keeps a small
product layer so Claude Code can be added later without sharing runtime state,
auth files, routes, skills, or app-server processes with Codex.

## Source Layout

```text
src/codex_desktop/
  agent/
    mod.rs             Shared product entrypoint.
    catalog.rs         AgentProduct enum and product-level routing rules.
    codex.rs           Codex metadata and legacy-compatible storage layout.
    claude_code.rs     Reserved Claude Code metadata and isolated layout.
  app/
    *_*.rs             Current Codex desktop UI and app-server client.
  settings/
    *.rs               Reusable settings panels.
```

## Runtime Isolation

The settings file stores the selected product in `agent_product`. It defaults to
`codex`; no product selection screen is shown yet.

Codex keeps the existing data paths for compatibility:

```text
data_dir/codex-home/api-key/
data_dir/codex-home/chatgpt-account/
data_dir/wecom-routes-api-key.json
data_dir/wecom-routes-chatgpt-account.json
```

Claude Code is reserved for a separate product tree:

```text
data_dir/agents/claude-code/home/api-key/
data_dir/agents/claude-code/home/chatgpt-account/
data_dir/agents/claude-code/wecom-routes-api-key.json
data_dir/agents/claude-code/wecom-routes-chatgpt-account.json
```

When the future product picker is added, it should only switch
`Settings.agent_product` before the existing auth screen opens. Product-specific
runtime startup must then branch on `AgentProduct` and launch the matching
runtime implementation.
