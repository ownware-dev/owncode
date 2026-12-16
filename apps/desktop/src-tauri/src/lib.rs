use owncode_protocol::PROTOCOL_VERSION;
use tauri::Manager;

#[tauri::command]
fn protocol_version() -> u32 {
    PROTOCOL_VERSION
}

/// Starts the OwnCode Tauri v2 application.
#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() -> Result<(), tauri::Error> {
    let mut builder = tauri::Builder::default()
        .plugin(tauri_plugin_opener::init())
        .invoke_handler(tauri::generate_handler![protocol_version]);

    #[cfg(not(any(target_os = "android", target_os = "ios")))]
    {
        builder = builder.plugin(tauri_plugin_single_instance::init(|app, _args, _cwd| {
            if let Some(window) = app.get_webview_window("main") {
                let _ = window.unminimize();
                let _ = window.set_focus();
            }
        }));
    }

    builder.run(tauri::generate_context!())
}
