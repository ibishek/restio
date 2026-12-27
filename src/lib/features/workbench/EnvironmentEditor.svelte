<script lang="ts">
  import { requestInputClass } from "#lib/components/ui/fields";
  import { Checkbox, DialogTitle, Input, Modal } from "#lib/components/ui/controls";
  import { Button } from "#lib/components/ui/button";
  import Icon from "#lib/components/ui/Icon.svelte";
  import type { KeyValue } from "#lib/types";
  import {
    wb,
    addRow,
    removeRow,
    ensureTrailingRow,
    createEnvironment,
    deleteEnvironment,
    saveEnvironmentVars,
  } from "./state.svelte";

  let { open = $bindable(false) }: { open?: boolean } = $props();

  // Postman import/export sub-dialog (rendered above this modal).
  let pmOpen = $state(false);
  let pmMode = $state<"import" | "export">("import");

  // Which environment is being edited in the right pane. Defaults to the active
  // one when the modal opens; falls back to the first if that one is deleted.
  let editingId = $state<string | null>(null);

  $effect(() => {
    if (open && !wb.environments.some((e) => e.id === editingId)) {
      editingId = wb.activeEnvId ?? wb.environments[0]?.id ?? null;
    }
  });

  const editing = $derived(wb.environments.find((e) => e.id === editingId) ?? null);

  function close() {
    open = false;
  }

  function addEnvironment() {
    editingId = createEnvironment();
  }

  function removeEnvironment(id: string) {
    deleteEnvironment(id);
    if (editingId === id) editingId = wb.activeEnvId ?? wb.environments[0]?.id ?? null;
  }

  function openImport() {
    pmMode = "import";
    pmOpen = true;
  }

  function openExport() {
    pmMode = "export";
    pmOpen = true;
  }

  const definedCount = (list: KeyValue[]) => list.filter((v) => v.enabled && v.key).length;
</script>

