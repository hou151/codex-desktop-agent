use std::path::{Path, PathBuf};

pub(crate) const DISPLAY_NAME: &str = "Codex";
pub(crate) const LEGACY_HOME_DIR: &str = "codex-home";

pub(crate) fn home_root(app_data_dir: &Path) -> PathBuf {
    app_data_dir.join(LEGACY_HOME_DIR)
}

pub(crate) fn route_store_root(app_data_dir: &Path) -> PathBuf {
    app_data_dir.to_path_buf()
}
