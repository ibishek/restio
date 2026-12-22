<script lang="ts">
  import { DialogTitle, Input, Modal } from "#lib/components/ui/controls";
  import { Button } from "#lib/components/ui/button";
  import Icon from "#lib/components/ui/Icon.svelte";
  import { wb, createWorkspace, renameWorkspace, deleteWorkspace, switchWorkspace } from "./state.svelte";

  let { open = $bindable(false) }: { open?: boolean } = $props();

  function close() {
    open = false;
  }

  function initials(name: string): string {
    const parts = name.trim().split(/\s+/).filter(Boolean);
    if (parts.length === 0) return "?";
    return (parts[0][0] + (parts[1]?.[0] ?? "")).toUpperCase();
  }
</script>

{#if open}
  <Modal onclose={close} class="flex max-h-modal max-w-md flex-col">
    <div class="flex h-12 shrink-0 items-center gap-2 border-b border-line px-4">
      <Icon name="layers" size={16} class="text-brand" />
      <DialogTitle id="ws-title" class="text-sm font-semibold">Workspaces</DialogTitle>
      <Button
        variant="ghost"
        size="icon-sm"
        onclick={close}
        aria-label="Close"
        class="ml-auto text-ink-faint"
      >
        <Icon name="x" size={16} />
      </Button>
    </div>

    <div class="min-h-0 flex-1 space-y-3 overflow-y-auto p-4">
      <p class="text-xs text-ink-faint">
        A workspace scopes its own collections and environments. Members are the Git contributors of its
        shared collections repo.
      </p>

      <div class="space-y-1.5">
        {#each wb.workspaces as ws (ws.id)}
          <div
            class="flex items-center gap-2 rounded-lg border px-2 py-1.5"
            class:border-brand={ws.id === wb.activeWorkspaceId}
            class:border-line={ws.id !== wb.activeWorkspaceId}
          >
            <Button
              variant="ghost"
              size="icon-xs"
              onclick={() => switchWorkspace(ws.id)}
              aria-label="Make active"
              title="Make active"
              class="shrink-0"
            >
              <span
                class="size-2.5 rounded-full"
                class:bg-brand={ws.id === wb.activeWorkspaceId}
                class:bg-line-strong={ws.id !== wb.activeWorkspaceId}
              ></span>
            </Button>
            <Input
              value={ws.name}
              onchange={(e) => renameWorkspace(ws.id, e.currentTarget.value)}
              aria-label="Workspace name"
              class="min-w-0 flex-1 bg-transparent text-sm text-ink outline-none focus:text-ink"
            />
            <Button
              variant="ghost"
              size="icon-sm"
              onclick={() => deleteWorkspace(ws.id)}
              disabled={wb.workspaces.length <= 1}
              aria-label="Delete workspace"
              class="shrink-0 text-ink-faint"
            >
              <Icon name="trash" size={14} />
            </Button>
          </div>
        {/each}
      </div>

      <Button
        variant="ghost"
        size="sm"
        onclick={() => createWorkspace()}
        class="text-xs text-ink-muted hover:text-brand"
      >
        <Icon name="plus" size={14} />
        New workspace
      </Button>

      <!-- Members of the active workspace -->
      <div class="border-t border-line pt-3">
        <h3
          class="mb-2 flex items-center gap-1.5 text-11 font-semibold tracking-wide text-ink-muted uppercase"
        >
          <Icon name="users" size={13} />
          Members
        </h3>
        {#if wb.members.length > 0}
          <ul class="space-y-1">
            {#each wb.members as m (m.email + m.name)}
              <li class="flex items-center gap-2 text-13">
                <span
                  class="grid size-6 shrink-0 place-items-center rounded-full bg-panel-2 text-10 font-bold text-ink-muted"
                >
                  {initials(m.name)}
                </span>
                <span class="min-w-0 flex-1 truncate text-ink">{m.name}</span>
                <span class="shrink-0 text-11 tabular-nums text-ink-faint">
                  {m.commits}
                  {m.commits === 1 ? "commit" : "commits"}
                </span>
              </li>
            {/each}
          </ul>
        {:else}
          <p class="text-xs text-ink-faint">
            No members yet — publish this workspace's collections to a shared Git repo to gather contributors.
          </p>
        {/if}
      </div>
    </div>
  </Modal>
{/if}
