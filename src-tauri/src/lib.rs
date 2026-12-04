// Learn more about Tauri commands at https://tauri.app/develop/calling-rust/
use tauri::{Emitter, Manager, WebviewUrl, WebviewWindowBuilder};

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
    let parsed = tauri::Url::parse(&url).map_err(|e| e.to_string())?;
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

// ---------------------------------------------------------------------------
// Experimental WebView bridge (v0.1.4) — in-app chat for WebView accounts.
// ---------------------------------------------------------------------------
//
// What it does: when the user types in the app's own chat box for a
// WebView account, the app drives that account's WebView window in the
// background — it finds the provider's chat input, types the message,
// clicks send, and reads the reply back from the page. The window is
// created hidden if it is not already open, so the chat can run fully
// inside the app. That is what makes every logged-in AI (including
// Muse, which has no public API) usable from the one chat page, with
// the per-account fallback order from the sidebar.
//
// Be honest about what this is: it IS automation of the provider's
// website — injected JavaScript that types, clicks, and reads page
// content. The user asked for it explicitly on 2026-12-04, three
// times, after being told the risks (provider ToS, possible account
// bans / CAPTCHAs, and fragility: any layout change on the provider's
// side can break the selectors below). It is off by default in spirit
// — the frontend keeps a toggle, `multi-ai-login:webview-bridge:v1` —
// and API mode remains the supported path. The bridge is a test
// feature; if it proves too fragile or risky, turn the toggle off and
// the app goes back to manual WebView chat.

/// Payload the injected page script sends back through
/// `webview_bridge_reply`, forwarded to the frontend as a
/// `webview-reply` event. `error` is empty on success.
#[derive(serde::Serialize, Clone)]
struct WebviewReplyPayload {
    account_id: String,
    text: String,
    done: bool,
    error: String,
}

#[tauri::command]
fn webview_bridge_reply(
    app: tauri::AppHandle,
    account_id: String,
    text: String,
    done: bool,
    error: String,
) {
    let _ = app.emit(
        "webview-reply",
        WebviewReplyPayload {
            account_id,
            text,
            done,
            error,
        },
    );
}

