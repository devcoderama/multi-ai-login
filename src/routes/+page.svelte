<script lang="ts">
  import { onMount } from "svelte";
  import {
    ArrowRight,
    Bot,
    ExternalLink,
    LoaderCircle,
    Plus,
    Send,
    TriangleAlert,
    User,
  } from "@lucide/svelte";
  import ProviderIcon from "$lib/ProviderIcon.svelte";
  import { loadAccounts, providerLabel, type Account } from "$lib/accounts";
  import { chatWithFallback, type ChatMessage } from "$lib/api-client";
  import { openWebChat, clearWebSession } from "$lib/webview-accounts";

  let accounts = $state<Account[]>([]);
  let selectedId = $state("");
  let input = $state("");
  let sending = $state(false);
  let notice = $state("");
  let error = $state("");
  let confirmClear = $state(false);
  let history = $state<(ChatMessage & { accountLabel?: string })[]>([]);

  const selected = $derived(accounts.find((a) => a.id === selectedId));
  const orderedForSelected = $derived.by(() => {
    if (!selected) return [];
    const sameProvider = accounts.filter((a) => a.provider === selected.provider);
    return [selected, ...sameProvider.filter((a) => a.id !== selected.id)];
  });

  onMount(() => {
    accounts = loadAccounts();
    if (accounts.length > 0) selectedId = accounts[0].id;
  });

  function setSelected(id: string) {
    selectedId = id;
    history = [];
    notice = "";
    error = "";
    confirmClear = false;
  }

  async function send(event: Event) {
    event.preventDefault();
    if (!selected || sending) return;
    if (selected.mode === "webview") {
      error = "This account is WebView mode — chat in its own window with the button below.";
      return;
    }
    const text = input.trim();
    if (!text) return;
    input = "";
    error = "";
    notice = "";
    sending = true;
    const messages: ChatMessage[] = [...history, { role: "user", content: text }];
    history = messages;
    try {
      const result = await chatWithFallback(orderedForSelected, messages);
      history = [
        ...messages,
        { role: "assistant", content: result.reply, accountLabel: result.account.label },
      ];
      if (result.fallbacksUsed.length > 0) {
        const names = result.fallbacksUsed.map((a) => a.label).join(", ");
        notice = `Limit hit on ${names} — fell back to ${result.account.label}.`;
      }
    } catch (err) {
      error = err instanceof Error ? err.message : "Chat failed.";
      history = messages;
    } finally {
      sending = false;
    }
  }

  async function openWeb() {
    if (!selected) return;
    error = "";
    try {
      await openWebChat(selected);
    } catch (err) {
      error = err instanceof Error ? err.message : "Could not open the web chat window.";
    }
  }

  async function clearSession() {
    if (!selected) return;
    if (!confirmClear) {
      confirmClear = true;
      return;
    }
    confirmClear = false;
    error = "";
    try {
      await clearWebSession(selected);
      notice = `Signed out of ${selected.label} — its saved session was deleted. Open the web chat to sign in again.`;
    } catch (err) {
      error = err instanceof Error ? err.message : "Could not clear the saved session.";
    }
  }

  // Manual fallback for WebView accounts: automatic fallback is
  // API-only (the app cannot see a limit error inside the provider's
  // website without reading the page, which it never does). This
  // opens the next account of the same provider in one click — it is
  // already signed in, thanks to its own session profile.
  async function switchToNext() {
    const next = orderedForSelected[1];
    if (!next) return;
    setSelected(next.id);
    error = "";
    try {
      await openWebChat(next);
      notice = `Switched to ${next.label}. If its limit is hit too, switch again to the next account.`;
    } catch (err) {
      error = err instanceof Error ? err.message : "Could not open the next account's web chat.";
    }
  }
</script>

