// Accounts model for multi-ai-login (v1, desktop-first).
//
// An account is one login to one AI provider, e.g. muse1, muse2,
// chatgpt1, chatgpt2. The same provider can have many accounts, and
// the chat layer tries them in order and falls back on limit errors.
//
// Storage (v1): localStorage only, on this device. API keys are stored
// there as plain text for now — that is a known v1 limitation.
// Next step: move secrets to encrypted Rust storage (Tauri Stronghold
// or the OS keychain) and keep only non-secret metadata in localStorage.
// Never commit a real key, and never send accounts to any server.

export type Provider = "muse" | "chatgpt" | "claude" | "gemini" | "other";
export type AccountMode = "api" | "webview";

export interface Account {
  id: string;
  label: string; // e.g. "muse1", "chatgpt2"
  provider: Provider;
  mode: AccountMode;
  /** Model name for API mode, e.g. "gpt-5", "claude-sonnet-4-5". Empty = provider default. */
  model: string;
  /** Base URL for API mode. Empty = provider default (see api-client.ts). */
  baseUrl: string;
  /** API key for API mode. Empty for webview mode. */
  apiKey: string;
  createdAt: string; // ISO date
}

export const PROVIDERS: { value: Provider; label: string; webUrl: string; apiNote: string }[] = [
  {
    value: "muse",
    label: "Muse",
    webUrl: "https://muse.ai",
    apiNote: "No public API known — use WebView mode.",
  },
  {
    value: "chatgpt",
    label: "ChatGPT",
    webUrl: "https://chatgpt.com",
    apiNote: "API mode uses an OpenAI API key (pay-per-token, separate from a Plus subscription).",
  },
  {
    value: "claude",
    label: "Claude",
    webUrl: "https://claude.ai",
    apiNote: "API mode uses an Anthropic API key (pay-per-token, separate from a Pro subscription).",
  },
  {
    value: "gemini",
    label: "Gemini",
    webUrl: "https://gemini.google.com",
    apiNote: "API mode uses a Google AI Studio API key (OpenAI-compatible endpoint).",
  },
  {
    value: "other",
    label: "Other (OpenAI-compatible)",
    webUrl: "",
    apiNote: "API mode only — set the base URL to any OpenAI-compatible endpoint.",
  },
];

export function providerLabel(provider: Provider): string {
  return PROVIDERS.find((p) => p.value === provider)?.label ?? provider;
}

export function providerWebUrl(provider: Provider): string {
  return PROVIDERS.find((p) => p.value === provider)?.webUrl ?? "";
}

const STORAGE_KEY = "multi-ai-login:accounts:v1";

export function loadAccounts(): Account[] {
  if (typeof localStorage === "undefined") return [];
  try {
    const raw = localStorage.getItem(STORAGE_KEY);
    if (!raw) return [];
    const parsed = JSON.parse(raw) as Account[];
    return Array.isArray(parsed) ? parsed : [];
  } catch {
    return [];
  }
}

export function saveAccounts(accounts: Account[]): void {
  if (typeof localStorage === "undefined") return;
  localStorage.setItem(STORAGE_KEY, JSON.stringify(accounts));
}

export function newAccountId(): string {
  return `acc_${Date.now().toString(36)}_${Math.random().toString(36).slice(2, 8)}`;
}

export function accountsForProvider(accounts: Account[], provider: Provider): Account[] {
  return accounts.filter((a) => a.provider === provider);
}
