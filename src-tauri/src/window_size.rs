use std::{fs, io::ErrorKind, num::NonZeroU32, sync::Mutex};
use tauri::{App, LogicalSize, Manager, WindowEvent};

use crate::{config_path, write_setting};

fn load_size(path: &std::path::Path) -> Result<Option<LogicalSize<u32>>, String> {
    let text = match fs::read_to_string(path) {
        Ok(text) => text,
        Err(error) if error.kind() == ErrorKind::NotFound => return Ok(None),
        Err(error) => return Err(error.to_string()),
    };
    let mut fields = text.split_whitespace();
    let (Some(width), Some(height), None) = (fields.next(), fields.next(), fields.next()) else {
        return Err("保存されたサイズの形式が正しくありません。".into());
    };
    let width: NonZeroU32 = width.parse().map_err(|error| format!("{error}"))?;
    let height: NonZeroU32 = height.parse().map_err(|error| format!("{error}"))?;
    Ok(Some(LogicalSize::new(width.get(), height.get())))
}

pub fn remember(app: &App) -> Result<(), Box<dyn std::error::Error>> {
    let path = config_path(app.handle(), "window-size")?;
    let window = app
        .get_webview_window("main")
        .ok_or("main window not found")?;
    let config = app
        .config()
        .app
        .windows
        .iter()
        .find(|config| config.label == window.label())
        .ok_or("main window configuration not found")?;
    let min_size = LogicalSize::new(
        config.min_width.unwrap_or(1.0),
        config.min_height.unwrap_or(1.0),
    );

    match load_size(&path) {
        Ok(Some(saved)) => {
            let size = LogicalSize::new(
                f64::from(saved.width).max(min_size.width),
                f64::from(saved.height).max(min_size.height),
            );
            if let Err(error) = window.set_size(size).and_then(|_| window.center()) {
                eprintln!("ウィンドウサイズを復元できませんでした: {error}");
            }
        }
        Ok(None) => {}
        Err(error) => eprintln!("ウィンドウサイズを読み込めませんでした: {error}"),
    }

    let last_size = Mutex::new(None::<LogicalSize<u32>>);
    let current_window = window.clone();
    window.on_window_event(move |event| match event {
        WindowEvent::Resized(physical) if physical.width > 0 && physical.height > 0 => {
            let size = current_window.is_minimized().and_then(|minimized| {
                if minimized {
                    Ok(None)
                } else {
                    current_window
                        .scale_factor()
                        .map(|scale| Some(physical.to_logical(scale)))
                }
            });
            match size {
                Ok(Some(size)) => {
                    *last_size.lock().expect("window size lock poisoned") = Some(size)
                }
                Ok(None) => {}
                Err(error) => eprintln!("ウィンドウサイズを取得できませんでした: {error}"),
            }
        }
        WindowEvent::CloseRequested { .. } => {
            if let Some(size) = *last_size.lock().expect("window size lock poisoned") {
                if let Err(error) = write_setting(&path, &format!("{} {}", size.width, size.height))
                {
                    eprintln!("ウィンドウサイズを保存できませんでした: {error}");
                }
            }
        }
        _ => {}
    });
    Ok(())
}
