<script lang="ts">
  import { Menu, MenuItem, MenuSeparator, Splitter } from "#lib/components/ui/controls";
  import type { Collection } from "#lib/types";
  import { Columns2, Rows2 } from "@lucide/svelte";
  import { clampSplit, splitBounds } from "./workbenchLayout";
  import { Button } from "#lib/components/ui/button";
  import { Badge } from "#lib/components/ui/badge";
  import { Separator } from "#lib/components/ui/separator";
  import { Kbd } from "#lib/components/ui/kbd";
  import { onMount, tick } from "svelte";
  import { browser } from "$app/env";
  import Icon from "#lib/components/ui/Icon.svelte";
  import ThemeToggle from "#lib/components/ui/ThemeToggle.svelte";
  import Toaster from "#lib/components/ui/Toaster.svelte";
  import Sidebar from "./Sidebar.svelte";
  import RequestPanel from "./RequestPanel.svelte";
  import ResponsePanel from "./ResponsePanel.svelte";
  import TabStrip from "./TabStrip.svelte";
  import ConfirmDialog from "./ConfirmDialog.svelte";
  import ScriptReview from "./ScriptReview.svelte";
  import { scriptTrust } from "./stores/scriptTrust.svelte";
  import {
    wb,
    runnerState,
    paletteState,
    cookieManagerState,
    openCommandPalette,
    closeCommandPalette,
    activeTab,
    requestCloseTab,
    hasUnsavedTabs,
    initWorkbench,
    activeEnvName,
    selectEnvironment,
    reloadCollections,
    activeWorkspaceName,
    switchWorkspace,
    refreshMembers,
    send,
    cancel,
    saveCurrentRequest,
    newRequest,
    toggleSidebar,
    requestSearchFocus,
    statusTone,
  } from "./state.svelte";
  import { initUpdater, updater, openReleasePage } from "./stores/updater.svelte";
  import { humanBytes, humanMs } from "#lib/utils/format";

  onMount(async () => {
    try {
      preferColumns = localStorage.getItem("restio.layout") !== "rows";
      for (const key of ["rows", "columns"] as const) {
        const value = Number(localStorage.getItem(splitKeys[key]));
        if (value >= 15 && value <= 85) positions[key] = value;
      }
    } catch {
      // Use the in-memory layout if storage is unavailable.
    }

    // Let the UI paint the initial frame first before initiating IPC calls
    await tick();

    try {
      await initWorkbench();
      // Defer non-critical network checks (e.g. updater) after initial paint and disk IPC
      if (browser) {
        setTimeout(() => {
          void initUpdater();
        }, 1200);
      }
    } catch (err) {
      console.error("Failed to initialize workbench:", err);
    }
  });

  const isMac = browser && /Mac|iPhone|iPad/.test(navigator.platform || navigator.userAgent);
  const mod = isMac ? "⌘" : "Ctrl";

  // The focused tab — drives the status bar (its response / send state).
  const tab = $derived(activeTab());

  let envOpen = $state(false);
  let editorOpen = $state(false);
  let shareOpen = $state(false);
  let wsOpen = $state(false);
  let wsManagerOpen = $state(false);
  let shortcutsOpen = $state(false);

  let postmanOpen = $state(false);
  let openApiOpen = $state(false);
  let exportCollection = $state<Collection | null>(null);

  function showTransfer(format: "postman" | "openapi", collection: Collection | null = null) {
    exportCollection = collection;
    postmanOpen = format === "postman";
    openApiOpen = format === "openapi";
  }

  let mainWidth = $state(0);
  let preferColumns = $state(true);
  const canSplit = $derived(mainWidth >= 1000);
  const columns = $derived(canSplit && preferColumns);
  const layout = $derived(columns ? "columns" : "rows");
  const splitKeys = { rows: "ag_workbench_split_percent", columns: "restio.columns.percent" };
  const positions = $state({ rows: 50, columns: 50 });
  const bounds = $derived(splitBounds(columns, mainWidth));
  const splitPercent = $derived(clampSplit(positions[layout], bounds));
  let splitContainer = $state<HTMLElement | undefined>();
  let isDraggingSplit = $state(false);

  function toggleLayout() {
    preferColumns = !preferColumns;
    try {
      localStorage.setItem("restio.layout", preferColumns ? "columns" : "rows");
    } catch {
      // The preference still applies for this session.
    }
  }

  function updateSplit(pct: number) {
    positions[layout] = clampSplit(pct, bounds);
    if (isDraggingSplit) return;
    try {
      localStorage.setItem(splitKeys[layout], String(positions[layout]));
    } catch {
      // The divider still works without persistent storage.
    }
  }

  function resetSplit() {
    updateSplit(50);
  }

  function onSplitterPointerDown(e: PointerEvent) {
    if (!splitContainer || e.button !== 0) return;
    e.preventDefault();
    isDraggingSplit = true;
    const container = splitContainer;

    const onPointerMove = (ev: PointerEvent) => {
      const rect = container.getBoundingClientRect();
      const length = columns ? rect.width : rect.height;
      const offset = columns ? ev.clientX - rect.left : ev.clientY - rect.top;
      if (length > 0) updateSplit((offset / length) * 100);
    };

    const onPointerUp = () => {
      isDraggingSplit = false;
      updateSplit(splitPercent);
      window.removeEventListener("pointermove", onPointerMove);
      window.removeEventListener("pointerup", onPointerUp);
      window.removeEventListener("pointercancel", onPointerUp);
    };

    window.addEventListener("pointermove", onPointerMove);
    window.addEventListener("pointerup", onPointerUp);
    window.addEventListener("pointercancel", onPointerUp);
  }

  function onSplitterKeydown(e: KeyboardEvent) {
    if (e.key === (columns ? "ArrowLeft" : "ArrowUp")) {
      e.preventDefault();
      updateSplit(splitPercent - 2);
    } else if (e.key === (columns ? "ArrowRight" : "ArrowDown")) {
      e.preventDefault();
      updateSplit(splitPercent + 2);
    } else if (e.key === "Home") {
      e.preventDefault();
      updateSplit(15);
    } else if (e.key === "End") {
      e.preventDefault();
      updateSplit(85);
    } else if (e.key === "Enter") {
      e.preventDefault();
      resetSplit();
    }
  }

  const anyModalOpen = $derived(
    postmanOpen ||
      openApiOpen ||
      cookieManagerState.open ||
      envOpen ||
      editorOpen ||
      shareOpen ||
      wsManagerOpen ||
      wsOpen ||
      shortcutsOpen ||
      runnerState.open ||
      paletteState.open,
  );

  function chooseEnv(id: string | null) {
    selectEnvironment(id);
    envOpen = false;
  }

  function manageEnvironments() {
    envOpen = false;
    editorOpen = true;
  }

  function chooseWorkspace(id: string) {
    switchWorkspace(id);
    wsOpen = false;
  }

  function manageWorkspaces() {
    wsOpen = false;
    wsManagerOpen = true;
  }

  function closeMenus() {
    envOpen = false;
    wsOpen = false;
  }

  function isTyping(e: KeyboardEvent): boolean {
    const el = e.target;
    return (
      el instanceof HTMLElement &&
      (el.tagName === "INPUT" || el.tagName === "TEXTAREA" || el.isContentEditable)
    );
  }

  // Global keyboard shortcuts. Modifier combos work everywhere (including inside
  // inputs) so ⌘↵/⌘S fire while editing; bare keys only when not typing. Each
  // dialog owns its own Escape, so we skip editor combos while one is open.
  function onWindowKey(e: KeyboardEvent) {
    if (scriptTrust.review) return;
    const isMod = e.metaKey || e.ctrlKey;

    if (isMod && !e.altKey && (!anyModalOpen || paletteState.open)) {
      if (e.key.toLowerCase() === "k") {
        e.preventDefault();
        if (paletteState.open) closeCommandPalette();
        else openCommandPalette();
        return;
      }
    }

    if (isMod && !e.altKey && !anyModalOpen) {
      switch (e.key.toLowerCase()) {
        case "enter":
          e.preventDefault();
          void send();
          return;
        case "s":
          e.preventDefault();
          saveCurrentRequest();
          return;
        case "b":
          e.preventDefault();
          toggleSidebar();
          return;
        case "n":
          e.preventDefault();
          newRequest();
          return;
        case "w":
          e.preventDefault();
          if (wb.activeTabId) requestCloseTab(wb.activeTabId);
          return;
      }
    }

    if (e.key === "Escape") {
      if (paletteState.open) closeCommandPalette();
      else if (shortcutsOpen) shortcutsOpen = false;
      else if (!anyModalOpen && tab?.sending) void cancel();
      closeMenus();
      return;
    }

    if (e.key === "?" && !isMod && !isTyping(e) && (!anyModalOpen || shortcutsOpen)) {
      e.preventDefault();
      shortcutsOpen = !shortcutsOpen;
    }
  }

  // After a Git clone/pull, refresh both the collections and the member list
  // (new commits may bring new contributors).
  async function afterSync() {
    await reloadCollections();
    await refreshMembers();
  }

  // Avatar tints, cycled by member index.
  const tones = [
    "bg-emerald-500/80",
    "bg-sky-500/80",
    "bg-violet-500/80",
    "bg-amber-500/80",
    "bg-rose-500/80",
  ];
  const initials = (name: string) => {
    const parts = name.trim().split(/\s+/).filter(Boolean);
    return parts.length ? (parts[0][0] + (parts[1]?.[0] ?? "")).toUpperCase() : "?";
  };
