<script lang="ts">
  import { CopyButton, DialogTitle, Input, Modal, TextArea } from "#lib/components/ui/controls";
  import { Button } from "#lib/components/ui/button";
  import Icon from "#lib/components/ui/Icon.svelte";
  import type { Environment } from "#lib/types";
  import { fromPostmanEnvironment, toPostmanEnvironment } from "#lib/utils/postmanEnv";
  import { addImportedEnvironment } from "./state.svelte";

  let {
    open = $bindable(false),
    mode = "import",
    env = null,
    onImported,
  }: {
    open?: boolean;
    mode?: "import" | "export";
    env?: Environment | null;
    onImported?: (id: string) => void;
  } = $props();

  let importText = $state("");
  let error = $state("");
  let fileInput: HTMLInputElement | null = $state(null);

  const exportJson = $derived(env ? JSON.stringify(toPostmanEnvironment(env), null, 2) : "");

  function close() {
    open = false;
    importText = "";
    error = "";
  }

  async function onFile(e: Event) {
    const file = (e.target as HTMLInputElement).files?.[0];
    if (!file) return;
    importText = await file.text();
    error = "";
  }

  function doImport() {
    const imported = fromPostmanEnvironment(importText.trim());
    if (!imported) {
      error = "That doesn’t look like a Postman v2.1 environment.";
      return;
    }
    const id = addImportedEnvironment(imported);
    onImported?.(id);
    close();
  }
</script>

{#if open}
  <Modal onclose={close} layer="z-nested" class="flex h-modal max-h-modal max-w-2xl flex-col">
    <!-- Header -->
    <div class="flex h-11 shrink-0 items-center gap-2 border-b border-line px-3">
      <Icon name="globe" size={15} class="text-ink-muted" />
      <DialogTitle id="postman-env-dialog-title" class="text-sm font-semibold">
        {mode === "export" ? "Export environment as Postman" : "Import Postman environment"}
      </DialogTitle>
      {#if mode === "export"}
        <CopyButton class="ml-auto" text={exportJson} />
      {/if}
      <Button variant="ghost" size="icon-sm" onclick={close} aria-label="Close" class="text-ink-faint">
        <Icon name="x" size={16} />
      </Button>
    </div>

    {#if mode === "export"}
      <div class="min-h-0 flex-1 overflow-auto bg-canvas/40">
        <pre class="p-4 font-mono text-13 leading-relaxed whitespace-pre text-ink"><code>{exportJson}</code
          ></pre>
      </div>
      <div class="flex h-11 shrink-0 items-center gap-1.5 border-t border-line px-3 text-11 text-ink-faint">
        <Icon name="git-branch" size={12} />
        Variable names and enabled flags are included. Values are blank to protect credentials.
      </div>
    {:else}
      <div class="flex min-h-0 flex-1 flex-col gap-2 p-3">
        <div class="flex items-center gap-2">
          <Button variant="outline" size="sm" onclick={() => fileInput?.click()} class="text-xs">
            <Icon name="upload" size={13} />
            Choose .json file…
          </Button>
          <span class="text-11 text-ink-faint">or paste the environment JSON below</span>
          <Input
            bind:ref={fileInput}
            onchange={onFile}
            type="file"
            accept=".json,application/json"
            class="hidden"
          />
        </div>
        <TextArea
          bind:value={importText}
          oninput={() => (error = "")}
          spellcheck="false"
          placeholder={'{\n  "name": "…",\n  "values": [ { "key": "base_url", "value": "…", "enabled": true } ],\n  "_postman_variable_scope": "environment"\n}'}
          class="min-h-0 flex-1 "
        ></TextArea>
        {#if error}
          <p class="flex items-center gap-1.5 text-11 text-danger">
            <Icon name="alert-triangle" size={12} />
            {error}
          </p>
        {/if}
      </div>
      <div class="flex h-12 shrink-0 items-center justify-end gap-2 border-t border-line px-3">
        <Button variant="outline" size="sm" onclick={close} class="text-xs">Cancel</Button>
        <Button variant="default" size="sm" onclick={doImport} disabled={!importText.trim()} class="text-xs">
          <Icon name="download" size={13} />
          Import
        </Button>
      </div>
    {/if}
  </Modal>
{/if}
