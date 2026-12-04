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

<div class="space-y-4">
  <div class="flex items-center gap-2">
    <Users class="h-5 w-5 text-violet-400" />
    <h1 class="text-xl font-bold">Accounts</h1>
  </div>
  <p class="max-w-2xl text-sm text-zinc-400">
    One account = one login. Add muse1 and muse2 for the same provider and the chat page
    will fall back from the first to the second when it hits a limit. Sessions are stored
    only on this device.
  </p>

  <form
    onsubmit={addAccount}
    class="space-y-3 rounded-2xl border border-zinc-800 bg-zinc-900 p-4"
  >
    <div class="grid gap-3 sm:grid-cols-2">
      <label class="block text-sm">
        <span class="mb-1 block font-semibold">Label</span>
        <input
          bind:value={label}
          placeholder="muse1"
          class="w-full rounded-xl border border-zinc-700 bg-zinc-950 px-3 py-2 text-sm focus:border-violet-500 focus:outline-none"
        />
      </label>
      <label class="block text-sm">
        <span class="mb-1 block font-semibold">Provider</span>
        <select
          bind:value={provider}
          class="w-full rounded-xl border border-zinc-700 bg-zinc-950 px-3 py-2 text-sm focus:border-violet-500 focus:outline-none"
        >
          {#each PROVIDERS as p (p.value)}
            <option value={p.value}>{p.label}</option>
          {/each}
        </select>
      </label>
      <label class="block text-sm">
        <span class="mb-1 block font-semibold">Mode</span>
        <select
          bind:value={mode}
          class="w-full rounded-xl border border-zinc-700 bg-zinc-950 px-3 py-2 text-sm focus:border-violet-500 focus:outline-none"
        >
          <option value="api">API — chat here, with an API key</option>
          <option value="webview">WebView — log in manually in its own window</option>
        </select>
      </label>
      <label class="block text-sm">
        <span class="mb-1 block font-semibold">Model <span class="font-normal text-zinc-400">(API mode, optional)</span></span>
        <input
          bind:value={model}
          placeholder="e.g. gpt-4o-mini"
          class="w-full rounded-xl border border-zinc-700 bg-zinc-950 px-3 py-2 text-sm focus:border-violet-500 focus:outline-none"
        />
      </label>
    </div>

    {#if mode === "api"}
      <label class="block text-sm">
        <span class="mb-1 flex items-center gap-1.5 font-semibold">
          <KeyRound class="h-4 w-4 text-emerald-400" /> API key
        </span>
        <input
          type="password"
          bind:value={apiKey}
          placeholder="sk-…"
          autocomplete="off"
          class="w-full rounded-xl border border-zinc-700 bg-zinc-950 px-3 py-2 text-sm focus:border-violet-500 focus:outline-none"
        />
      </label>
      <label class="block text-sm">
        <span class="mb-1 block font-semibold">Base URL <span class="font-normal text-zinc-400">(optional, for other OpenAI-compatible endpoints)</span></span>
        <input
          bind:value={baseUrl}
          placeholder="https://api.openai.com/v1"
          class="w-full rounded-xl border border-zinc-700 bg-zinc-950 px-3 py-2 text-sm focus:border-violet-500 focus:outline-none"
        />
      </label>
    {:else}
      <p class="flex items-start gap-2 rounded-xl bg-sky-950/60 px-3 py-2 text-xs leading-relaxed text-sky-200">
        <Globe class="mt-0.5 h-4 w-4 shrink-0" />
        WebView mode: after adding, open this account from the Chat page and sign in on the
        provider's own site. No key is needed, and the app never reads your login.
      </p>
    {/if}

    <p class="text-xs text-zinc-400">{providerNote}</p>
    {#if formError}
      <p class="text-sm text-red-300">{formError}</p>
    {/if}
    <button
      type="submit"
      class="flex items-center gap-2 rounded-xl bg-violet-600 px-4 py-2 text-sm font-semibold text-white hover:bg-violet-500"
    >
      <Plus class="h-4 w-4" /> Add account
    </button>
  </form>

  <p class="flex items-start gap-2 rounded-xl border border-amber-900/60 bg-amber-950/40 px-3 py-2 text-xs leading-relaxed text-amber-200">
    <ShieldAlert class="mt-0.5 h-4 w-4 shrink-0" />
    v1 stores API keys in local storage on this device. Move them to encrypted Rust storage
    before sharing this device or shipping the app widely.
  </p>

  {#if accounts.length === 0}
    <p class="text-sm text-zinc-400">No accounts yet.</p>
  {:else}
    <ul class="space-y-2">
      {#each accounts as account (account.id)}
        <li
          class="flex items-center gap-3 rounded-2xl border border-zinc-800 bg-zinc-900 px-4 py-3"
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
            class="flex items-center gap-1 rounded-lg px-2 py-1.5 text-xs text-red-300 hover:bg-zinc-800"
          >
            <Trash2 class="h-4 w-4" /> Delete
          </button>
        </li>
      {/each}
    </ul>
  {/if}
</div>
