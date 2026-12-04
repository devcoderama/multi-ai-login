<script lang="ts">
  import { onMount } from "svelte";
  import {
    Globe,
    KeyRound,
    Plus,
    ShieldAlert,
    Trash2,
    Users,
  } from "@lucide/svelte";
  import {
    PROVIDERS,
    loadAccounts,
    newAccountId,
    providerLabel,
    saveAccounts,
    type Account,
    type AccountMode,
    type Provider,
  } from "$lib/accounts";

  let accounts = $state<Account[]>([]);
  let label = $state("");
  let provider = $state<Provider>("muse");
  let mode = $state<AccountMode>("api");
  let model = $state("");
  let baseUrl = $state("");
  let apiKey = $state("");
  let formError = $state("");

  onMount(() => {
    accounts = loadAccounts();
  });

  const providerNote = $derived(PROVIDERS.find((p) => p.value === provider)?.apiNote ?? "");

  function addAccount(event: Event) {
    event.preventDefault();
    formError = "";
    const cleanLabel = label.trim();
    if (!cleanLabel) {
      formError = "Give the account a label, e.g. muse1 or chatgpt2.";
      return;
    }
    if (accounts.some((a) => a.label === cleanLabel)) {
      formError = `An account called ${cleanLabel} already exists.`;
      return;
    }
    if (mode === "api" && !apiKey.trim()) {
      formError = "API mode needs an API key.";
      return;
    }
    if (mode === "api" && provider === "muse") {
      formError = "Muse has no public API — choose WebView mode for Muse accounts.";
      return;
    }
    const account: Account = {
      id: newAccountId(),
      label: cleanLabel,
      provider,
      mode,
      model: model.trim(),
      baseUrl: baseUrl.trim(),
      apiKey: apiKey.trim(),
      createdAt: new Date().toISOString(),
    };
    accounts = [...accounts, account];
    saveAccounts(accounts);
    label = "";
    model = "";
    baseUrl = "";
    apiKey = "";
  }

  function removeAccount(id: string) {
    accounts = accounts.filter((a) => a.id !== id);
    saveAccounts(accounts);
  }
</script>

