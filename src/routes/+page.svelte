<script lang="ts">
  import { onMount } from "svelte";
  import {
    Bot,
    ExternalLink,
    Globe,
    KeyRound,
    LoaderCircle,
    Plus,
    Send,
    TriangleAlert,
    User,
  } from "@lucide/svelte";
  import { loadAccounts, providerLabel, type Account } from "$lib/accounts";
  import { chatWithFallback, type ChatMessage } from "$lib/api-client";
  import { openWebChat } from "$lib/webview-accounts";

  let accounts = $state<Account[]>([]);
  let selectedId = $state("");
  let input = $state("");
  let sending = $state(false);
  let notice = $state("");
  let error = $state("");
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
</script>

{#if accounts.length === 0}
  <div class="rounded-2xl border border-zinc-800 bg-zinc-900 p-8 text-center">
    <Bot class="mx-auto mb-3 h-10 w-10 text-violet-400" />
    <h1 class="text-xl font-bold">No accounts yet</h1>
    <p class="mx-auto mt-2 max-w-md text-sm text-zinc-400">
      Add your first AI account — for example muse1, muse2, chatgpt1 — then pick it here
      to chat. API accounts chat here directly; WebView accounts open in their own window.
    </p>
    <a
      href="/accounts"
      class="mt-5 inline-flex items-center gap-2 rounded-xl bg-violet-600 px-4 py-2 text-sm font-semibold text-white hover:bg-violet-500"
    >
      <Plus class="h-4 w-4" /> Add an account
    </a>
  </div>
{:else}
  <div class="grid gap-4 md:grid-cols-[240px_1fr]">
    <aside class="rounded-2xl border border-zinc-800 bg-zinc-900 p-3">
      <h2 class="mb-2 px-2 text-xs font-semibold uppercase tracking-wide text-zinc-400">
        Choose an account
      </h2>
      <div class="space-y-1">
        {#each accounts as account (account.id)}
          <button
            onclick={() => setSelected(account.id)}
            class="flex w-full items-center gap-2 rounded-xl px-3 py-2 text-left text-sm hover:bg-zinc-800 {selectedId ===
            account.id
              ? 'bg-zinc-800 ring-1 ring-violet-500'
              : ''}"
          >
            {#if account.mode === "api"}
              <KeyRound class="h-4 w-4 shrink-0 text-emerald-400" />
            {:else}
              <Globe class="h-4 w-4 shrink-0 text-sky-400" />
            {/if}
            <span class="min-w-0 flex-1">
              <span class="block truncate font-semibold">{account.label}</span>
              <span class="block text-xs text-zinc-400">
                {providerLabel(account.provider)} · {account.mode}
              </span>
            </span>
          </button>
        {/each}
      </div>
      {#if selected}
        <p class="mt-3 px-2 text-xs leading-relaxed text-zinc-400">
          Fallback order for {providerLabel(selected.provider)}: {orderedForSelected
            .map((a) => a.label)
            .join(" → ")}
        </p>
      {/if}
    </aside>

    <section class="flex min-h-[480px] flex-col rounded-2xl border border-zinc-800 bg-zinc-900">
      <div class="flex items-center justify-between border-b border-zinc-800 px-4 py-3">
        <p class="flex items-center gap-2 text-sm font-semibold">
          <Bot class="h-4 w-4 text-violet-400" />
          {selected ? `Chatting as ${selected.label}` : "Chat"}
        </p>
        {#if selected?.mode === "webview"}
          <button
            onclick={openWeb}
            class="flex items-center gap-1.5 rounded-lg bg-sky-600 px-3 py-1.5 text-xs font-semibold text-white hover:bg-sky-500"
          >
            <ExternalLink class="h-3.5 w-3.5" /> Open web chat
          </button>
        {/if}
      </div>

      <div class="flex-1 space-y-3 overflow-y-auto p-4">
        {#if history.length === 0}
          <p class="text-sm text-zinc-400">
            {#if selected?.mode === "webview"}
              This is a WebView account. Open its web chat to sign in and chat there — the
              session stays in that window, separate from your other accounts.
            {:else}
              Type a message below. If {selected?.label} hits its limit, the app automatically
              falls back to the next {selected ? providerLabel(selected.provider) : ""} account.
            {/if}
          </p>
        {/if}
        {#each history as msg (msg.content + msg.role + (msg.accountLabel ?? ""))}
          <div
            class="flex gap-2 {msg.role === 'user' ? 'justify-end' : 'justify-start'}"
          >
            <div
              class="max-w-[85%] rounded-2xl px-3 py-2 text-sm whitespace-pre-wrap {msg.role ===
              'user'
                ? 'bg-violet-600 text-white'
                : 'bg-zinc-800 text-zinc-100'}"
            >
              {#if msg.role === "assistant" && msg.accountLabel}
                <p class="mb-1 flex items-center gap-1 text-[11px] font-semibold text-violet-300">
                  <Bot class="h-3 w-3" /> answered by {msg.accountLabel}
                </p>
              {:else if msg.role === "user"}
                <p class="mb-1 flex items-center gap-1 text-[11px] font-semibold text-violet-200">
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
        <p class="flex items-start gap-2 border-t border-zinc-800 px-4 py-2 text-xs text-amber-300">
          <TriangleAlert class="mt-0.5 h-3.5 w-3.5 shrink-0" /> {notice}
        </p>
      {/if}
      {#if error}
        <p class="flex items-start gap-2 border-t border-zinc-800 px-4 py-2 text-xs text-red-300">
          <TriangleAlert class="mt-0.5 h-3.5 w-3.5 shrink-0" /> {error}
        </p>
      {/if}

      <form onsubmit={send} class="flex gap-2 border-t border-zinc-800 p-3">
        <input
          bind:value={input}
          placeholder={selected?.mode === "webview"
            ? "WebView account — use Open web chat above"
            : "Message the selected AI…"}
          disabled={sending || selected?.mode === "webview"}
          class="min-w-0 flex-1 rounded-xl border border-zinc-700 bg-zinc-950 px-3 py-2 text-sm text-zinc-100 placeholder:text-zinc-500 focus:border-violet-500 focus:outline-none disabled:opacity-50"
        />
        <button
          type="submit"
          disabled={sending || selected?.mode === "webview" || !input.trim()}
          class="flex items-center gap-1.5 rounded-xl bg-violet-600 px-4 py-2 text-sm font-semibold text-white hover:bg-violet-500 disabled:opacity-50"
        >
          <Send class="h-4 w-4" /> Send
        </button>
      </form>
    </section>
  </div>
{/if}
