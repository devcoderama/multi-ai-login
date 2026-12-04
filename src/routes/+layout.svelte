<script lang="ts">
  import "../app.css";
  import { MessageSquare, Users, Sparkles } from "@lucide/svelte";
  import { page } from "$app/stores";

  let { children } = $props();
  const isActive = (path: string) => $page.url.pathname === path;
</script>

<div class="min-h-screen bg-zinc-950 text-zinc-100">
  <header class="border-b border-zinc-800">
    <div class="mx-auto flex max-w-5xl items-center gap-2 px-4 py-3">
      <span class="flex h-9 w-9 items-center justify-center rounded-xl bg-violet-600">
        <Sparkles class="h-5 w-5 text-white" />
      </span>
      <div class="mr-4">
        <p class="text-sm font-bold leading-tight">multi-ai-login</p>
        <p class="text-xs text-zinc-400">Desktop · local sessions only</p>
      </div>
      <nav class="flex gap-1 text-sm">
        <a
          href="/"
          class="flex items-center gap-1.5 rounded-lg px-3 py-2 hover:bg-zinc-800 {isActive('/')
            ? 'bg-zinc-800 font-semibold text-white'
            : 'text-zinc-300'}"
        >
          <MessageSquare class="h-4 w-4" /> All-AI Chat
        </a>
        <a
          href="/accounts"
          class="flex items-center gap-1.5 rounded-lg px-3 py-2 hover:bg-zinc-800 {isActive(
            '/accounts',
          )
            ? 'bg-zinc-800 font-semibold text-white'
            : 'text-zinc-300'}"
        >
          <Users class="h-4 w-4" /> Accounts
        </a>
      </nav>
    </div>
  </header>
  <main class="mx-auto max-w-5xl px-4 py-6">
    {@render children()}
  </main>
</div>
