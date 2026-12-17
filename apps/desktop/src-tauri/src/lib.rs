use owncode_protocol::PROTOCOL_VERSION;
use tauri::Manager;

#[tauri::command]
fn protocol_version() -> u32 {
    PROTOCOL_VERSION
}

#[tauri::command]
fn app_version() -> &'static str {
    env!("CARGO_PKG_VERSION")
}

#[tauri::command]
fn platform_os() -> &'static str {
    std::env::consts::OS
}

/// Starts the OwnCode Tauri v2 application.
#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() -> Result<(), tauri::Error> {
    let mut builder = tauri::Builder::default();

    // Register single-instance first per Tauri v2 guidance to avoid duplicate startup races.
    #[cfg(not(any(target_os = "android", target_os = "ios")))]
    {
        builder = builder.plugin(tauri_plugin_single_instance::init(|app, _args, _cwd| {
            if let Some(window) = app.get_webview_window("main") {
                let _ = window.unminimize();
                let _ = window.set_focus();
            }
        }));
    }

    builder
        .plugin(tauri_plugin_opener::init())
        .invoke_handler(tauri::generate_handler![
            protocol_version,
            app_version,
            platform_os
        ])
        .run(tauri::generate_context!())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn metadata_commands_match_crate_constants() {
        assert_eq!(protocol_version(), PROTOCOL_VERSION);
        assert_eq!(app_version(), env!("CARGO_PKG_VERSION"));
        assert!(matches!(platform_os(), "windows" | "macos" | "linux"));
    }
}
