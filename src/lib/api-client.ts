// Unified chat client for API-mode accounts (v1).
//
// How fallback works: the caller passes the accounts for one provider
// in priority order (e.g. muse1, then muse2). We try them one by one.
// A 429 / 402 / quota / rate-limit error moves to the next account.
// Any other error stops and is reported — we do not silently retry
// auth errors (401/403) on the next account, because that would burn
// through accounts for a key problem, not a limit problem.
//
// Supported in v1:
// - OpenAI-compatible chat completions (ChatGPT via OpenAI API key,
//   Gemini via Google AI Studio, any other OpenAI-compatible endpoint).
// - Anthropic Messages API (Claude via Anthropic API key).
// Not supported via API in v1:
// - Muse: no public API is known, use WebView mode instead.
//   chatWithFallback() returns a clear error for muse + api mode.
//
// API keys are sent only to the provider's own endpoint, never to
// any other server, and never logged.

import type { Account, Provider } from "./accounts";

export interface ChatMessage {
  role: "user" | "assistant" | "system";
  content: string;
}

export interface ChatResult {
  /** The account that actually answered. */
  account: Account;
  reply: string;
  /** Accounts that were skipped because they hit a limit, in order. */
  fallbacksUsed: Account[];
}

export class ChatError extends Error {
  status?: number;
  account: Account;
  constructor(account: Account, message: string, status?: number) {
    super(message);
    this.account = account;
    this.status = status;
  }
}

function isLimitError(status?: number, text = ""): boolean {
  if (status === 429 || status === 402) return true;
  const lower = text.toLowerCase();
  return (
    lower.includes("rate limit") ||
    lower.includes("rate_limit") ||
    lower.includes("quota") ||
    lower.includes("usage limit") ||
    lower.includes("insufficient_quota")
  );
}

function defaultBaseUrl(account: Account): string {
  if (account.baseUrl.trim()) return account.baseUrl.trim().replace(/\/$/, "");
  switch (account.provider) {
    case "chatgpt":
      return "https://api.openai.com/v1";
    case "gemini":
      return "https://generativelanguage.googleapis.com/v1beta/openai";
    case "claude":
      return "https://api.anthropic.com";
    default:
      return "";
  }
}

function defaultModel(account: Account): string {
  if (account.model.trim()) return account.model.trim();
  switch (account.provider) {
    case "chatgpt":
      return "gpt-4o-mini";
    case "claude":
      return "claude-sonnet-4-5";
    case "gemini":
      return "gemini-2.5-flash";
    default:
      return "";
  }
}

async function callOpenAiCompatible(account: Account, messages: ChatMessage[]): Promise<string> {
  const baseUrl = defaultBaseUrl(account);
  const res = await fetch(`${baseUrl}/chat/completions`, {
    method: "POST",
    headers: {
      "Content-Type": "application/json",
      Authorization: `Bearer ${account.apiKey}`,
    },
    body: JSON.stringify({
      model: defaultModel(account),
      messages: messages.map((m) => ({ role: m.role, content: m.content })),
    }),
  });
  const text = await res.text();
  if (!res.ok) throw new ChatError(account, `API error ${res.status}: ${text.slice(0, 300)}`, res.status);
  const data = JSON.parse(text) as { choices?: { message?: { content?: string } }[] };
  const reply = data.choices?.[0]?.message?.content ?? "";
  if (!reply) throw new ChatError(account, "API returned an empty reply.", res.status);
  return reply;
}

async function callAnthropic(account: Account, messages: ChatMessage[]): Promise<string> {
  const system = messages.filter((m) => m.role === "system").map((m) => m.content).join("\n");
  const rest = messages
    .filter((m) => m.role !== "system")
    .map((m) => ({ role: m.role, content: m.content }));
  const res = await fetch(`${defaultBaseUrl(account)}/v1/messages`, {
    method: "POST",
    headers: {
      "Content-Type": "application/json",
      "x-api-key": account.apiKey,
      "anthropic-version": "2023-06-01",
      // Browser fetch to api.anthropic.com is blocked by CORS in a plain
      // web page; inside Tauri the request goes through the app, but if
      // a provider blocks browser-origin requests, use the Rust backend
      // as a proxy in a later version instead of working around it here.
      "anthropic-dangerous-direct-browser-access": "true",
    },
    body: JSON.stringify({
      model: defaultModel(account),
      max_tokens: 4096,
      ...(system ? { system } : {}),
      messages: rest,
    }),
  });
  const text = await res.text();
  if (!res.ok) throw new ChatError(account, `API error ${res.status}: ${text.slice(0, 300)}`, res.status);
  const data = JSON.parse(text) as { content?: { type?: string; text?: string }[] };
  const reply = (data.content ?? [])
    .filter((c) => c.type === "text")
    .map((c) => c.text ?? "")
    .join("");
  if (!reply) throw new ChatError(account, "API returned an empty reply.", res.status);
  return reply;
}

async function callOne(account: Account, messages: ChatMessage[]): Promise<string> {
  if (!account.apiKey.trim()) {
    throw new ChatError(account, `Account ${account.label} has no API key set.`);
  }
  switch (account.provider as Provider) {
    case "muse":
      throw new ChatError(
        account,
        "Muse has no public API — use WebView mode for this account.",
      );
    case "claude":
      return callAnthropic(account, messages);
    case "chatgpt":
    case "gemini":
    case "other":
      return callOpenAiCompatible(account, messages);
    default:
      throw new ChatError(account, `Unknown provider: ${account.provider}`);
  }
}

/**
 * Try the given accounts in order until one answers.
 * Throws the last error if every account fails.
 */
export async function chatWithFallback(
  accountsInOrder: Account[],
  messages: ChatMessage[],
): Promise<ChatResult> {
  if (accountsInOrder.length === 0) {
    throw new Error("No account selected. Add an account on the Accounts page first.");
  }
  const fallbacksUsed: Account[] = [];
  let lastError: unknown = null;

  for (const account of accountsInOrder) {
    try {
      const reply = await callOne(account, messages);
      return { account, reply, fallbacksUsed };
    } catch (err) {
      lastError = err;
      const status = err instanceof ChatError ? err.status : undefined;
      const text = err instanceof Error ? err.message : "";
      const isLast = account === accountsInOrder[accountsInOrder.length - 1];
      if (isLimitError(status, text) && !isLast) {
        // Limit hit: fall through to the next account (e.g. muse1 -> muse2).
        fallbacksUsed.push(account);
        continue;
      }
      throw err;
    }
  }
  throw lastError ?? new Error("All accounts failed.");
}