</script>

<svelte:window onkeydown={onWindowKey} />

<div class="flex h-dvh flex-col overflow-hidden text-ink">
  <!-- Top bar -->
  <header
    class="relative z-30 flex h-12 shrink-0 items-center gap-1.5 border-b border-line bg-panel px-2 lg:gap-3 lg:px-3 backdrop-blur"
  >
    <Button
      onclick={toggleSidebar}
      aria-label={wb.sidebarCollapsed ? "Show sidebar" : "Hide sidebar"}
      aria-pressed={wb.sidebarCollapsed}
      title="Toggle sidebar ({mod}B)"
      variant="ghost"
      size="icon-sm"
      class={wb.sidebarCollapsed ? "text-foreground" : "text-muted-foreground"}
    >
      <Icon name="panel-left" size={16} />
    </Button>

    <div class="flex items-center gap-2">
      <img
        src="/icon.png"
        alt="RestIO"
        class="size-7 select-none object-contain drop-shadow-sm"
        width="28"
        height="28"
      />
      <span class="hidden text-sm font-semibold tracking-tight sm:inline">RestIO</span>
      {#if updater.updateAvailable && updater.latestVersion}
        <Button
          variant="ghost"
          size="compact"
          onclick={openReleasePage}
          aria-label="Open release notes for v{updater.latestVersion}"
          title="New version v{updater.latestVersion} available! Click to view release."
          class="flex items-center gap-1.5 rounded-full bg-brand/15 px-2 py-0.5 font-medium text-10 text-brand transition-colors hover:bg-brand/25"
        >
          <span class="size-1.5 animate-pulse rounded-full bg-brand"></span>
          <span class="whitespace-nowrap"
            ><span class="hidden lg:inline">v{updater.latestVersion} available</span><span class="lg:hidden"
              >Update</span
            ></span
          >
        </Button>
      {:else}
        <Badge
          variant="outline"
          class="hidden rounded-md px-1.5 font-mono text-[10px] text-muted-foreground lg:inline-flex"
        >
          v{updater.currentVersion}
        </Badge>
      {/if}
    </div>

    <Separator orientation="vertical" class="mx-1 hidden h-5 data-vertical:self-center sm:block" />

    <!-- Workspace switcher -->
    <div class="relative">
      <Menu
        bind:open={wsOpen}
        width="w-56"
        class="flex items-center gap-1.5 rounded-md px-2 py-1 text-sm text-ink-muted transition-colors hover:bg-panel-2 hover:text-ink"
      >
        {#snippet trigger()}
          <Icon name="layers" size={14} />
          <span class="max-w-[15vw] truncate" title={activeWorkspaceName()}>{activeWorkspaceName()}</span>
          <Icon name="chevron-down" size={13} class="text-ink-faint" />
        {/snippet}
        {#each wb.workspaces as ws (ws.id)}
          <MenuItem
            onSelect={() => {
              chooseWorkspace(ws.id);
            }}
          >
            <Icon name="layers" size={13} class="text-ink-faint" />
            <span class="min-w-0 flex-1 truncate text-ink">{ws.name}</span>
            {#if ws.id === wb.activeWorkspaceId}
              <span class="text-brand"><Icon name="check" size={14} /></span>
            {/if}
          </MenuItem>
        {/each}
        <MenuSeparator class="my-1 border-t border-line" />
        <MenuItem
          onSelect={() => {
            manageWorkspaces();
          }}
        >
          <Icon name="settings" size={14} />
          Manage workspaces…
        </MenuItem>
      </Menu>
    </div>

    <!-- Global Command Palette / Search Trigger -->
    <Button
      type="button"
      onclick={openCommandPalette}
      aria-label="Search requests and commands"
      variant="outline"
      class="mx-auto justify-between text-xs text-muted-foreground md:w-[28vw] md:max-w-sm"
      title="Global Search & Commands ({mod}K)"
    >
      <span class="flex items-center gap-2">
        <Icon name="search" size={13} class="text-ink-faint" />
        <span class="hidden md:inline">Search or jump to…</span>
      </span>
      <Kbd class="hidden border border-border px-1.5 lg:inline-flex">{mod} K</Kbd>
    </Button>

    <!-- Environment selector -->
    <div class="relative">
      <Menu
        align="end"
        bind:open={envOpen}
        width="w-56"
        class="flex items-center gap-1.5 rounded-md border border-line bg-panel-2/60 px-2.5 py-1 text-sm transition-colors hover:border-line-strong"
      >
        {#snippet trigger()}
          <span
            class="size-2 rounded-full"
            class:bg-brand={wb.activeEnvId !== null}
            class:bg-line-strong={wb.activeEnvId === null}
          ></span>
          <span class="max-w-[16vw] truncate text-ink" title={activeEnvName()}>{activeEnvName()}</span>
          <Icon name="chevron-down" size={13} class="text-ink-faint" />
        {/snippet}
        {#each wb.environments as env (env.id)}
          <MenuItem
            onSelect={() => {
              chooseEnv(env.id);
            }}
          >
            <span class="size-2 shrink-0 rounded-full bg-brand"></span>
            <span class="min-w-0 flex-1 truncate text-ink">{env.name}</span>
            {#if env.id === wb.activeEnvId}
              <span class="text-brand"><Icon name="check" size={14} /></span>
            {/if}
          </MenuItem>
        {/each}
        <MenuItem
          onSelect={() => {
            chooseEnv(null);
          }}
        >
          <span class="size-2 shrink-0 rounded-full bg-line-strong"></span>
          <span class="min-w-0 flex-1 truncate">No environment</span>
          {#if wb.activeEnvId === null}
            <span class="text-brand"><Icon name="check" size={14} /></span>
          {/if}
        </MenuItem>
        <MenuSeparator class="my-1 border-t border-line" />
        <MenuItem
          onSelect={() => {
            manageEnvironments();
          }}
        >
          <Icon name="settings" size={14} />
          Manage environments…
        </MenuItem>
      </Menu>
    </div>

    <ThemeToggle />

    <!-- Workspace members (Git contributors) -->
    <div class="flex items-center">
      {#if wb.members.length > 0}
        <div class="hidden -space-x-2 xl:flex">
          {#each wb.members.slice(0, 4) as m, i (m.email + m.name)}
            <span
              class="grid size-7 place-items-center rounded-full border-2 border-panel text-10 font-bold text-white {tones[
                i % tones.length
              ]}"
              title={`${m.name}${m.email ? ` <${m.email}>` : ""} · ${m.commits} ${m.commits === 1 ? "commit" : "commits"}`}
            >
              {initials(m.name)}
            </span>
          {/each}
          {#if wb.members.length > 4}
            <span
              class="grid size-7 place-items-center rounded-full border-2 border-panel bg-panel-2 text-10 font-bold text-ink-muted"
              title={`${wb.members.length - 4} more`}
            >
              +{wb.members.length - 4}
            </span>
          {/if}
        </div>
      {/if}
      <Button
        onclick={() => (shareOpen = true)}
        aria-label="Share workspace"
        title="Share workspace"
        variant="secondary"
        size="sm"
        class="xl:ml-2"
      >
        <Icon name="users" size={14} />
        <span class="hidden lg:inline">Share</span>
      </Button>
    </div>
  </header>

  <!-- Body -->
  <div class="flex min-h-0 flex-1">
    {#if !wb.sidebarCollapsed}
      <Sidebar onManageEnvironments={manageEnvironments} onTransfer={showTransfer} />
    {/if}

    <main bind:clientWidth={mainWidth} class="flex min-h-0 w-full min-w-0 flex-1 flex-col overflow-hidden">
      <div class="flex h-10 shrink-0 items-center gap-1 border-b border-border bg-card pr-2">
        <TabStrip />
        {#if canSplit && tab?.kind === "request"}
          <Separator orientation="vertical" class="mx-1 h-4 data-vertical:self-center" />
          <Button
            variant="ghost"
            size="icon-sm"
            class="text-muted-foreground hover:text-foreground"
            onclick={toggleLayout}
            aria-label={columns ? "Stack request and response" : "Show request and response side by side"}
            title={columns ? "Stack request and response" : "Show request and response side by side"}
          >
            {#if columns}<Rows2 />{:else}<Columns2 />{/if}
          </Button>
        {/if}
      </div>
      {#if !tab}
        <div class="flex min-h-0 flex-1 flex-col overflow-y-auto p-6">
          <div class="m-auto w-full max-w-sm">
            <h2 class="mb-4 text-lg font-semibold tracking-tight">Start a request</h2>
            <div class="divide-y divide-line overflow-hidden rounded-xl border border-line bg-panel">
              {#each [{ label: "New request", icon: "plus", action: newRequest, key: mod + "N" }, { label: "Search requests and commands", icon: "search", action: openCommandPalette, key: mod + "K" }, { label: "Keyboard shortcuts", icon: "keyboard", action: () => (shortcutsOpen = true), key: "?" }] as const as item (item.label)}
                <Button
                  variant="row"
                  size="row"
                  onclick={item.action}
                  class="flex w-full items-center gap-3 px-4 py-3 text-left text-sm transition-colors hover:bg-panel-2 focus-visible:-outline-offset-2"
                >
                  <Icon name={item.icon} size={16} class="shrink-0 text-brand" />
                  {item.label}
                  <Kbd class="ml-auto">{item.key}</Kbd>
                </Button>
              {/each}
            </div>
          </div>
        </div>
      {:else if tab.kind === "container"}
        {#await import("./ContainerEditor.svelte") then { default: ContainerEditor }}
          <ContainerEditor />
        {/await}
      {:else}
        <div
          bind:this={splitContainer}
          class="relative flex min-h-0 flex-1 overflow-hidden"
          class:flex-col={!columns}
        >
          <div style="flex: 0 0 {splitPercent}%;" class="flex min-h-0 min-w-0 flex-col overflow-hidden">
            <RequestPanel />
          </div>

          <!-- Draggable splitter divider -->
          <Splitter
            {columns}
            title="Drag to resize · Double-click to center"
            aria-label="Resize request and response panels"
            aria-valuenow={Math.round(splitPercent)}
            aria-valuemin={bounds.min}
            aria-valuemax={bounds.max}
            onpointerdown={onSplitterPointerDown}
            ondblclick={resetSplit}
            onkeydown={onSplitterKeydown}
          />

          <div style="flex: 1 1 0%;" class="flex min-h-0 min-w-0 flex-col overflow-hidden">
            <ResponsePanel />
          </div>
        </div>
      {/if}
    </main>
  </div>

  <!-- Status bar — reflects real request state -->
  <footer
    class="flex h-7 shrink-0 items-center gap-3 overflow-hidden border-t border-line bg-panel px-3 text-xs text-ink-muted whitespace-nowrap backdrop-blur"
  >
    {#if tab?.kind === "request" && (tab.request.protocol === "websocket" || tab.request.url
          .trim()
          .startsWith("ws://") || tab.request.url.trim().startsWith("wss://"))}
      {#if tab.wsState === "connected"}
        <span class="flex items-center gap-1.5 font-medium text-emerald-400">
          <span class="size-1.5 rounded-full bg-emerald-400"></span>
          Connected
        </span>
        <span class="tabular-nums">
          ↓ {tab.wsMessages.filter((m) => m.direction === "in").length} / ↑ {tab.wsMessages.filter(
            (m) => m.direction === "out",
          ).length} msgs
        </span>
      {:else if tab.wsState === "connecting"}
        <span class="flex items-center gap-1.5 font-medium text-amber-400">
          <span class="size-1.5 animate-pulse rounded-full bg-amber-400"></span>
          Connecting…
        </span>
      {:else if tab.error}
        <span class="flex items-center gap-1.5 text-danger" title={tab.error}>
          <span class="size-1.5 rounded-full bg-danger"></span>
          Connection failed
        </span>
      {:else}
        <span class="flex items-center gap-1.5">
          <span class="size-1.5 rounded-full bg-zinc-500"></span>
          Disconnected
        </span>
      {/if}
    {:else if tab?.sending}
      <span class="flex items-center gap-1.5 text-warn">
        <span class="size-1.5 animate-pulse rounded-full bg-warn"></span>
        Sending…
      </span>
    {:else if tab && tab.error}
      <span class="flex items-center gap-1.5 text-danger" title={tab.error}>
        <span class="size-1.5 rounded-full bg-danger"></span>
        Request failed
      </span>
    {:else if tab && tab.response}
      <span class="flex items-center gap-1.5 font-medium {statusTone(tab.response.status)}">
        <span class="size-1.5 rounded-full bg-current"></span>
        {tab.response.status}
        {tab.response.statusText}
      </span>
      <span class="flex items-center gap-1 tabular-nums">
        <Icon name="clock" size={12} />
        {humanMs(tab.response.timeMs)}
      </span>
      <span class="tabular-nums">{humanBytes(tab.response.sizeBytes)}</span>
    {:else}
      <span class="flex items-center gap-1.5">
        <span class="size-1.5 rounded-full bg-brand"></span>
        Ready
      </span>
    {/if}

    <span class="hidden min-w-0 items-center gap-1 md:flex">
      <Icon name="globe" size={12} />
      <span class="truncate">{activeEnvName()}</span>
    </span>

    <span class="ml-auto flex shrink-0 items-center gap-3">
      <span class="tabular-nums">
        {wb.history.length}
        {wb.history.length === 1 ? "request" : "requests"}
      </span>
      <Button
        variant="ghost"
        size="compact"
        onclick={() => (shortcutsOpen = true)}
        title="Keyboard shortcuts (?)"
        aria-label="Keyboard shortcuts"
        class="flex items-center gap-1 rounded px-1 transition-colors hover:text-ink"
      >
        <Icon name="keyboard" size={12} />
        Shortcuts
      </Button>
    </span>
  </footer>
</div>

{#if editorOpen}
  {#await import("./EnvironmentEditor.svelte") then { default: EnvironmentEditor }}
    <EnvironmentEditor bind:open={editorOpen} />
  {/await}
{/if}

{#if wsManagerOpen}
  {#await import("./WorkspaceManager.svelte") then { default: WorkspaceManager }}
    <WorkspaceManager bind:open={wsManagerOpen} />
  {/await}
{/if}

{#if shareOpen}
  {#await import("#lib/features/sharing/ShareDialog.svelte") then { default: ShareDialog }}
    <ShareDialog bind:open={shareOpen} onSynced={afterSync} />
  {/await}
{/if}

{#if shortcutsOpen}
  {#await import("./ShortcutsOverlay.svelte") then { default: ShortcutsOverlay }}
    <ShortcutsOverlay bind:open={shortcutsOpen} />
  {/await}
{/if}

{#if runnerState.open}
  {#await import("./CollectionRunnerDialog.svelte") then { default: CollectionRunnerDialog }}
    <CollectionRunnerDialog />
  {/await}
{/if}

{#if cookieManagerState.open}
  {#await import("./CookieManagerModal.svelte") then { default: CookieManagerModal }}
    <CookieManagerModal bind:open={cookieManagerState.open} />
  {/await}
{/if}

{#if paletteState.open}
  {#await import("./CommandPalette.svelte") then { default: CommandPalette }}
    <CommandPalette
      onOpenPostmanImport={() => showTransfer("postman")}
      onOpenOpenApiImport={() => showTransfer("openapi")}
      onOpenEnvEditor={() => (editorOpen = true)}
      onOpenWsManager={() => (wsManagerOpen = true)}
      onOpenShare={() => (shareOpen = true)}
      onOpenShortcuts={() => (shortcutsOpen = true)}
    />
  {/await}
{/if}
{#if isDraggingSplit}
  <div
    class="fixed inset-0 z-overlay select-none {columns ? 'cursor-col-resize' : 'cursor-row-resize'}"
  ></div>
{/if}

{#if postmanOpen}
  {#await import("./PostmanDialog.svelte") then { default: PostmanDialog }}
    <PostmanDialog
      bind:open={postmanOpen}
      mode={exportCollection ? "export" : "import"}
      collection={exportCollection}
    />
  {/await}
{:else if openApiOpen}
  {#await import("./OpenApiDialog.svelte") then { default: OpenApiDialog }}
    <OpenApiDialog
      bind:open={openApiOpen}
      mode={exportCollection ? "export" : "import"}
      collection={exportCollection}
    />
  {/await}
{/if}

<ConfirmDialog />
<ScriptReview />
<Toaster />