{#if accounts.length === 0}
  <!-- Empty state: one focal point, the Add-account CTA. -->
  <div class="mx-auto max-w-xl rounded-3xl border border-zinc-800 bg-zinc-900 px-6 py-12 text-center sm:px-12">
    <span class="mx-auto mb-5 flex h-14 w-14 items-center justify-center rounded-2xl bg-violet-600/15 ring-1 ring-violet-500/30">
      <Bot class="h-7 w-7 text-violet-400" />
    </span>
    <h1 class="text-2xl font-bold tracking-tight">No accounts yet</h1>
    <p class="mx-auto mt-3 max-w-md text-sm leading-relaxed text-zinc-400">
      Add your first AI account — for example muse1, muse2, or chatgpt1 — then pick it
      here to chat. API accounts chat here directly; WebView accounts open in their own
      window.
    </p>
    <a
      href="/accounts"
      class="mt-6 inline-flex min-h-11 items-center gap-2 rounded-xl bg-violet-600 px-5 py-2.5 text-sm font-semibold text-white shadow-lg shadow-violet-600/20 transition-colors hover:bg-violet-500"
    >
      <Plus class="h-4 w-4" /> Add an account
    </a>
  </div>
{:else}
  <div class="grid gap-4 lg:grid-cols-[264px_1fr]">
    <!-- Account picker: grouped, one list, clear active state. -->
    <aside class="rounded-2xl border border-zinc-800 bg-zinc-900 p-3">
      <h2 class="px-2 pb-2 pt-1 text-xs font-semibold uppercase tracking-wider text-zinc-400">
        Choose an account
      </h2>
      <div class="space-y-1">
        {#each accounts as account (account.id)}
          <button
            onclick={() => setSelected(account.id)}
            aria-pressed={selectedId === account.id}
            class="flex min-h-11 w-full items-center gap-2.5 rounded-xl px-3 py-2 text-left text-sm transition-colors hover:bg-zinc-800 {selectedId ===
            account.id
              ? 'bg-zinc-800 font-semibold text-white ring-1 ring-violet-500'
              : 'text-zinc-200'}"
          >
            <ProviderIcon provider={account.provider} size={36} />
            <span class="min-w-0 flex-1">
              <span class="block truncate">{account.label}</span>
              <span class="block text-xs font-normal text-zinc-400">
                {providerLabel(account.provider)} · {account.mode}
              </span>
            </span>
          </button>
        {/each}
      </div>
      {#if selected}
        <div class="mt-4 border-t border-zinc-800 px-2 pt-3">
          <p class="text-xs font-semibold uppercase tracking-wider text-zinc-400">Fallback order</p>
          <p class="mt-1.5 flex flex-wrap items-center gap-1.5 text-xs">
            {#each orderedForSelected as account, i (account.id)}
              <span class="rounded-full bg-zinc-800 px-2.5 py-1 font-medium text-zinc-200">{account.label}</span>
              {#if i < orderedForSelected.length - 1}<span class="text-zinc-500">→</span>{/if}
            {/each}
          </p>
          <p class="mt-2 text-xs leading-relaxed text-zinc-500">
            For {providerLabel(selected.provider)} only — other providers keep their own order.
          </p>
        </div>
      {/if}
    </aside>

    <!-- Chat: the message list is the content, the input is the CTA. -->
    <section class="flex min-h-[540px] flex-col overflow-hidden rounded-2xl border border-zinc-800 bg-zinc-900">
      <div class="flex min-h-14 items-center justify-between gap-3 border-b border-zinc-800 px-4 py-3 sm:px-5">
        <p class="flex min-w-0 items-center gap-2 text-sm font-semibold">
          {#if selected}
            <ProviderIcon provider={selected.provider} size={24} />
          {:else}
            <Bot class="h-4 w-4 shrink-0 text-violet-400" />
          {/if}
          <span class="truncate">{selected ? `Chatting as ${selected.label}` : "Chat"}</span>
        </p>
        {#if selected?.mode === "webview"}
          <div class="flex shrink-0 flex-wrap items-center justify-end gap-2">
            {#if orderedForSelected.length > 1}
              <button
                onclick={switchToNext}
                class="flex min-h-11 items-center gap-1.5 rounded-xl bg-violet-600 px-3.5 py-2 text-xs font-semibold text-white shadow-lg shadow-violet-600/20 transition-colors hover:bg-violet-500"
              >
                Pindah ke {orderedForSelected[1].label}
                <ArrowRight class="h-3.5 w-3.5" />
              </button>
            {/if}
            <button
              onclick={clearSession}
              class="flex min-h-11 items-center gap-1.5 rounded-xl px-3 py-2 text-xs font-semibold transition-colors {confirmClear
                ? 'bg-red-600 text-white hover:bg-red-500'
                : 'text-red-300 hover:bg-zinc-800'}"
            >
              {confirmClear ? "Click again to sign out" : "Clear session"}
            </button>
            <button
              onclick={openWeb}
              class="flex min-h-11 items-center gap-1.5 rounded-xl bg-sky-600 px-3.5 py-2 text-xs font-semibold text-white transition-colors hover:bg-sky-500"
            >
              <ExternalLink class="h-3.5 w-3.5" /> Open web chat
            </button>
          </div>
        {/if}
      </div>

      <div class="flex-1 space-y-4 overflow-y-auto px-4 py-5 sm:px-5">
        {#if history.length === 0}
          <div class="mx-auto max-w-md pt-10 text-center">
            <Bot class="mx-auto mb-3 h-8 w-8 text-zinc-600" />
            <p class="text-sm leading-relaxed text-zinc-400">
              {#if selected?.mode === "webview"}
                This is a WebView account with its own saved session. Open its
                web chat and sign in once — the login stays saved in this
                account's own profile, even after you close and reopen the
                app, and it never mixes with your other accounts.
              {:else}
                Type a message below. If {selected?.label} hits its limit, the app automatically
                falls back to the next {selected ? providerLabel(selected.provider) : ""} account.
              {/if}
            </p>
          </div>
        {/if}
        {#each history as msg (msg.content + msg.role + (msg.accountLabel ?? ""))}
          <div class="flex gap-2 {msg.role === 'user' ? 'justify-end' : 'justify-start'}">
            <div
              class="max-w-[80%] rounded-2xl px-4 py-2.5 text-sm leading-relaxed whitespace-pre-wrap {msg.role ===
              'user'
                ? 'rounded-br-md bg-violet-600 text-white'
                : 'rounded-bl-md bg-zinc-800 text-zinc-100 ring-1 ring-zinc-700/60'}"
            >
              {#if msg.role === "assistant" && msg.accountLabel}
                <p class="mb-1 flex items-center gap-1.5 text-[11px] font-semibold uppercase tracking-wide text-violet-300">
                  <Bot class="h-3 w-3" /> answered by {msg.accountLabel}
                </p>
              {:else if msg.role === "user"}
                <p class="mb-1 flex items-center gap-1.5 text-[11px] font-semibold uppercase tracking-wide text-violet-200">
                  <User class="h-3 w-3" /> you
                </p>
              {/if}
              {msg.content}
            </div>
          </div>
        {/each}
        {#if sending}
          <p class="flex items-center gap-2 text-sm text-zinc-400">
            <LoaderCircle class="h-4 w-4 animate-spin" /> Waiting for a reply…
          </p>
        {/if}
      </div>

      {#if notice}
        <p class="flex items-start gap-2 border-t border-zinc-800 bg-amber-950/30 px-4 py-2.5 text-xs leading-relaxed text-amber-200 sm:px-5">
          <TriangleAlert class="mt-0.5 h-3.5 w-3.5 shrink-0" /> {notice}
        </p>
      {/if}
      {#if error}
        <p class="flex items-start gap-2 border-t border-zinc-800 bg-red-950/30 px-4 py-2.5 text-xs leading-relaxed text-red-200 sm:px-5">
          <TriangleAlert class="mt-0.5 h-3.5 w-3.5 shrink-0" /> {error}
        </p>
      {/if}

      <form onsubmit={send} class="flex items-center gap-2 border-t border-zinc-800 p-3 sm:p-4">
        <input
          bind:value={input}
          placeholder={selected?.mode === "webview"
            ? "WebView account — use Open web chat above"
            : "Message the selected AI…"}
          disabled={sending || selected?.mode === "webview"}
          class="min-h-11 min-w-0 flex-1 rounded-xl border border-zinc-700 bg-zinc-950 px-4 py-2.5 text-sm text-zinc-100 placeholder:text-zinc-500 focus:border-violet-500 focus:outline-none disabled:opacity-50"
        />
        <button
          type="submit"
          disabled={sending || selected?.mode === "webview" || !input.trim()}
          class="flex min-h-11 shrink-0 items-center gap-2 rounded-xl bg-violet-600 px-4 py-2.5 text-sm font-semibold text-white shadow-lg shadow-violet-600/20 transition-colors hover:bg-violet-500 disabled:opacity-50"
        >
          <Send class="h-4 w-4" /> <span class="hidden sm:inline">Send</span>
        </button>
      </form>
    </section>
  </div>
{/if}
