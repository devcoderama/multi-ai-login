// Learn more about Tauri commands at https://tauri.app/develop/calling-rust/
use tauri::Manager;

#[tauri::command]
fn greet(name: &str) -> String {
    format!("Hello, {}! You've been greeted from Rust!", name)
}

/// Returns the app's local data directory on this device.
/// v1 uses this only as a path hint for future encrypted storage
/// (Tauri Stronghold / OS keychain). Accounts themselves are still
/// stored in the frontend's localStorage — see src/lib/accounts.ts.
#[tauri::command]
fn app_data_dir(app: tauri::AppHandle) -> String {
    app.path()
        .app_data_dir()
        .map(|p| p.to_string_lossy().to_string())
        .unwrap_or_default()
}

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    tauri::Builder::default()
        .plugin(tauri_plugin_opener::init())
        .invoke_handler(tauri::generate_handler![greet, app_data_dir])
        .run(tauri::generate_context!())
        .expect("error while running tauri application");
}
