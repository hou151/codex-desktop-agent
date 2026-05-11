use std::path::{Path, PathBuf};

use serde::{Deserialize, Serialize};

use super::{claude_code, codex};

#[derive(Debug, Default, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub(crate) enum AgentProduct {
    #[default]
    Codex,
    ClaudeCode,
}

impl AgentProduct {
    pub(crate) fn display_name(self) -> &'static str {
        match self {
            Self::Codex => codex::DISPLAY_NAME,
            Self::ClaudeCode => claude_code::DISPLAY_NAME,
        }
    }

    pub(crate) fn home_root(self, app_data_dir: &Path) -> PathBuf {
        match self {
            Self::Codex => codex::home_root(app_data_dir),
            Self::ClaudeCode => claude_code::home_root(app_data_dir),
        }
    }

    pub(crate) fn route_store_root(self, app_data_dir: &Path) -> PathBuf {
        match self {
            Self::Codex => codex::route_store_root(app_data_dir),
            Self::ClaudeCode => claude_code::route_store_root(app_data_dir),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn catalog_keeps_codex_and_claude_code_separate() {
        let base = PathBuf::from("data");
        assert_ne!(
            AgentProduct::Codex.home_root(&base),
            AgentProduct::ClaudeCode.home_root(&base)
        );
        assert_ne!(
            AgentProduct::Codex.route_store_root(&base),
            AgentProduct::ClaudeCode.route_store_root(&base)
        );
    }
}
