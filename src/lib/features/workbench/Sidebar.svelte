<script lang="ts">
  import { Input, Menu, MenuItem, MenuSeparator } from "#lib/components/ui/controls";
  import { Cookie, SlidersHorizontal, FolderOpen, Ellipsis } from "@lucide/svelte";
  import MethodBadge from "./MethodBadge.svelte";
  import { Button } from "#lib/components/ui/button";
  import Icon from "#lib/components/ui/Icon.svelte";
  import type { Collection, Folder, HttpRequest } from "#lib/types";
  import {
    wb,
    activeTab,
    requestLabel,
    statusTone,
    loadRequest,
    clearHistory,
    removeHistoryEntry,
    createCollection,
    addFolder,
    addRequestTo,
    deleteContainer,
    requestDeleteRequest,
    openContainerSettings,
    moveRequest,
    moveFolder,
    wouldCycle,
    setFolderDeprecated,
    openCookieManager,
    openRunner,
    type RequestLocation,
  } from "./state.svelte";

  let {
    onManageEnvironments,
    onTransfer,
  }: {
    onManageEnvironments: () => void;
    onTransfer: (format: "postman" | "openapi", collection?: Collection) => void;
  } = $props();

  type View = "collections" | "history";
  const actionRow =
    "grid grid-cols-[minmax(0,1fr)_auto] items-center rounded-md pr-1 transition-colors";
  const rowHighlight = "[&:hover]:bg-muted focus-within:bg-muted";
  let view = $state<View>("collections");
  let query = $state("");
  let searchInput: HTMLInputElement | null = $state(null);

  // ⌘K bumps wb.searchNonce; focus + select the search box in response.
  $effect(() => {
    if (wb.searchNonce > 0) {
      searchInput?.focus();
      searchInput?.select();
    }
  });

  // ── Drag & drop (move requests/folders around the tree) ──────────────────────
  interface Drag {
    kind: "request" | "folder";
    loc: RequestLocation; // request's container, or the folder's own location
    id: string;
  }
  let dragged = $state<Drag | null>(null);
  let dropTarget = $state<string | null>(null); // id of the node currently hovered
  // For a folder header: "before" = reorder as a sibling (insert above this folder
  // in its parent); "into" = nest inside this folder. Chosen by pointer position.
  let dropEdge = $state<"before" | "into">("into");

  /** May the current drag be dropped onto container `targetLoc`? (Blocks folder
   *  cycles; everything else is allowed.) */
  function canDrop(targetLoc: RequestLocation): boolean {
    if (!dragged) return false;
    if (dragged.kind === "folder") return !wouldCycle(dragged.loc, targetLoc);
    return true;
  }

  function canDrop2(d: Drag, targetLoc: RequestLocation): boolean {
    return d.kind !== "folder" || !wouldCycle(d.loc, targetLoc);
  }

  function parentOf(folderLoc: RequestLocation): RequestLocation {
    return {
      collectionId: folderLoc.collectionId,
      folderIds: folderLoc.folderIds.slice(0, -1),
    };
  }

  function onDragStart(e: DragEvent, d: Drag) {
    dragged = d;
    if (e.dataTransfer) {
      e.dataTransfer.effectAllowed = "move";
      e.dataTransfer.setData("text/plain", d.id); // required to start a drag in some browsers
    }
  }

  function onDragOver(e: DragEvent, targetLoc: RequestLocation, targetId: string) {
    if (!canDrop(targetLoc)) return; // not preventing default → shows "no drop"
    e.preventDefault();
    e.stopPropagation();
    if (e.dataTransfer) e.dataTransfer.dropEffect = "move";
    dropTarget = targetId;
    dropEdge = "into"; // only folder headers use "before"; reset for containers/requests
  }

  function dropInto(e: DragEvent, targetLoc: RequestLocation, targetId: string) {
    e.preventDefault();
    e.stopPropagation();
    const d = dragged;
    dragged = null;
    dropTarget = null;
    if (!d || !canDrop2(d, targetLoc)) return;
    if (d.kind === "request") moveRequest(d.loc, d.id, targetLoc);
    else moveFolder(d.loc, targetLoc);
    wb.expanded[targetId] = true;
  }

  function dropBeforeRequest(e: DragEvent, containerLoc: RequestLocation, beforeReqId: string) {
    e.preventDefault();
    e.stopPropagation();
    const d = dragged;
    dragged = null;
    dropTarget = null;
    if (!d || d.id === beforeReqId || !canDrop2(d, containerLoc)) return;
    if (d.kind === "request") moveRequest(d.loc, d.id, containerLoc, beforeReqId);
    else moveFolder(d.loc, containerLoc);
  }

  /** Dragover on a folder header: the top ~40% is a sibling-reorder zone (only for
   *  a dragged folder), the rest nests into the folder. */
  function onFolderDragOver(e: DragEvent, folderLoc: RequestLocation, folderId: string) {
    if (!dragged) return;
    const rect = (e.currentTarget as HTMLElement).getBoundingClientRect();
    const inTopZone = dragged.kind === "folder" && e.clientY - rect.top < rect.height * 0.4;
    const targetLoc = inTopZone ? parentOf(folderLoc) : folderLoc;
    if (!canDrop(targetLoc)) return; // not preventing default → shows "no drop"
    e.preventDefault();
    e.stopPropagation();
    if (e.dataTransfer) e.dataTransfer.dropEffect = "move";
    dropTarget = folderId;
    dropEdge = inTopZone ? "before" : "into";
  }

  function onFolderDrop(e: DragEvent, folderLoc: RequestLocation, folderId: string) {
    e.preventDefault();
    e.stopPropagation();
    const d = dragged;
    const edge = dropEdge;
    dragged = null;
    dropTarget = null;
    dropEdge = "into";
    if (!d) return;
    if (edge === "before" && d.kind === "folder") {
      moveFolder(d.loc, parentOf(folderLoc), folderId); // insert before this sibling
    } else if (canDrop2(d, folderLoc)) {
      if (d.kind === "request") moveRequest(d.loc, d.id, folderLoc);
      else moveFolder(d.loc, folderLoc);
      wb.expanded[folderId] = true;
    }
  }

  function endDrag() {
    dragged = null;
    dropTarget = null;
    dropEdge = "into";
  }

  const collectionLoc = (c: Collection): RequestLocation => ({ collectionId: c.id, folderIds: [] });
  const childLoc = (loc: RequestLocation, folderId: string): RequestLocation => ({
    collectionId: loc.collectionId,
    folderIds: [...loc.folderIds, folderId],
  });

  /** Total requests inside a node (recursive), for the count badge. */
  function countRequests(node: Collection | Folder): number {
    return node.requests.length + node.folders.reduce((n, f) => n + countRequests(f), 0);
  }

  // Flattened request list for search — searching a nested tree is clearer as a
  // flat result set than a pruned tree.
  interface Flat {
    req: HttpRequest;
    loc: RequestLocation;
    trail: string;
  }
  function flatten(cols: Collection[]): Flat[] {
    const out: Flat[] = [];
    const walk = (node: Collection | Folder, loc: RequestLocation, trail: string) => {
      for (const r of node.requests) out.push({ req: r, loc, trail });
      for (const f of node.folders) walk(f, childLoc(loc, f.id), `${trail} / ${f.name}`);
    };
    for (const c of cols) walk(c, collectionLoc(c), c.name);
    return out;
  }

  const q = $derived(query.trim().toLowerCase());
  const searchResults = $derived(
    q === ""
      ? []
      : flatten(wb.collections).filter(
          (f) => f.req.name.toLowerCase().includes(q) || f.req.url.toLowerCase().includes(q),
        ),
  );

  const filteredHistory = $derived(
    wb.history.filter(
      (h) => h.request.name.toLowerCase().includes(q) || h.request.url.toLowerCase().includes(q),
    ),
  );

  function toggle(id: string) {
    wb.expanded[id] = !wb.expanded[id];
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

  // Highlight the request open in the focused tab.
  const tab = $derived(activeTab());
  const isActive = (req: HttpRequest) => tab?.request.id === req.id;
</script>

<aside
  class="flex w-64 shrink-0 max-md:w-56 flex-col border-r border-line bg-sidebar text-sidebar-foreground"
>
  <!-- View switcher -->
  <div class="flex items-center gap-1 px-2 pt-2 pb-2">
    <div class="flex flex-1 items-center gap-0.5 rounded-md bg-muted p-0.5">
      <Button
        onclick={() => (view = "collections")}
        variant="ghost"
        size="sm"
        aria-pressed={view === "collections"}
        class="flex-1 px-2 text-xs text-muted-foreground max-md:px-1 aria-pressed:bg-background aria-pressed:text-foreground aria-pressed:shadow-xs"
      >
        <Icon name="layers" size={13} />
        Collections
      </Button>
      <Button
        onclick={() => (view = "history")}
        variant="ghost"
        size="sm"
        aria-pressed={view === "history"}
        class="flex-1 px-2 text-xs text-muted-foreground max-md:px-1 aria-pressed:bg-background aria-pressed:text-foreground aria-pressed:shadow-xs"
      >
        <Icon name="history" size={13} />
        History
      </Button>
    </div>
    {#if view === "collections"}
      <div class="relative">
        <Menu
          align="end"
          label="Add collection"
          title="Add collection"
          width="w-52"
          class="grid size-7 shrink-0 place-items-center rounded-md text-ink-muted transition-colors hover:bg-panel-2 hover:text-ink"
        >
          {#snippet trigger()}
            <Icon name="plus" size={16} />
          {/snippet}
          <MenuItem
            onSelect={() => {
              createCollection();
            }}
          >
            <Icon name="plus" size={14} /> New collection
          </MenuItem>
          <MenuItem
            onSelect={() => {
              onTransfer("postman");
            }}
          >
            <Icon name="upload" size={14} /> Import Postman…
          </MenuItem>
          <MenuItem
            onSelect={() => {
              onTransfer("openapi");
            }}
          >
            <Icon name="file" size={14} /> Import OpenAPI / Swagger…
          </MenuItem>
        </Menu>
      </div>
    {:else}
      <Button
        variant="ghost"
        size="icon-sm"
        onclick={clearHistory}
        disabled={wb.history.length === 0}
        class="shrink-0 text-ink-muted"
        title="Clear history"
        aria-label="Clear history"
      >
        <Icon name="trash" size={15} />
      </Button>
    {/if}
  </div>

  <div class="px-3 pb-2">
    <div class="relative">
      <span class="pointer-events-none absolute top-1/2 left-2 -translate-y-1/2 text-ink-faint">
        <Icon name="search" size={12} />
      </span>
      <Input
        bind:ref={searchInput}
        bind:value={query}
        type="search"
        aria-label={view === "collections" ? "Search requests" : "Search history"}
        placeholder={view === "collections" ? "Search requests" : "Search history"}
        class="block h-7 w-full rounded-md border border-border bg-background pr-2 pl-7 text-xs leading-5 font-normal text-ink placeholder:text-ink-faint focus:border-brand/60 focus:outline-none"
      />
    </div>
  </div>

  {#if view === "collections"}
    <nav class="min-h-0 flex-1 overflow-y-auto px-2 pb-3">
      {#if q !== ""}
        <!-- Search results (flat) -->
        {#each searchResults as r (r.req.id)}
          {@const lbl = requestLabel(r.req)}
          <Button
            variant="row"
            size="row"
            onclick={() => loadRequest(r.req, r.loc)}
            class={{ "bg-panel-2": isActive(r.req) }}
          >
            <MethodBadge method={lbl} />
            <span class="min-w-0 flex-1">
              <span
                class="block truncate text-13 {r.req.deprecated
                  ? 'text-ink-faint line-through'
                  : 'text-ink-muted'}"
              >
                {r.req.name}
              </span>
              <span class="block truncate text-10 text-ink-faint">{r.trail}</span>
            </span>
          </Button>
        {/each}
        {#if searchResults.length === 0}
          <p class="px-3 py-6 text-center text-xs text-ink-faint">No requests match “{query}”.</p>
        {/if}
      {:else}
        {#each wb.collections as collection (collection.id)}
          {@render container(collection, collectionLoc(collection), true)}
        {/each}
        {#if wb.collections.length === 0}
          <div class="flex flex-col items-center gap-3 py-8">
            <FolderOpen class="text-muted-foreground" size={22} />
            <Button variant="outline" size="sm" onclick={() => createCollection()}>New collection</Button>
          </div>
        {/if}
      {/if}
    </nav>
  {:else}
    <nav class="min-h-0 flex-1 overflow-y-auto px-2 pb-3">
      {#each filteredHistory as h (h.id)}
        {@const lbl = requestLabel(h.request)}
        <div class="{actionRow} {rowHighlight}">
          <Button variant="row" size="row" onclick={() => loadRequest(h.request)} class="pr-1 hover:bg-transparent">
            <MethodBadge method={lbl} />
            <span class="min-w-0 flex-1">
              <span class="block truncate text-13 text-ink-muted">
                {h.request.name || h.request.url}
              </span>
              <span class="mt-0.5 flex items-center gap-1.5 text-11 text-ink-faint">
                {#if h.ok}
                  <span class="font-semibold tabular-nums {statusTone(h.status ?? 0)}">{h.status}</span>
                {:else}
                  <span class="font-semibold text-danger">error</span>
                {/if}
                {#if h.ok}
                  <span class="tabular-nums">{h.timeMs} ms</span>
                {/if}
                <span class="ml-auto tabular-nums">{relTime(h.at)}</span>
              </span>
            </span>
          </Button>
          <Button
            variant="destructive"
            size="icon-xs"
            onclick={() => removeHistoryEntry(h.id)}
            aria-label="Remove from history"
            class="bg-transparent"
          >
            <Icon name="x" size={13} />
          </Button>
        </div>
      {/each}

      {#if wb.history.length === 0}
        <div class="flex flex-col items-center gap-2 px-3 py-10 text-center">
          <Icon name="history" size={22} class="text-ink-faint" />
          <p class="text-xs text-ink-faint">Sent requests will appear here. Nothing yet.</p>
        </div>
      {:else if filteredHistory.length === 0}
        <p class="px-3 py-6 text-center text-xs text-ink-faint">No history matches “{query}”.</p>
      {/if}
    </nav>
  {/if}
  <div class="mt-auto flex shrink-0 flex-col gap-0.5 border-t border-border p-2">
    <Button
      variant="ghost"
      size="sm"
      class="justify-start gap-2 text-muted-foreground hover:text-foreground"
      onclick={onManageEnvironments}
    >
      <SlidersHorizontal /> Environments
    </Button>
    <Button
      variant="ghost"
      size="sm"
      class="justify-start gap-2 text-muted-foreground hover:text-foreground"
      onclick={openCookieManager}
    >
      <Cookie /> Cookies
    </Button>
  </div>
</aside>

{#snippet container(node: Collection | Folder, loc: RequestLocation, isCollection: boolean)}
  {@const open = wb.expanded[node.id]}
  <!-- The whole node (header + its body) is a "drop into this container" zone, so
       a request can be dragged out of a folder onto the collection's area. Inner
       folders / request rows claim priority via stopPropagation. -->
  <!-- svelte-ignore a11y_no_static_element_interactions -->
  <div
    class="rounded-md"
    ondragover={(e) => onDragOver(e, loc, node.id)}
    ondrop={(e) => dropInto(e, loc, node.id)}
    ondragend={endDrag}
  >
    <!-- Drag-to-move is a pointer enhancement; the row's real actions (expand,
         open, ⋯ menu) are keyboard-accessible buttons inside. -->
    <!-- svelte-ignore a11y_no_static_element_interactions -->
    <div
      class="{actionRow} {dropTarget === node.id
        ? dropEdge === 'before'
          ? 'shadow-drop-indicator'
          : 'bg-brand/10 ring-1 ring-inset ring-brand/50'
        : rowHighlight + ' has-[[aria-haspopup=menu][aria-expanded=true]]:bg-muted'}"
      draggable={!isCollection}
      ondragstart={(e) => {
        if (!isCollection) onDragStart(e, { kind: "folder", loc, id: node.id });
      }}
      ondragover={isCollection ? undefined : (e) => onFolderDragOver(e, loc, node.id)}
      ondrop={isCollection ? undefined : (e) => onFolderDrop(e, loc, node.id)}
    >
      <Button
        variant="row"
        size="row"
        onclick={() => toggle(node.id)}
        aria-expanded={open}
        class="gap-1.5 px-1 py-2 font-normal text-ink-muted hover:bg-transparent"
      >
        <span class="text-ink-faint transition-transform duration-200" class:rotate-90={open}>
          <Icon name="chevron-right" size={14} />
        </span>
        {#if open}
          <FolderOpen size={15} class="shrink-0 text-ink-muted" />
        {:else}
          <Icon name="folder" size={15} class="shrink-0 text-ink-muted" />
        {/if}
        <span class="truncate text-13 {(node as Folder).deprecated ? 'text-ink-faint line-through' : ''}">
          {node.name}
        </span>
        {#if (node as Folder).deprecated}
          <span class="shrink-0 rounded bg-warn/15 px-1 text-9 font-medium tracking-wide text-warn uppercase"
            >dep</span
          >
        {/if}
        <span class="ml-auto rounded bg-muted px-1.5 text-11 font-medium tabular-nums text-muted-foreground"
          >{countRequests(node)}</span
        >
      </Button>
      <Menu
        align="end"
        label="Actions for {node.name}"
        width="w-44"
        class="grid size-6 place-items-center rounded-md text-ink-faint hover:bg-foreground/10 hover:text-ink"
      >
        {#snippet trigger()}
          <Ellipsis size={15} />
        {/snippet}
        <MenuItem onSelect={() => openRunner(loc)}>
          <Icon name="send" size={14} /> Run {isCollection ? "collection" : "folder"}
        </MenuItem>
        <MenuSeparator class="my-1 border-t border-line" />
        <MenuItem onSelect={() => addRequestTo(loc)}>
          <Icon name="plus" size={14} /> New request
        </MenuItem>
        <MenuItem
          onSelect={() => {
            addFolder(loc);
          }}
        >
          <Icon name="folder" size={14} /> New folder
        </MenuItem>
        <MenuItem onSelect={() => openContainerSettings(loc)}>
          <Icon name="settings" size={14} /> Rename
        </MenuItem>
        {#if isCollection}
          <MenuItem onSelect={() => onTransfer("postman", node as Collection)}>
            <Icon name="download" size={14} /> Export (Postman)
          </MenuItem>
          <MenuItem onSelect={() => onTransfer("openapi", node as Collection)}>
            <Icon name="file" size={14} /> Export (OpenAPI)
          </MenuItem>
        {:else}
          <MenuItem onSelect={() => setFolderDeprecated(loc, !(node as Folder).deprecated)}>
            <Icon name="alert-triangle" size={14} />
            {(node as Folder).deprecated ? "Clear deprecated" : "Mark deprecated"}
          </MenuItem>
        {/if}
        <MenuSeparator class="my-1 border-t border-line" />
        <MenuItem
          onSelect={() => deleteContainer(loc)}
          class="data-highlighted:bg-danger/15 data-highlighted:text-danger"
        >
          <Icon name="trash" size={14} /> Delete {isCollection ? "collection" : "folder"}
        </MenuItem>
      </Menu>
    </div>

    {#if open}
      <div class="ml-3 border-l border-line pl-1">
        {#each node.folders as f (f.id)}
          {@render container(f, childLoc(loc, f.id), false)}
        {/each}
        <ul class="space-y-0.5">
          {#each node.requests as req (req.id)}
            {@const lbl = requestLabel(req)}
            {@const active = isActive(req)}
            <li
              class="{actionRow} {dropTarget === req.id
                ? 'bg-brand/10 ring-1 ring-inset ring-brand/50'
                : active
                  ? 'bg-primary/10 ring-1 ring-primary/15 ring-inset'
                  : rowHighlight}"
              draggable="true"
              ondragstart={(e) => onDragStart(e, { kind: "request", loc, id: req.id })}
              ondragover={(e) => onDragOver(e, loc, req.id)}
              ondrop={(e) => dropBeforeRequest(e, loc, req.id)}
              ondragend={endDrag}
            >
              <Button
                variant="row"
                size="row"
                onclick={() => loadRequest(req, loc)}
                aria-current={active ? "page" : undefined}
                class="pr-1 hover:bg-transparent {active ? 'text-foreground' : 'text-muted-foreground'}"
              >
                <MethodBadge method={lbl} />
                <span class="truncate text-13 {req.deprecated ? 'text-ink-faint line-through' : ''}">
                  {req.name}
                </span>
                {#if req.deprecated}
                  <span
                    class="shrink-0 rounded bg-warn/15 px-1 text-9 font-medium tracking-wide text-warn uppercase"
                    >dep</span
                  >
                {/if}
              </Button>
              <Button
                variant="destructive"
                size="icon-xs"
                onclick={() => requestDeleteRequest(loc, req.id)}
                aria-label="Delete request"
                class="bg-transparent"
              >
                <Icon name="trash" size={12} />
              </Button>
            </li>
          {/each}
        </ul>
      </div>
    {/if}
  </div>
{/snippet}
