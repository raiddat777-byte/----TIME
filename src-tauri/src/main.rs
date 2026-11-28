#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

use std::{env, fs, io::ErrorKind, path::PathBuf, process::Command};
use tauri::{AppHandle, Manager};

mod window_size;

fn config_path(app: &AppHandle, name: &str) -> Result<PathBuf, String> {
    app.path()
        .app_config_dir()
        .map(|dir| dir.join(name))
        .map_err(|error| error.to_string())
}

fn write_setting(path: &std::path::Path, value: &str) -> Result<(), String> {
    let directory = path.parent().ok_or("設定フォルダーが見つかりません。")?;
    fs::create_dir_all(directory).map_err(|error| error.to_string())?;
    let temporary = path.with_extension("tmp");
    fs::write(&temporary, value).map_err(|error| error.to_string())?;
    fs::rename(temporary, path).map_err(|error| error.to_string())
}

#[tauri::command]
fn load_offset(app: AppHandle) -> Result<Option<i64>, String> {
    match fs::read_to_string(config_path(&app, "clock-offset")?) {
        Ok(text) => text
            .trim()
            .parse::<i64>()
            .map(Some)
            .map_err(|error| error.to_string()),
        Err(error) if error.kind() == ErrorKind::NotFound => Ok(None),
        Err(error) => Err(error.to_string()),
    }
}

#[tauri::command]
fn save_offset(app: AppHandle, offset: i64) -> Result<(), String> {
    write_setting(&config_path(&app, "clock-offset")?, &offset.to_string())
}

#[tauri::command]
fn open_calendar_settings() -> Result<(), String> {
    let system_root =
        env::var_os("SystemRoot").ok_or("Windows のシステムフォルダーが見つかりません。")?;
    let control = PathBuf::from(system_root)
        .join("System32")
        .join("control.exe");
    Command::new(control)
        .arg("intl.cpl")
        .spawn()
        .map(|_| ())
        .map_err(|error| error.to_string())
}

fn main() {
    tauri::Builder::default()
        .setup(|app| {
            if let Err(error) = window_size::remember(app) {
                eprintln!("ウィンドウサイズの保存を有効にできませんでした: {error}");
            }
            Ok(())
        })
        .invoke_handler(tauri::generate_handler![
            load_offset,
            save_offset,
            open_calendar_settings
        ])
        .run(tauri::generate_context!())
        .expect("failed to run Analog Time");
}
