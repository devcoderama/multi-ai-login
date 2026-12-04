// WebView-mode accounts (v1).
//
// In WebView mode the user logs in manually, exactly like in a browser:
// the app opens the provider's own web chat (chatgpt.com, claude.ai,
// muse.ai) in a separate Tauri window, the user signs in there, and the
// OS WebView keeps the session cookies locally on this device.
//
// What this file does NOT do (deliberately):
// - It does not read, copy, or extract cookies/tokens from the WebView.
// - It does not type into, click, or automate the provider's login page.
// - It does not call the provider's private web endpoints.
//
// Why: reusing a consumer subscription login programmatically is outside
// what OpenAI/Anthropic officially support for third-party apps, and
// Anthropic's terms now restrict subscription OAuth tokens in
// third-party tools. Automating it also risks rate limits, CAPTCHAs,
// and account restrictions. Manual login in a visible window is the
// honest, lowest-risk version of this mode.
//
// Known v1 limitation: Tauri WebViews on desktop share the app's cookie
// store by default, so two accounts of the SAME provider opened at the
// same time can leak into each other. For v1, open one WebView account
// at a time and close it before opening another account of the same
// provider. Real per-account partitions (separate cookie jars per
// account, e.g. muse1 vs muse2) are a later step and need Rust-side
// WebView configuration — do not claim v1 isolates them.

import { WebviewWindow } from "@tauri-apps/api/webviewWindow";
import { providerWebUrl } from "./accounts";
import type { Account } from "./accounts";

export function webUrlFor(account: Account): string {
  return providerWebUrl(account.provider);
}

/**
 * Open the provider's web chat for this account in its own Tauri window.
 * Returns the window label so the caller can focus/close it later.
 */
export async function openWebChat(account: Account): Promise<string> {
  const url = webUrlFor(account);
  if (!url) {
    throw new Error(`Provider ${account.provider} has no web chat URL configured.`);
  }
  const label = `webchat-${account.id}`;
  const existing = await WebviewWindow.getByLabel(label);
  if (existing) {
    await existing.setFocus();
    return label;
  }
  const win = new WebviewWindow(label, {
    url,
    title: `${account.label} — web chat`,
    width: 1000,
    height: 700,
  });
  await win.once("tauri://created", () => undefined);
  return label;
}
