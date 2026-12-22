<script lang="ts">
  import { Command, Modal } from "#lib/components/ui/controls";
  import { browser } from "$app/env";
  import Icon from "#lib/components/ui/Icon.svelte";
  import { toast } from "#lib/components/ui/toasts.svelte";
  import type { ComponentProps } from "svelte";
  import { Button } from "#lib/components/ui/button";
  import { Kbd } from "#lib/components/ui/kbd";
  import { CornerDownLeft, Search, SearchX } from "@lucide/svelte";
  import MethodBadge from "./MethodBadge.svelte";
  import {
    filterPaletteItems,
    parseSearchPrefix,
    flattenRequests,
    type PaletteItem,
  } from "#lib/utils/search";
  import {
    addSseHeadersToActive,
    closeCommandPalette,
    createCollection,
    loadRequest,
    requestLabel,
    newRequest,
    newSseRequest,
    newWsRequest,
    openCookieManager,
    openRunner,
    paletteState,
    saveCurrentRequest,
    selectEnvironment,
    send,
    statusTone,
    switchWorkspace,
    toggleSidebar,
    wb,
  } from "./state.svelte";
  import { clearCookies } from "#lib/ipc";
  import { manualCheckForUpdates } from "./stores/updater.svelte";

  let {
    onOpenEnvEditor,
    onOpenWsManager,
    onOpenShare,
    onOpenShortcuts,
    onOpenPostmanImport,
    onOpenOpenApiImport,
  }: {
    onOpenEnvEditor?: () => void;
    onOpenWsManager?: () => void;
    onOpenShare?: () => void;
    onOpenShortcuts?: () => void;
    onOpenPostmanImport?: () => void;
    onOpenOpenApiImport?: () => void;
  } = $props();

  const isMac = browser && /Mac|iPhone|iPad/.test(navigator.platform || navigator.userAgent);
  const mod = isMac ? "⌘" : "Ctrl";

  let query = $state("");
  let selected = $state("");
  let searchInput: HTMLInputElement | null = $state(null);

  const filters = [
    { prefix: "", label: "All" },
    { prefix: ">", label: "Commands" },
    { prefix: "/", label: "Requests" },
    { prefix: "hist:", label: "History" },
    { prefix: "env:", label: "Environments" },
    { prefix: "ws:", label: "Workspaces" },
  ];
  const search = $derived(parseSearchPrefix(query));

  function setPrefix(prefix: string) {
    query = (prefix ? prefix + " " : "") + search.cleanQuery;
    searchInput?.focus();
  }

  function close() {
    closeCommandPalette();
    query = "";
  }

  function executeItem(item: PaletteItem) {
    close();
    void item.action();
  }

  /** Compact "time since" label — "now", "3m", "2h", "5d", else a date. */
  function relTime(at: number): string {
    const secs = Math.max(0, Math.round((Date.now() - at) / 1000));
    if (secs < 10) return "now";
    if (secs < 60) return `${secs}s`;
    const mins = Math.floor(secs / 60);
    if (mins < 60) return `${mins}m`;
    const hrs = Math.floor(mins / 60);
    if (hrs < 24) return `${hrs}h`;
    const days = Math.floor(hrs / 24);
    if (days < 7) return `${days}d`;
    return new Date(at).toLocaleDateString(undefined, { month: "short", day: "numeric" });
  }

  // Build the complete list of candidate items reactively
  const allItems = $derived.by<PaletteItem[]>(() => {
    const items: PaletteItem[] = [];

    // 1. Core Commands
    items.push(
      {
        id: "cmd-new-request",
        category: "commands",
        title: "New request",
        subtitle: "Open an HTTP request in a new tab",
        icon: "plus",
        shortcut: [mod, "N"],
        keywords: ["new", "tab", "create", "http"],
        action: () => newRequest(),
      },
      {
        id: "cmd-new-sse-request",
        category: "commands",
        title: "New event stream",
        subtitle: "Start a request with event stream headers",
        icon: "zap",
        keywords: ["sse", "stream", "streaming", "eventsource", "llm", "event-stream", "new"],
        action: () => newSseRequest(),
      },
      {
        id: "cmd-new-ws-request",
        category: "commands",
        title: "New WebSocket request",
        subtitle: "Connect to a ws:// or wss:// endpoint",
        icon: "globe",
        keywords: ["ws", "wss", "websocket", "socket", "realtime", "stream", "new"],
        action: () => newWsRequest(),
      },
      {
        id: "cmd-add-sse-headers",
        category: "commands",
        title: "Add SSE streaming headers",
        subtitle: "Add Accept: text/event-stream to active request",
        icon: "zap",
        keywords: ["sse", "stream", "header", "event-stream", "text/event-stream", "accept"],
        action: () => addSseHeadersToActive(),
      },
      {
        id: "cmd-manage-cookies",
        category: "commands",
        title: "Manage cookies",
        subtitle: "Inspect and edit cookies in this workspace",
        icon: "globe",
        keywords: ["cookie", "cookies", "jar", "session", "auth", "token", "manage"],
        action: () => openCookieManager(),
      },
      {
        id: "cmd-clear-workspace-cookies",
        category: "commands",
        title: "Clear all workspace cookies",
        subtitle: "Purge all stored cookies across all domains for the current workspace",
        icon: "trash",
        keywords: ["cookie", "cookies", "purge", "clear", "delete", "session", "reset"],
        action: async () => {
          await clearCookies();
          toast.success("Workspace cookie jar cleared");
        },
      },
      {
        id: "cmd-send-request",
        category: "commands",
        title: "Send current request",
        subtitle: "Execute active tab request via Rust HTTP engine",
        icon: "send",
        shortcut: [mod, "↵"],
        keywords: ["send", "run", "execute", "dispatch"],
        action: () => void send(),
      },
      {
        id: "cmd-save-request",
        category: "commands",
        title: "Save request",
        subtitle: "Save changes to the current collection",
        icon: "check",
        shortcut: [mod, "S"],
        keywords: ["save", "commit"],
        action: () => {
          saveCurrentRequest();
        },
      },
      {
        id: "cmd-new-collection",
        category: "commands",
        title: "New collection",
        subtitle: "Organize requests in a collection",
        icon: "folder",
        keywords: ["collection", "folder", "create"],
        action: () => createCollection(),
      },
      {
        id: "cmd-run-collection",
        category: "commands",
        title: "Run automated test suite",
        subtitle: "Launch collection runner to execute requests sequentially",
        icon: "send",
        keywords: ["runner", "test", "suite", "batch", "collection"],
        action: () => {
          if (wb.collections.length > 0) {
            openRunner({ collectionId: wb.collections[0].id, folderIds: [] });
          } else {
            toast.warn("No collections available to run");
          }
        },
      },
      {
        id: "cmd-import-openapi",
        category: "commands",
        title: "Import OpenAPI / Swagger",
        subtitle: "Import OpenAPI 3.0/3.1 or Swagger 2.0 (YAML/JSON)",
        icon: "file",
        keywords: ["openapi", "swagger", "import", "spec", "yaml", "json"],
        action: () => onOpenOpenApiImport?.(),
      },
      {
        id: "cmd-import-postman",
        category: "commands",
        title: "Import Postman collection",
        subtitle: "Import Postman v2.1 collections and tests",
        icon: "upload",
        keywords: ["postman", "import", "collection"],
        action: () => onOpenPostmanImport?.(),
      },
      {
        id: "cmd-manage-envs",
        category: "commands",
        title: "Manage environments",
        subtitle: "Configure environment variables and secrets",
        icon: "settings",
        keywords: ["environment", "variables", "secrets", "env"],
        action: () => onOpenEnvEditor?.(),
      },
      {
        id: "cmd-manage-workspaces",
        category: "commands",
        title: "Manage workspaces",
        subtitle: "Switch, create, or organize workspaces",
        icon: "layers",
        keywords: ["workspace", "switch"],
        action: () => onOpenWsManager?.(),
      },
      {
        id: "cmd-share-workspace",
        category: "commands",
        title: "Git Share & Collaborate",
        subtitle: "Sync collections across machines and teams via Git",
        icon: "git-branch",
        keywords: ["git", "share", "sync", "team", "push", "pull"],
        action: () => onOpenShare?.(),
      },
      {
        id: "cmd-toggle-sidebar",
        category: "commands",
        title: "Toggle sidebar",
        subtitle: "Show or hide the collections sidebar",
        icon: "panel-left",
        shortcut: [mod, "B"],
        keywords: ["sidebar", "hide", "show", "toggle"],
        action: () => toggleSidebar(),
      },
      {
        id: "cmd-shortcuts",
        category: "commands",
        title: "Keyboard shortcuts",
        subtitle: "View full keyboard reference cheat sheet",
        icon: "keyboard",
        shortcut: ["?"],
        keywords: ["help", "shortcuts", "keys", "hotkeys"],
        action: () => onOpenShortcuts?.(),
      },
      {
        id: "cmd-check-updates",
        category: "commands",
        title: "Check for updates",
        subtitle: "Check GitHub for new RestIO releases",
        icon: "download",
        keywords: ["update", "version", "upgrade", "check", "releases"],
        action: () => void manualCheckForUpdates(),
      },
    );

    // 2. All Collection Requests (Flattened)
    const flattened = flattenRequests(wb.collections);
    for (const f of flattened) {
      const lbl = requestLabel(f.req);
      items.push({
        id: `req-${f.req.id}`,
        category: "requests",
        title: f.req.name || f.req.url,
        subtitle: `${f.trail} · ${f.req.url || "(no url)"}`,
        method: lbl,
        badge: lbl,
        badgeTone: "method",
        keywords: [lbl, f.req.method, f.req.url, f.trail],
        action: () => loadRequest(f.req, f.loc),
      });
    }

    // 3. Request History
    for (const h of wb.history) {
      const lbl = requestLabel(h.request);
      items.push({
        id: `hist-${h.id}`,
        category: "history",
        title: h.request.name || h.request.url,
        subtitle: `${h.request.url} · ${h.ok ? `${h.status} OK` : "Error"} · ${h.timeMs}ms · ${relTime(h.at)}`,
        method: lbl,
        badge: h.ok ? String(h.status) : "ERR",
        badgeTone: "status",
        statusCode: h.status ?? undefined,
        keywords: [lbl, h.request.method, h.request.url, String(h.status)],
        action: () => loadRequest(h.request),
      });
    }

    // 4. Environments
    for (const env of wb.environments) {
      const isActive = env.id === wb.activeEnvId;
      items.push({
        id: `env-${env.id}`,
        category: "environments",
        title: env.name,
        subtitle: `${env.variables.length} variable${env.variables.length === 1 ? "" : "s"}${isActive ? " · Currently active" : ""}`,
        badge: isActive ? "Active" : undefined,
        badgeTone: "brand",
        icon: "settings",
        keywords: ["env", "environment", env.name],
        action: () => {
          selectEnvironment(env.id);
          toast.info(`Switched environment to ${env.name}`);
        },
      });
    }
    // "No environment" option
    items.push({
      id: "env-none",
      category: "environments",
      title: "No environment",
      subtitle: "Clear active environment variables",
      badge: wb.activeEnvId === null ? "Active" : undefined,
      badgeTone: "neutral",
      icon: "settings",
      keywords: ["env", "none", "clear"],
      action: () => {
        selectEnvironment(null);
        toast.info("Cleared active environment");
      },
    });

    // 5. Workspaces
    for (const ws of wb.workspaces) {
      const isActive = ws.id === wb.activeWorkspaceId;
      items.push({
        id: `ws-${ws.id}`,
        category: "workspaces",
        title: ws.name,
        subtitle: isActive ? "Currently active workspace" : "Switch active workspace",
        badge: isActive ? "Active" : undefined,
        badgeTone: "brand",
        icon: "layers",
        keywords: ["workspace", "ws", ws.name],
        action: () => {
          switchWorkspace(ws.id);
          toast.info(`Switched to workspace: ${ws.name}`);
        },
      });
    }

    return items;
  });

  const filteredItems = $derived(filterPaletteItems(allItems, query));

  $effect(() => {
    selected = filteredItems[0]?.id ?? "";
  });
