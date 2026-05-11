pub(crate) fn open_external_url(url: &str) {
    #[cfg(target_os = "windows")]
    {
        let _ = Command::new("cmd").args(["/C", "start", "", url]).spawn();
        return;
    }
    #[cfg(target_os = "macos")]
    {
        let _ = Command::new("open").arg(url).spawn();
        return;
    }
    #[cfg(all(unix, not(target_os = "macos")))]
    let _ = Command::new("xdg-open").arg(url).spawn();
}

pub(crate) fn set_open_on_startup(enabled: bool) -> Result<PathBuf> {
    set_open_on_startup_impl(enabled)
}

#[cfg(target_os = "linux")]
fn set_open_on_startup_impl(enabled: bool) -> Result<PathBuf> {
    let dir = dirs::config_dir()
        .ok_or_else(|| anyhow!("config directory not available"))?
        .join("autostart");
    let path = dir.join("codex-desktop.desktop");
    if enabled {
        fs::create_dir_all(&dir)?;
        let exe = std::env::current_exe()?;
        let entry = format!(
            "[Desktop Entry]\nType=Application\nName=Codex Desktop\nComment=Standalone Codex desktop agent\nExec={}\nTerminal=false\nX-GNOME-Autostart-enabled=true\n",
            desktop_entry_exec_escape(&exe)
        );
        fs::write(&path, entry)?;
    } else if let Err(err) = fs::remove_file(&path) {
        if err.kind() != std::io::ErrorKind::NotFound {
            return Err(err.into());
        }
    }
    Ok(path)
}

#[cfg(target_os = "windows")]
fn set_open_on_startup_impl(enabled: bool) -> Result<PathBuf> {
    let registry_value =
        PathBuf::from(r"HKCU\Software\Microsoft\Windows\CurrentVersion\Run\CodexDesktop");
    let run_key = r"HKCU\Software\Microsoft\Windows\CurrentVersion\Run";
    if !enabled {
        let mut command = Command::new("reg");
        command.args(["delete", run_key, "/v", "CodexDesktop", "/f"]);
        command.creation_flags(CREATE_NO_WINDOW);
        let _ = command.status();
        return Ok(registry_value);
    }

    let exe = std::env::current_exe()?;
    let command_value = format!("\"{}\"", exe.display());
    let mut command = Command::new("reg");
    command.args([
        "add",
        run_key,
        "/v",
        "CodexDesktop",
        "/t",
        "REG_SZ",
        "/d",
        &command_value,
        "/f",
    ]);
    command.creation_flags(CREATE_NO_WINDOW);
    let status = command.status()?;
    if !status.success() {
        return Err(anyhow!("reg add exited with {status}"));
    }
    Ok(registry_value)
}

#[cfg(not(any(target_os = "linux", target_os = "windows")))]
fn set_open_on_startup_impl(_enabled: bool) -> Result<PathBuf> {
    Err(anyhow!("system startup is not implemented for this platform"))
}

#[cfg(target_os = "linux")]
fn desktop_entry_exec_escape(path: &Path) -> String {
    let raw = path.display().to_string();
    let mut escaped = String::with_capacity(raw.len());
    for ch in raw.chars() {
        if matches!(ch, ' ' | '\\' | '"' | '\'' | '$' | '`') {
            escaped.push('\\');
        }
        escaped.push(ch);
    }
    escaped
}

#[cfg(all(test, target_os = "linux"))]
mod startup_tests {
    use super::*;

    #[test]
    fn desktop_entry_exec_escape_preserves_path_as_one_arg() {
        let escaped = desktop_entry_exec_escape(Path::new("target/debug/codex desktop"));
        assert_eq!(escaped, "target/debug/codex\\ desktop");
    }
}
