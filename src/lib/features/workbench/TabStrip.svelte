<script lang="ts">
  import { ContextMenu, MenuItem, Tabs } from "#lib/components/ui/controls";
  import MethodBadge from "./MethodBadge.svelte";
  import { Button } from "#lib/components/ui/button";
  import Icon from "#lib/components/ui/Icon.svelte";
  import {
    wb,
    selectTab,
    requestCloseTab,
    requestCloseOthers,
    closeUneditedTabs,
    duplicateTab,
    newTab,
    tabTitle,
    isTabDirty,
    requestLabel,
  } from "./state.svelte";
</script>

<Tabs.Root
  value={wb.activeTabId ?? ""}
  onValueChange={selectTab}
  class="flex h-full min-w-0 flex-1 items-center gap-1 px-2"
>
  <Tabs.List
    aria-label="Open requests"
    class="flex min-w-0 items-center gap-1 overflow-x-auto overflow-y-hidden py-1"
  >
    {#each wb.tabs as t (t.id)}
      {@const active = t.id === wb.activeTabId}
      <ContextMenu.Root>
        <ContextMenu.Trigger
          class="group/tab relative flex h-8 max-w-tab shrink-0 items-center rounded-md border pr-1 pl-2.5 text-13 transition-colors {active
            ? 'border-border bg-background text-foreground shadow-xs'
            : 'border-transparent text-ink-muted hover:bg-muted'}"
        >
          <Tabs.Trigger value={t.id} class="flex min-w-0 items-center gap-1.5 py-2 pr-1">
            {#if t.kind === "container"}
              <Icon
                name={(t.containerLoc?.folderIds.length ?? 0) === 0 ? "layers" : "folder"}
                size={13}
                class="shrink-0 text-ink-faint"
              />
            {:else}
              {@const lbl = requestLabel(t.request)}
              <MethodBadge method={lbl} />
            {/if}
            <span
              class="min-w-0 truncate {t.kind === 'request' && t.request.deprecated
                ? 'text-ink-faint line-through'
                : ''}"
            >
              {tabTitle(t)}
            </span>
            {#if isTabDirty(t)}
              <span class="size-1.5 shrink-0 rounded-full bg-ink-muted" title="Unsaved changes"></span>
            {/if}
          </Tabs.Trigger>
          {#if t.sending}
            <span class="mr-1 size-1.5 shrink-0 animate-pulse rounded-full bg-warn" title="Sending…"></span>
          {/if}
          <Button
            variant="ghost"
            size="icon-xs"
            onclick={(e) => {
              e.stopPropagation();
              requestCloseTab(t.id);
            }}
            aria-label="Close tab"
            title="Close tab"
            class="grid size-5 shrink-0 place-items-center rounded text-ink-faint transition-opacity hover:bg-panel-2 hover:text-ink {active
              ? 'opacity-100'
              : 'opacity-0 group-hover/tab:opacity-100 focus-visible:opacity-100'}"
          >
            <Icon name="x" size={13} />
          </Button>
          {#if active}
            <span class="absolute inset-x-3 bottom-0 h-0.5 rounded-full bg-primary"></span>
          {/if}
        </ContextMenu.Trigger>
        <ContextMenu.Portal>
          <ContextMenu.Content class="z-50 w-48 rounded-lg border border-line bg-panel p-1 text-13 shadow-xl">
            <MenuItem onSelect={() => duplicateTab(t.id)}>
              <Icon name="copy" size={13} /> Duplicate tab
            </MenuItem>
            <MenuItem onSelect={() => requestCloseTab(t.id)}>
              <Icon name="x" size={13} /> Close this tab
            </MenuItem>
            <MenuItem disabled={wb.tabs.length <= 1} onSelect={() => requestCloseOthers(t.id)}>
              <Icon name="x" size={13} /> Close other tabs
            </MenuItem>
            <MenuItem onSelect={closeUneditedTabs}>
              <Icon name="check" size={13} /> Close unedited tabs
            </MenuItem>
          </ContextMenu.Content>
        </ContextMenu.Portal>
      </ContextMenu.Root>
    {/each}
  </Tabs.List>
  <Button
    onclick={newTab}
    aria-label="New tab"
    title="New request"
    variant="ghost"
    size="icon-sm"
    class="mx-1 self-center text-muted-foreground"
  >
    <Icon name="plus" size={15} />
  </Button>
</Tabs.Root>
