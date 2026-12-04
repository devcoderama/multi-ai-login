# multi-ai-login

Desktop app (Tauri + Rust + Svelte + Tailwind) to log in to many AI accounts
— Muse, ChatGPT, Claude, Gemini, and other OpenAI-compatible providers —
from one place, without switching webs or apps.

One account = one login: `muse1`, `muse2`, `chatgpt1`, `chatgpt2`, and so on.
Pick an account on the All-AI Chat page. If it hits its limit, the app
automatically falls back to the next account of the same provider.

## Install

Ready installers for Linux, macOS and Windows are on the
[Releases page](https://github.com/devcoderama/multi-ai-login/releases).
Full install, update and uninstall instructions are in
[INSTALL.md](INSTALL.md).

Quick install — Linux / macOS:

```bash
curl -fsSL https://raw.githubusercontent.com/devcoderama/multi-ai-login/main/scripts/install.sh | bash
```

Quick install — Windows (PowerShell as Administrator):

```powershell
irm https://raw.githubusercontent.com/devcoderama/multi-ai-login/main/scripts/install.ps1 | iex
```

## Stack

- **Rust + Tauri 2** — desktop app, local only, no server
- **Svelte 5 + SvelteKit + Tailwind CSS v4** — frontend
- **Lucide** (`@lucide/svelte`) — icons. Lucide was chosen over FontAwesome:
  lighter, tree-shakeable, consistent outline style, and made for modern
  component apps like this one.

## Two ways to connect an account

### 1. API mode (recommended, most reliable)

Add an API key for the provider and chat directly inside the app:

- ChatGPT — OpenAI API key (pay-per-token, separate from a Plus subscription)
- Claude — Anthropic API key (pay-per-token, separate from a Pro subscription)
- Gemini — Google AI Studio API key (OpenAI-compatible endpoint)
- Other — any OpenAI-compatible endpoint, set its base URL

Fallback works best here: a 429 / quota error on `muse1` moves the chat
to `muse2` automatically, and the UI tells you which account answered.

### 2. WebView mode (for subscription accounts)

No API key needed. The app opens the provider's own web chat
(`muse.ai`, `chatgpt.com`, `claude.ai`) in a separate window and you log
in manually, exactly like in a browser. The session cookies stay on this
device.

Limits of this mode, honestly:

- There is no official way for a third-party app to use a consumer
  subscription (ChatGPT Plus / Claude Pro) for model calls. Anthropic's
  terms now restrict subscription OAuth tokens in third-party tools, and
  automating a web login can trigger rate limits, CAPTCHAs, or account
  restrictions. By default this app never automates a login, never reads
  cookies or tokens from the WebView, and never calls a provider's
  private web endpoints.
- Each WebView account now has its own saved session profile
  (`<app data>/webview-sessions/<account id>/`), so muse1 and muse2 keep
  separate logins and stay signed in across app restarts. Use "Clear
  session" on the Chat page to sign one account out. Automatic fallback
  does not work in WebView mode (the app cannot see a limit error inside
  the provider's website) — instead the Chat page has a one-click
  "Pindah ke <next account>" button that opens the next account of the
  same provider, already signed in.
- **Experimental WebView bridge (v0.1.4, opt-in):** with "In-app chat"
  turned on, typing in the app's own chat box drives that account's web
  chat window in the background — the app types into the provider's
  chat box, clicks send, and reads the reply back from the page, so
  every logged-in AI (including Muse) works from the one chat page.
  Be clear-eyed about this: it IS automation of the provider's website,
  it can break whenever the provider changes its layout, and it carries
  the ban / CAPTCHA risk above. Turn "In-app chat" off to go back to
  manual WebView chat. API mode remains the supported path.
- Muse has no public API, so Muse accounts are WebView-only for now.

## Sessions are local

Accounts and chats live only on this device (v1: browser localStorage).
Nothing is sent to any server except the provider you chat with.

> v1 limitation: API keys are stored in localStorage as plain text.
> Move them to encrypted Rust storage (Tauri Stronghold / OS keychain)
> before sharing the device or shipping widely. The Rust command
> `app_data_dir` is already there as the starting point for that.

## Run it (desktop, from source)

```bash
npm install
npm run tauri dev
```

Build the frontend only:

```bash
npm run build
```

Check the Rust backend (needs the Linux Tauri system libraries,
e.g. `libwebkit2gtk-4.1-dev`, `libjavascriptcoregtk-4.1-dev`,
`libsoup-3.0-dev` on Ubuntu/Debian):

```bash
npm run tauri build
# or, faster check without packaging:
cargo check --manifest-path src-tauri/Cargo.toml
```

Mobile (Android / iOS) is deliberately out of scope for v1.
Desktop first; mobile later, once desktop is solid.

## Project layout

- `src/lib/accounts.ts` — account model + local storage
- `src/lib/api-client.ts` — unified chat + fallback across accounts
- `src/lib/webview-accounts.ts` — open a provider's web chat per account
- `src/routes/+page.svelte` — All-AI Chat page
- `src/routes/accounts/+page.svelte` — Accounts page
- `src-tauri/` — Rust backend (`greet`, `app_data_dir` commands)
