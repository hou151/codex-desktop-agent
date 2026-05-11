#![cfg_attr(windows, windows_subsystem = "windows")]

mod codex_desktop;

pub(crate) use codex_desktop::app::*;

fn main() -> eframe::Result {
    codex_desktop::app::run()
}
