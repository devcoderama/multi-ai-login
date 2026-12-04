// WebView-mode accounts (v2 — per-account profiles).
//
// In WebView mode the user logs in manually, exactly like in a browser:
// the app opens the provider's own web chat (chatgpt.com, claude.ai,
// muse.ai) in a separate Tauri window and the user signs in there.
//
// Native session, no scraping: the window is created by the Rust
// command `open_web_chat` with a data directory of its own,
// `<app_data_dir>/webview-sessions/<account_id>/`. The OS WebView
// itself stores that account's cookies / localStorage / IndexedDB
// there, so the session survives closing and reopening the app, and
// two accounts of the same provider (muse1 vs muse2) finally have
// separate logins. That is the whole mechanism — the app never reads
// the session back out of the WebView.
//
// What this file (and the Rust side) does NOT do (deliberately):
// - It does not read, copy, or extract cookies/tokens from the WebView.
// - It does not read the page's DOM, run scripts in it, or scrape muse.ai.
// - It does not type into, click, or automate the provider's login page.
// - It does not call the provider's private web endpoints.
//
// Why: reusing a consumer subscription login programmatically is outside
// what OpenAI/Anthropic officially support for third-party apps, and
// Anthropic's terms now restrict subscription OAuth tokens in
// third-party tools. Automating a login or scraping the web chat also
// risks rate limits, CAPTCHAs, and account restrictions. Manual login
// in a visible window with a persistent per-account profile is the
// honest, lowest-risk version of this mode — and it is also what makes
// the session feel native: log in once, stay logged in.

import { invoke } from "@tauri-apps/api/core";
import { providerWebUrl } from "./accounts";
import type { Account } from "./accounts";

export function webUrlFor(account: Account): string {
  return providerWebUrl(account.provider);
}

/**
 * Open the provider's web chat for this account in its own Tauri window,
 * with the account's own session profile. If the window is already open,
 * it is focused instead. Returns the window label.
 */
export async function openWebChat(account: Account): Promise<string> {
  const url = webUrlFor(account);
  if (!url) {
    throw new Error(`Provider ${account.provider} has no web chat URL configured.`);
  }
  return invoke<string>("open_web_chat", {
    account_id: account.id,
    url,
    title: `${account.label} — web chat`,
  });
}

/**
 * Log the account out of its WebView session: closes its window (if open)
 * and deletes its profile directory. The next open will ask for a fresh
 * login. Other accounts are not affected.
 */
export async function clearWebSession(account: Account): Promise<void> {
  await invoke("clear_web_session", { account_id: account.id });
}