</script>

{#if paletteState.open}
  <Modal
    onclose={close}
    top
    label="Command palette"
    class="flex max-h-[78vh] max-w-[640px] flex-col rounded-2xl border-input bg-popover text-popover-foreground"
  >
    <Command.Root
      bind:value={selected}
      shouldFilter={false}
      loop
      vimBindings={false}
      label="Search requests and commands"
      class="flex min-h-0 flex-col"
    >
      <div class="flex h-14 shrink-0 items-center gap-3 px-4">
        <Search size={19} class="shrink-0 text-muted-foreground" />
        <Command.Input
          bind:ref={searchInput}
          bind:value={query}
          aria-label="Search requests and commands"
          autocomplete="off"
          spellcheck="false"
          placeholder="Search requests, commands, history…"
          class="min-w-0 flex-1 bg-transparent text-base placeholder:text-ink-faint"
        />
        {#if query}
          <Button
            size="icon-xs"
            variant="ghost"
            aria-label="Clear search"
            onclick={() => {
              query = "";
              searchInput?.focus();
            }}
          >
            <Icon name="x" />
          </Button>
        {/if}
        <Button
          variant="ghost"
          size="compact"
          class="rounded hover:text-foreground"
          aria-label="Close command palette"
          onclick={close}
        >
          <Kbd class="border border-border px-1.5">Esc</Kbd>
        </Button>
      </div>
      <div class="flex shrink-0 gap-1 overflow-x-auto border-b border-border px-3 pb-3">
        {#each filters as filter (filter.prefix)}
          {@const active = parseSearchPrefix(filter.prefix).categoryFilter === search.categoryFilter}
          <Button
            size="sm"
            variant="ghost"
            aria-pressed={active}
            title={filter.prefix
              ? `Filter by ${filter.label.toLowerCase()} (${filter.prefix})`
              : "Search all categories"}
            onclick={() => setPrefix(active ? "" : filter.prefix)}
            class="px-2 text-xs text-muted-foreground aria-pressed:bg-primary/10 aria-pressed:text-primary"
          >
            {filter.label}
          </Button>
        {/each}
      </div>
      <Command.List aria-label="Search results" class="min-h-0 overflow-y-auto scroll-py-2">
        <Command.Viewport class="space-y-1 p-2 empty:p-0">
          {#each filteredItems as item (item.id)}
            <Command.Item
              value={item.id}
              onSelect={() => executeItem(item)}
              class="flex cursor-pointer items-center gap-3 rounded-lg px-3 py-2 text-left aria-selected:bg-muted"
            >
              {#if item.method}
                <MethodBadge method={item.method} />
              {:else}
                <span
                  class="grid size-8 shrink-0 place-items-center rounded-lg border border-border bg-background text-muted-foreground"
                >
                  <Icon name={(item.icon ?? "code") as ComponentProps<typeof Icon>["name"]} size={16} />
                </span>
              {/if}
              <div class="min-w-0 flex-1">
                <div class="flex items-center gap-2 text-13 font-medium">
                  <span class="truncate">{item.title}</span>
                  {#if item.badgeTone === "brand"}
                    <span class="text-xs text-primary">{item.badge}</span>
                  {:else if item.badgeTone === "status"}
                    <span class="font-mono text-xs {statusTone(item.statusCode ?? 0)}">{item.badge}</span>
                  {/if}
                </div>
                {#if item.subtitle}
                  <p class="truncate text-xs text-muted-foreground">{item.subtitle}</p>
                {/if}
              </div>
              {#if item.shortcut?.length}
                <span class="flex gap-1">
                  {#each item.shortcut as key (key)}
                    <Kbd class="border border-border bg-background">{key}</Kbd>
                  {/each}
                </span>
              {:else if item.id === selected}
                <CornerDownLeft size={15} class="text-primary" />
              {:else}
                <span class="hidden text-11 text-ink-faint capitalize sm:inline">{item.category}</span>
              {/if}
            </Command.Item>
          {/each}
        </Command.Viewport>
      </Command.List>
      {#if filteredItems.length === 0}
        <div class="flex min-h-0 flex-col items-center gap-3 overflow-auto p-8 text-center">
          <SearchX size={24} class="text-muted-foreground" />
          <p class="text-sm font-medium">No matching results</p>
          <Button
            size="sm"
            variant="outline"
            onclick={() => {
              query = "";
              searchInput?.focus();
            }}
          >
            Clear search
          </Button>
        </div>
      {/if}
      <div
        class="flex h-10 shrink-0 items-center gap-4 border-t border-border bg-card px-4 text-xs text-muted-foreground"
      >
        <span class="flex items-center gap-1"><Kbd>↑</Kbd><Kbd>↓</Kbd> Navigate</span>
        <span class="flex items-center gap-1"><Kbd>↵</Kbd> Select</span>
        <span class="ml-auto tabular-nums" role="status">
          {filteredItems.length} result{filteredItems.length === 1 ? "" : "s"}
        </span>
      </div>
    </Command.Root>
  </Modal>
{/if}
