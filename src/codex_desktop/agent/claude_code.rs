use std::path::{Path, PathBuf};

pub(crate) const SLUG: &str = "claude-code";
pub(crate) const DISPLAY_NAME: &str = "Claude Code";

pub(crate) fn home_root(app_data_dir: &Path) -> PathBuf {
    app_data_dir.join("agents").join(SLUG).join("home")
}

pub(crate) fn route_store_root(app_data_dir: &Path) -> PathBuf {
    app_data_dir.join("agents").join(SLUG)
}
