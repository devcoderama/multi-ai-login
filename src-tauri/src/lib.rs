// Learn more about Tauri commands at https://tauri.app/develop/calling-rust/
use tauri::{Manager, WebviewUrl, WebviewWindowBuilder};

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

/// Where one WebView account's session lives on disk:
/// `<app_data_dir>/webview-sessions/<account_id>/`.
/// Cookies, localStorage and IndexedDB of that account persist there
/// across app restarts, and no other account can see them.
fn webview_session_dir(app: &tauri::AppHandle, account_id: &str) -> Result<std::path::PathBuf, String> {
    Ok(app
        .path()
        .app_data_dir()
        .map_err(|e| e.to_string())?
        .join("webview-sessions")
        .join(account_id))
}

/// Opens the provider's web chat for one account in its own window,
/// with that account's own data directory (per-account profile).
///
/// The user logs in manually inside the window, exactly like in a
/// browser. The session then persists in the account's profile, so
/// the user stays logged in after closing and reopening the app, and
/// two accounts of the same provider (muse1 vs muse2) no longer share
/// a login.
///
/// This command deliberately does NOT read, copy or extract anything
/// from the WebView (no cookies, no tokens, no page content), does not
/// type or click anything on the provider's pages, and does not call
/// the provider's private web endpoints. Session persistence comes
/// from the OS WebView's own profile storage, not from scraping.
///
/// Async on purpose: creating a WebViewWindow from a synchronous
/// command can deadlock on Windows (see the Tauri docs for
/// WebviewBuilder::new).
#[tauri::command]
async fn open_web_chat(
    app: tauri::AppHandle,
    account_id: String,
    url: String,
    title: String,
) -> Result<String, String> {
    let label = format!("webchat-{account_id}");
    if let Some(window) = app.get_webview_window(&label) {
        window.set_focus().map_err(|e| e.to_string())?;
        return Ok(label);
    }
    let data_dir = webview_session_dir(&app, &account_id)?;
    let parsed: tauri::Url = url.parse().map_err(|e| e.to_string())?;
    WebviewWindowBuilder::new(&app, &label, WebviewUrl::External(parsed))
        .title(title)
        .inner_size(1000.0, 700.0)
        .data_directory(data_dir)
        .build()
        .map_err(|e| e.to_string())?;
    Ok(label)
}

/// Logs an account out of its WebView session by closing its window
/// and deleting its profile directory. The user will have to sign in
/// again the next time the account is opened. Nothing else is touched.
#[tauri::command]
async fn clear_web_session(app: tauri::AppHandle, account_id: String) -> Result<(), String> {
    let label = format!("webchat-{account_id}");
    if let Some(window) = app.get_webview_window(&label) {
        window.close().map_err(|e| e.to_string())?;
    }
    let data_dir = webview_session_dir(&app, &account_id)?;
    if data_dir.exists() {
        std::fs::remove_dir_all(&data_dir).map_err(|e| e.to_string())?;
    }
    Ok(())
}

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    tauri::Builder::default()
        .plugin(tauri_plugin_opener::init())
        .invoke_handler(tauri::generate_handler![
            greet,
            app_data_dir,
            open_web_chat,
            clear_web_session
        ])
        .run(tauri::generate_context!())
        .expect("error while running tauri application");
}