<div class="mx-auto max-w-3xl space-y-6">
  <header>
    <h1 class="flex items-center gap-2.5 text-2xl font-bold tracking-tight">
      <Users class="h-6 w-6 text-violet-400" /> Accounts
    </h1>
    <p class="mt-2 max-w-2xl text-sm leading-relaxed text-zinc-400">
      One account = one login. Add muse1 and muse2 for the same provider and the chat page
      will fall back from the first to the second when it hits a limit. Sessions are stored
      only on this device.
    </p>
  </header>

  <!-- Add account: one focal point, the Add button. -->
  <form
    onsubmit={addAccount}
    class="space-y-5 rounded-2xl border border-zinc-800 bg-zinc-900 p-5 sm:p-6"
  >
    <h2 class="text-xs font-semibold uppercase tracking-wider text-zinc-400">Add an account</h2>
    <div class="grid gap-4 sm:grid-cols-2">
      <label class="block">
        <span class="mb-1.5 block text-xs font-semibold uppercase tracking-wide text-zinc-300">Label</span>
        <input
          bind:value={label}
          placeholder="muse1"
          class="min-h-11 w-full rounded-xl border border-zinc-700 bg-zinc-950 px-3.5 py-2.5 text-sm focus:border-violet-500 focus:outline-none"
        />
      </label>
      <label class="block">
        <span class="mb-1.5 block text-xs font-semibold uppercase tracking-wide text-zinc-300">Provider</span>
        <select
          bind:value={provider}
          class="min-h-11 w-full rounded-xl border border-zinc-700 bg-zinc-950 px-3.5 py-2.5 text-sm focus:border-violet-500 focus:outline-none"
        >
          {#each PROVIDERS as p (p.value)}
            <option value={p.value}>{p.label}</option>
          {/each}
        </select>
      </label>
      <label class="block">
        <span class="mb-1.5 block text-xs font-semibold uppercase tracking-wide text-zinc-300">Mode</span>
        <select
          bind:value={mode}
          class="min-h-11 w-full rounded-xl border border-zinc-700 bg-zinc-950 px-3.5 py-2.5 text-sm focus:border-violet-500 focus:outline-none"
        >
          <option value="api">API — chat here, with an API key</option>
          <option value="webview">WebView — log in manually in its own window</option>
        </select>
      </label>
      <label class="block">
        <span class="mb-1.5 block text-xs font-semibold uppercase tracking-wide text-zinc-300">
          Model <span class="font-normal normal-case text-zinc-500">(API mode, optional)</span>
        </span>
        <input
          bind:value={model}
          placeholder="e.g. gpt-4o-mini"
          class="min-h-11 w-full rounded-xl border border-zinc-700 bg-zinc-950 px-3.5 py-2.5 text-sm focus:border-violet-500 focus:outline-none"
        />
      </label>
    </div>

    {#if mode === "api"}
      <label class="block">
        <span class="mb-1.5 flex items-center gap-1.5 text-xs font-semibold uppercase tracking-wide text-zinc-300">
          <KeyRound class="h-4 w-4 text-emerald-400" /> API key
        </span>
        <input
          type="password"
          bind:value={apiKey}
          placeholder="sk-…"
          autocomplete="off"
          class="min-h-11 w-full rounded-xl border border-zinc-700 bg-zinc-950 px-3.5 py-2.5 text-sm focus:border-violet-500 focus:outline-none"
        />
      </label>
      <label class="block">
        <span class="mb-1.5 block text-xs font-semibold uppercase tracking-wide text-zinc-300">
          Base URL <span class="font-normal normal-case text-zinc-500">(optional, for other OpenAI-compatible endpoints)</span>
        </span>
        <input
          bind:value={baseUrl}
          placeholder="https://api.openai.com/v1"
          class="min-h-11 w-full rounded-xl border border-zinc-700 bg-zinc-950 px-3.5 py-2.5 text-sm focus:border-violet-500 focus:outline-none"
        />
      </label>
    {:else}
      <p class="flex items-start gap-2.5 rounded-xl bg-sky-950/60 px-4 py-3 text-xs leading-relaxed text-sky-200 ring-1 ring-sky-900/60">
        <Globe class="mt-0.5 h-4 w-4 shrink-0" />
        WebView mode: after adding, open this account from the Chat page and sign in on the
        provider's own site. No key is needed, and the app never reads your login.
        The session is saved in this account's own profile, so you stay signed
        in after restarting the app and it never mixes with your other accounts.
        Use "Clear session" on the Chat page to sign out of one account.
      </p>
    {/if}

    <p class="text-xs leading-relaxed text-zinc-400">{providerNote}</p>
    {#if formError}
      <p class="text-sm font-medium text-red-300">{formError}</p>
    {/if}
    <button
      type="submit"
      class="flex min-h-11 items-center gap-2 rounded-xl bg-violet-600 px-5 py-2.5 text-sm font-semibold text-white shadow-lg shadow-violet-600/20 transition-colors hover:bg-violet-500"
    >
      <Plus class="h-4 w-4" /> Add account
    </button>
  </form>

  <p class="flex items-start gap-2.5 rounded-xl border border-amber-900/60 bg-amber-950/40 px-4 py-3 text-xs leading-relaxed text-amber-200">
    <ShieldAlert class="mt-0.5 h-4 w-4 shrink-0" />
    v1 stores API keys in local storage on this device. Move them to encrypted Rust storage
    before sharing this device or shipping the app widely.
  </p>

  <section>
    <h2 class="mb-3 text-xs font-semibold uppercase tracking-wider text-zinc-400">
      Your accounts · {accounts.length}
    </h2>
    {#if accounts.length === 0}
      <p class="rounded-2xl border border-dashed border-zinc-800 px-4 py-8 text-center text-sm text-zinc-400">
        No accounts yet — add your first one above.
      </p>
    {:else}
      <ul class="space-y-2">
        {#each accounts as account (account.id)}
          <li
            class="flex items-center gap-3 rounded-2xl border border-zinc-800 bg-zinc-900 px-4 py-3.5"
          >
            {#if account.mode === "api"}
              <KeyRound class="h-5 w-5 shrink-0 text-emerald-400" />
            {:else}
              <Globe class="h-5 w-5 shrink-0 text-sky-400" />
            {/if}
            <div class="min-w-0 flex-1">
              <p class="truncate text-sm font-semibold">{account.label}</p>
              <p class="text-xs text-zinc-400">
                {providerLabel(account.provider)} · {account.mode}{account.model
                  ? ` · ${account.model}`
                  : ""}
              </p>
            </div>
            <button
              onclick={() => removeAccount(account.id)}
              aria-label={`Delete ${account.label}`}
              class="flex min-h-11 items-center gap-1.5 rounded-xl px-3 py-2 text-xs font-medium text-red-300 transition-colors hover:bg-zinc-800"
            >
              <Trash2 class="h-4 w-4" /> Delete
            </button>
          </li>
        {/each}
      </ul>
    {/if}
  </section>
</div>