/// The driver script injected into the provider's page. Placeholders
/// `__ACCOUNT_ID__`, `__PROVIDER__` and `__MESSAGE__` are replaced
/// with JSON-encoded strings (safe to embed) before injection.
/// No `format!` is used here, so the JavaScript braces need no escaping.
fn webview_bridge_script(account_id: &str, provider: &str, message: &str) -> String {
    let script = r##"(function () {
  var accountId = __ACCOUNT_ID__;
  var provider = __PROVIDER__;
  var message = __MESSAGE__;

  function invoke(payload) {
    var p = { account_id: accountId, text: "", done: false, error: "" };
    for (var k in payload) p[k] = payload[k];
    try {
      if (window.__TAURI_INTERNALS__ && window.__TAURI_INTERNALS__.invoke) {
        window.__TAURI_INTERNALS__.invoke("webview_bridge_reply", p);
      } else if (window.__TAURI__ && window.__TAURI__.core && window.__TAURI__.core.invoke) {
        window.__TAURI__.core.invoke("webview_bridge_reply", p);
      }
    } catch (e) {}
  }
  function reply(text, done, error) {
    invoke({ text: text || "", done: !!done, error: error || "" });
  }

  var INPUT_SELECTORS = {
    chatgpt: ["#prompt-textarea"],
    claude: ["div[contenteditable=\"true\"]"],
    gemini: ["div[contenteditable=\"true\"]", "textarea"],
    muse: ["textarea", "div[contenteditable=\"true\"]"],
    other: ["textarea", "div[contenteditable=\"true\"]"]
  };
  var SEND_SELECTORS = {
    chatgpt: ["button[data-testid=\"send-button\"]"],
    claude: ["button[aria-label=\"Send message\"]"],
    gemini: ["button[aria-label=\"Send message\"]"],
    muse: ["button[type=\"submit\"]", "button[aria-label=\"Send message\"]"],
    other: ["button[type=\"submit\"]", "button[aria-label=\"Send message\"]"]
  };
  var REPLY_SELECTORS = {
    chatgpt: ["[data-message-author-role=\"assistant\"]"],
    claude: ["article", "[data-message-author-role=\"assistant\"]"],
    gemini: ["article", "[data-message-author-role=\"assistant\"]"],
    muse: ["article", "[data-message-author-role=\"assistant\"]"],
    other: ["article", "[data-message-author-role=\"assistant\"]"]
  };
  var STOP_SELECTORS = [
    "button[aria-label=\"Stop generating\"]",
    "button[data-testid=\"stop-button\"]",
    "button[aria-label=\"Stop\"]"
  ];

  function pick(selectors) {
    for (var i = 0; i < selectors.length; i++) {
      var el = document.querySelector(selectors[i]);
      if (el && el.getClientRects().length > 0) return el;
    }
    return null;
  }
  function findInput() {
    var list = (INPUT_SELECTORS[provider] || INPUT_SELECTORS.other)
      .concat(["textarea", "[contenteditable=\"true\"]"]);
    return pick(list);
  }
  function setText(el, text) {
    el.focus();
    if (el.isContentEditable) {
      document.execCommand("selectAll", false, null);
      document.execCommand("insertText", false, text);
    } else {
      var proto = el.tagName === "TEXTAREA"
        ? HTMLTextAreaElement.prototype
        : HTMLInputElement.prototype;
      var setter = Object.getOwnPropertyDescriptor(proto, "value").set;
      setter.call(el, text);
      el.dispatchEvent(new Event("input", { bubbles: true }));
    }
  }
  function clickSend(el) {
    var list = SEND_SELECTORS[provider] || SEND_SELECTORS.other;
    for (var i = 0; i < list.length; i++) {
      var b = document.querySelector(list[i]);
      if (b && !b.disabled) { b.click(); return true; }
    }
    el.dispatchEvent(new KeyboardEvent("keydown", {
      key: "Enter", code: "Enter", bubbles: true, cancelable: true
    }));
    return true;
  }
  function readReply() {
    var list = REPLY_SELECTORS[provider] || REPLY_SELECTORS.other;
    var best = "";
    for (var i = 0; i < list.length; i++) {
      var els = document.querySelectorAll(list[i]);
      if (!els.length) continue;
      var t = (els[els.length - 1].innerText || els[els.length - 1].textContent || "").trim();
      if (t.length > best.length) best = t;
    }
    return best;
  }
  function isGenerating() {
    for (var i = 0; i < STOP_SELECTORS.length; i++) {
      if (document.querySelector(STOP_SELECTORS[i])) return true;
    }
    return false;
  }

  // Wait for the chat input (cold start: the hidden window may still
  // be loading the page), then type, send, and poll for the reply.
  var waited = 0;
  var waiter = setInterval(function () {
    var input = findInput();
    if (input) {
      clearInterval(waiter);
      try {
        setText(input, message);
        clickSend(input);
      } catch (e) {
        reply("", false, "Could not type into the chat box: " + (e && e.message ? e.message : e));
        return;
      }
      if (window.__multiAiBridgeTimer) clearInterval(window.__multiAiBridgeTimer);
      var lastText = "";
      var stable = 0;
      var ticks = 0;
      window.__multiAiBridgeTimer = setInterval(function () {
        ticks++;
        var t = readReply();
        if (t && t !== lastText) {
          lastText = t;
          stable = 0;
          reply(t, false);
        } else if (t) {
          stable++;
        }
        if (t && stable >= 2 && !isGenerating()) {
          clearInterval(window.__multiAiBridgeTimer);
          reply(t, true);
        } else if (ticks > 120) {
          clearInterval(window.__multiAiBridgeTimer);
          if (!lastText) {
            reply("", false, "No reply appeared within 2 minutes — the page may need a login, or its layout changed. Open the web chat to check.");
          } else {
            reply(lastText, true);
          }
        }
      }, 1000);
      return;
    }
    waited++;
    if (waited > 40) {
      clearInterval(waiter);
      reply("", false, "Chat input not found — open the web chat window and sign in first, then try again.");
    }
  }, 500);
})();"##;
    script
        .replacen(
            "__ACCOUNT_ID__",
            &serde_json::to_string(account_id).unwrap_or_else(|_| "\"\"".to_string()),
            1,
        )
        .replacen(
            "__PROVIDER__",
            &serde_json::to_string(provider).unwrap_or_else(|_| "\"other\"".to_string()),
            1,
        )
        .replacen(
            "__MESSAGE__",
            &serde_json::to_string(message).unwrap_or_else(|_| "\"\"".to_string()),
            1,
        )
}

/// Sends one chat message to a WebView account through the
/// experimental bridge: reuses the account's window if it is open,
/// otherwise creates it hidden (same per-account session profile),
/// then injects the driver script. The reply comes back through
/// `webview_bridge_reply` as a `webview-reply` frontend event.
#[tauri::command]
async fn webview_send_message(
    app: tauri::AppHandle,
    account_id: String,
    url: String,
    title: String,
    provider: String,
    message: String,
) -> Result<(), String> {
    let label = format!("webchat-{account_id}");
    let window = match app.get_webview_window(&label) {
        Some(w) => w,
        None => {
            let data_dir = webview_session_dir(&app, &account_id)?;
            let parsed = tauri::Url::parse(&url).map_err(|e| e.to_string())?;
            WebviewWindowBuilder::new(&app, &label, WebviewUrl::External(parsed))
                .title(title)
                .inner_size(1000.0, 700.0)
                .data_directory(data_dir)
                .visible(false)
                .build()
                .map_err(|e| e.to_string())?
        }
    };
    let script = webview_bridge_script(&account_id, &provider, &message);
    window.eval(&script).map_err(|e| e.to_string())?;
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
            clear_web_session,
            webview_bridge_reply,
            webview_send_message
        ])
        .run(tauri::generate_context!())
        .expect("error while running tauri application");
}
