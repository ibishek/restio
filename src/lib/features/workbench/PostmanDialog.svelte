<script lang="ts">
  import { useSafeExport } from "./stores/safeExport.svelte";
  import { CopyButton, DialogTitle, Input, Modal, TextArea } from "#lib/components/ui/controls";
  import { Button } from "#lib/components/ui/button";
  import Icon from "#lib/components/ui/Icon.svelte";
  import type { Collection } from "#lib/types";
  import { fromPostman, toPostman } from "#lib/utils/postman";
  import { addImportedCollection } from "./state.svelte";

  let {
    open = $bindable(false),
    mode = "import",
    collection = null,
  }: { open?: boolean; mode?: "import" | "export"; collection?: Collection | null } = $props();

  let importText = $state("");
  let error = $state("");
  let fileInput: HTMLInputElement | null = $state(null);

  const preview = useSafeExport(() => open && mode === "export" ? collection : null);
  const exportJson = $derived(preview.data ? JSON.stringify(toPostman(preview.data), null, 2) : "");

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
    const col = fromPostman(importText.trim());
    if (!col) {
      error = "That doesn’t look like a Postman v2.1 collection.";
      return;
    }
    addImportedCollection(col);
    close();
  }
</script>

{#if open}
  <Modal onclose={close} class="flex h-modal max-h-modal max-w-2xl flex-col">
    <!-- Header -->
    <div class="flex h-11 shrink-0 items-center gap-2 border-b border-line px-3">
      <Icon name="layers" size={15} class="text-ink-muted" />
      <DialogTitle id="postman-dialog-title" class="text-sm font-semibold">
        {mode === "export" ? "Export as Postman" : "Import Postman collection"}
      </DialogTitle>
      {#if mode === "export"}
        <CopyButton class="ml-auto" text={exportJson} />
      {/if}
      <Button variant="ghost" size="icon-sm" onclick={close} aria-label="Close" class="text-ink-faint">
        <Icon name="x" size={16} />
      </Button>
    </div>

    {#if mode === "export"}
      <p class="px-4 py-2 text-xs text-ink-muted" role="status">
        {preview.error || (preview.data
          ? "Known credential fields are masked. Scripts and file paths are omitted. Review the preview for other sensitive data."
          : "Preparing preview…")}
      </p>
      <div class="min-h-0 flex-1 overflow-auto bg-canvas/40">
        <pre class="p-4 font-mono text-13 leading-relaxed whitespace-pre text-ink"><code>{exportJson}</code
          ></pre>
      </div>
      <div class="flex h-11 shrink-0 items-center gap-1.5 border-t border-line px-3 text-11 text-ink-faint">
        <Icon name="git-branch" size={12} />
        Postman Collection v2.1. Base URL &amp; folder prefixes are composed into each request URL.
      </div>
    {:else}
      <div class="flex min-h-0 flex-1 flex-col gap-2 p-3">
        <div class="flex items-center gap-2">
          <Button variant="outline" size="sm" onclick={() => fileInput?.click()} class="text-xs">
            <Icon name="upload" size={13} />
            Choose .json file…
          </Button>
          <span class="text-11 text-ink-faint">or paste the collection JSON below</span>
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
          placeholder={'{\n  "info": { "name": "…", "schema": "…/v2.1.0/collection.json" },\n  "item": [ … ]\n}'}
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