{#if open}
  <Modal onclose={close} dismissible={!pmOpen} class="flex h-modal-sm max-h-modal max-w-3xl">
    <!-- Environment list -->
    <aside class="flex w-56 shrink-0 flex-col border-r border-line bg-canvas/40">
      <div class="flex h-11 shrink-0 items-center gap-2 border-b border-line px-3">
        <Icon name="globe" size={15} class="text-ink-muted" />
        <DialogTitle id="env-editor-title" class="dialog-title">Environments</DialogTitle>
      </div>
      <div class="min-h-0 flex-1 overflow-y-auto p-2">
        {#each wb.environments as env (env.id)}
          <Button
            variant="row"
            size="row"
            onclick={() => (editingId = env.id)}
            class={[
              "group px-2 py-2 text-left text-xs font-normal transition-colors",
              {
                "bg-panel-2": editingId === env.id,
                "text-ink": editingId === env.id,
                "text-ink-muted": editingId !== env.id,
              },
            ]}
          >
            <span
              class="size-2 shrink-0 rounded-full"
              class:bg-brand={wb.activeEnvId === env.id}
              class:bg-line-strong={wb.activeEnvId !== env.id}
            ></span>
            <span class="min-w-0 flex-1 truncate">{env.name}</span>
            <span class="shrink-0 text-11 tabular-nums text-ink-faint">
              {definedCount(env.variables)}
            </span>
          </Button>
        {/each}
      </div>
      <div class="flex h-11 shrink-0 items-stretch border-t border-line">
        <Button
          variant="ghost"
          size="compact"
          onclick={addEnvironment}
          class="flex min-w-0 flex-1 shrink justify-start items-center gap-1.5 px-3 text-xs font-normal whitespace-nowrap text-ink-muted transition-colors hover:text-brand"
        >
          <Icon name="plus" size={15} class="shrink-0" />
          New environment
        </Button>
        <Button
          variant="ghost"
          size="compact"
          onclick={openImport}
          aria-label="Import Postman environment"
          title="Import Postman environment"
          class="grid w-11 shrink-0 place-items-center rounded-none border-0 border-l border-line text-ink-muted transition-colors hover:text-brand"
        >
          <Icon name="download" size={15} />
        </Button>
      </div>
    </aside>

    <!-- Editor pane -->
    <section class="flex min-w-0 flex-1 flex-col">
      <div class="flex h-11 shrink-0 items-center gap-2 border-b border-line px-3">
        {#if editing}
          <Input
            bind:value={editing.name}
            onchange={saveEnvironmentVars}
            aria-label="Environment name"
            class="min-w-0 flex-1 bg-transparent text-xs font-normal text-ink-muted outline-none placeholder:text-ink-faint"
            placeholder="Environment name"
          />
          <Button
            variant="ghost"
            size="icon-sm"
            onclick={openExport}
            aria-label="Export environment as Postman"
            title="Export as Postman"
            class="text-ink-faint"
          >
            <Icon name="upload" size={14} />
          </Button>
          <Button
            variant="ghost"
            size="icon-sm"
            onclick={() => removeEnvironment(editing.id)}
            aria-label="Delete environment"
            class="text-ink-faint"
          >
            <Icon name="trash" size={14} />
          </Button>
        {:else}
          <span class="flex-1 text-xs text-ink-muted">No environment selected</span>
        {/if}
        <Button variant="ghost" size="icon-sm" onclick={close} aria-label="Close" class="text-ink-faint">
          <Icon name="x" size={16} />
        </Button>
      </div>

      <div class="min-h-0 flex-1 overflow-y-auto p-4">
        {#if editing}
          <p class="mb-3 text-xs text-ink-faint">
            Reference these as
            <code class="rounded bg-panel-2 px-1 py-0.5 font-mono text-ink-muted">
              {"{{name}}"}
            </code>
            in a request's URL, headers, params, or body. Values stay on this device — they're never shared.
          </p>
          <div class="overflow-hidden rounded-lg border border-line">
            <div
              class="grid grid-kv items-stretch border-b border-line bg-panel-2/50 text-11 tracking-wide text-ink-faint uppercase"
            >
              <span></span>
              <span class="border-l border-line px-2.5 py-1.5">Variable</span>
              <span class="border-l border-line px-2.5 py-1.5">Value</span>
              <span class="border-l border-line"></span>
            </div>
            {#each editing.variables as row (row.id)}
              <div
                class="grid grid-kv items-stretch border-b border-line/60 last:border-b-0 hover:bg-panel-2/30"
              >
                <Checkbox
                  bind:checked={row.enabled}
                  onCheckedChange={saveEnvironmentVars}
                  aria-label="Enable variable"
                  class="place-self-center"
                />
                <Input
                  bind:value={row.key}
                  oninput={() => ensureTrailingRow(editing.variables)}
                  onchange={saveEnvironmentVars}
                  placeholder="base_url"
                  spellcheck="false"
                  class={requestInputClass}
                />
                <Input
                  bind:value={row.value}
                  oninput={() => ensureTrailingRow(editing.variables)}
                  onchange={saveEnvironmentVars}
                  placeholder="https://api.example.com"
                  spellcheck="false"
                  class={requestInputClass}
                />
                <div class="flex items-center justify-center border-l border-line">
                  <Button
                    variant="destructive"
                    size="icon-xs"
                    onclick={() => {
                      removeRow(editing.variables, row.id);
                      saveEnvironmentVars();
                    }}
                    aria-label="Remove variable"
                    class="bg-transparent"
                  >
                    <Icon name="trash" size={13} />
                  </Button>
                </div>
              </div>
            {/each}
          </div>
          <Button
            variant="ghost"
            size="sm"
            onclick={() => addRow(editing.variables)}
            class="mt-3 text-xs text-ink-muted hover:text-brand"
          >
            <Icon name="plus" size={14} />
            Add variable
          </Button>
        {:else}
          <div class="flex flex-col items-center gap-2 py-12 text-center">
            <Icon name="globe" size={22} class="text-ink-faint" />
            <p class="text-xs text-ink-muted">Create an environment to add variables.</p>
          </div>
        {/if}
      </div>
    </section>
  </Modal>

  {#if pmOpen}
    {#await import("./PostmanEnvDialog.svelte") then { default: PostmanEnvDialog }}
      <PostmanEnvDialog
        bind:open={pmOpen}
        mode={pmMode}
        env={editing}
        onImported={(id) => (editingId = id)}
      />
    {/await}
  {/if}
{/if}
