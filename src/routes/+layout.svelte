<script lang="ts">
  import "../app.css";
  import { MessageSquare, Users, Sparkles } from "@lucide/svelte";
  import { page } from "$app/stores";

  let { children } = $props();
  const isActive = (path: string) => $page.url.pathname === path;
</script>

<div class="min-h-screen bg-zinc-950 text-zinc-100">
  <!-- Header: one focal point — the product name. Nav is secondary. -->
  <header class="sticky top-0 z-10 border-b border-zinc-800/80 bg-zinc-950/90 backdrop-blur">
    <div class="mx-auto flex h-14 max-w-6xl items-center gap-3 px-4 sm:px-6">
      <span
        class="flex h-9 w-9 shrink-0 items-center justify-center rounded-xl bg-violet-600 shadow-lg shadow-violet-600/20"
      >
        <Sparkles class="h-5 w-5 text-white" />
      </span>
      <div class="mr-2 leading-tight">
        <p class="text-[15px] font-bold tracking-tight">multi-ai-login</p>
        <p class="text-xs text-zinc-400">All your AI accounts, in one place</p>
      </div>
      <nav class="ml-auto flex gap-1 text-sm" aria-label="Main">
        <a
          href="/"
          aria-current={isActive("/") ? "page" : undefined}
          class="flex min-h-11 items-center gap-2 rounded-xl px-3 py-2 transition-colors hover:bg-zinc-800 hover:text-white {isActive(
            '/',
          )
            ? 'bg-zinc-800 font-semibold text-white ring-1 ring-zinc-700'
            : 'text-zinc-300'}"
        >
          <MessageSquare class="h-4 w-4" /> <span class="hidden sm:inline">All-AI Chat</span><span
            class="sm:hidden">Chat</span
          >
        </a>
        <a
          href="/accounts"
          aria-current={isActive("/accounts") ? "page" : undefined}
          class="flex min-h-11 items-center gap-2 rounded-xl px-3 py-2 transition-colors hover:bg-zinc-800 hover:text-white {isActive(
            '/accounts',
          )
            ? 'bg-zinc-800 font-semibold text-white ring-1 ring-zinc-700'
            : 'text-zinc-300'}"
        >
          <Users class="h-4 w-4" /> Accounts
        </a>
      </nav>
    </div>
  </header>

  <main class="mx-auto max-w-6xl px-4 py-6 sm:px-6">
    {@render children()}
  </main>
</div>
