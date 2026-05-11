use std::{
    collections::{HashMap, HashSet},
    fs,
    io::{BufRead, BufReader, Write},
    path::{Path, PathBuf},
    process::{Command, Stdio},
    sync::{
        atomic::{AtomicU64, AtomicU8, Ordering},
        mpsc::{self, Receiver, Sender},
        Arc,
    },
    thread,
    time::{Duration, SystemTime, UNIX_EPOCH},
};

#[cfg(unix)]
use std::os::unix::fs::PermissionsExt;
#[cfg(windows)]
use std::os::windows::process::CommandExt;

use anyhow::{anyhow, Result};
use base64::{engine::general_purpose, Engine as _};
use eframe::{
    egui::{
        self, Align, Align2, Color32, ComboBox, Context as EguiContext, FontData, FontDefinitions,
        FontFamily, FontId, Frame, Layout, Margin, RichText, ScrollArea, Stroke, TextEdit, Ui,
        Vec2, ViewportBuilder,
    },
    App, NativeOptions,
};
use futures_util::{SinkExt, StreamExt};
use serde::{Deserialize, Serialize};
use serde_json::{json, Value};
use tokio_tungstenite::{connect_async, tungstenite::Message as WsMessage};

use crate::codex_desktop::agent::AgentProduct;
use crate::codex_desktop::settings::{
    controls as settings_controls, hooks as hooks_settings, mcp as mcp_settings,
    plugins as plugins_settings, skills as skills_settings, usage as usage_settings,
};
use plugins_settings::{PluginInfo, PluginStoreFilter};
use settings_controls::{
    settings_group, settings_nav_button, settings_row, settings_row_separator,
    settings_segment_button, settings_toggle,
};
use skills_settings::SkillInfo;

include!("01_bootstrap_paths.rs");
include!("02_settings_auth.rs");
include!("03_i18n_translations_01.rs");
include!("03_i18n_translations_02.rs");
include!("03_i18n_translations_03.rs");
include!("03_i18n_translations_04.rs");
include!("03_i18n.rs");
include!("04_preferences.rs");
include!("05_domain_threads.rs");
include!("06_protocol_requests.rs");
include!("07_wecom_types.rs");
include!("08_app_server.rs");
include!("09_app_state.rs");
include!("10_app_init.rs");
include!("11_app_polling.rs");
include!("12_wecom_runtime.rs");
include!("13_protocol_dispatch.rs");
include!("14_response_handlers_a.rs");
include!("15_response_handlers_b.rs");
include!("16_capabilities_plugins.rs");
include!("17_mcp_hooks_skills.rs");
include!("18_terminal_files.rs");
include!("19_realtime.rs");
include!("20_turns_protocol.rs");
include!("21_auth_and_turns.rs");
include!("22_system_integration.rs");
include!("22_model_choices.rs");
include!("22_thread_actions.rs");
include!("23_activity_state.rs");
include!("24_ui_boot_login.rs");
include!("25_ui_chat_shell.rs");
include!("26_ui_sidebar_topbar.rs");
include!("27_ui_composer_a.rs");
