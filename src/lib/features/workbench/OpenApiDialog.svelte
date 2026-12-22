<script lang="ts">
  import { useSafeExport } from "./stores/safeExport.svelte";
  import { ChoiceGroup, CopyButton, DialogTitle, Input, Modal, TextArea } from "#lib/components/ui/controls";
  import { Button } from "#lib/components/ui/button";
  import Icon from "#lib/components/ui/Icon.svelte";
  import { toast } from "#lib/components/ui/toasts.svelte";
  import type { Collection } from "#lib/types";
  import { fromOpenApi, inspectSpec, toOpenApi } from "#lib/utils/openapi";
  import { addImportedCollection } from "./state.svelte";

  let {
    open = $bindable(false),
    mode = "import",
    collection = null,
  }: { open?: boolean; mode?: "import" | "export"; collection?: Collection | null } = $props();

  let exportFormat = $state<"yaml" | "json">("yaml");
  let importText = $state("");
  let error = $state("");
  let isDraggingOver = $state(false);
  let fileInput: HTMLInputElement | null = $state(null);

  const preview = useSafeExport(() => open && mode === "export" ? collection : null);
  const exportText = $derived(preview.data ? toOpenApi(preview.data, exportFormat) : "");

  const specInfo = $derived(mode === "import" && importText.trim() ? inspectSpec(importText) : null);

  function close() {
    open = false;
    importText = "";
    error = "";
    isDraggingOver = false;
  }

  function downloadFile() {
    if (!exportText) return;
    const baseName = (collection?.name || "collection")
      .toLowerCase()
      .replace(/[^a-z0-9_-]+/g, "-")
      .replace(/(^-|-$)/g, "");
    const ext = exportFormat === "yaml" ? "yaml" : "json";
    const filename = `${baseName || "api"}-openapi.${ext}`;
    const mime = exportFormat === "yaml" ? "text/yaml;charset=utf-8" : "application/json;charset=utf-8";

    const blob = new Blob([exportText], { type: mime });
    const url = URL.createObjectURL(blob);
    const a = document.createElement("a");
    a.href = url;
    a.download = filename;
    document.body.appendChild(a);
    a.click();
    document.body.removeChild(a);
    URL.revokeObjectURL(url);
    toast.success(`Exported ${filename}`);
  }

  async function onFile(e: Event) {
    const file = (e.target as HTMLInputElement).files?.[0];
    if (!file) return;
    try {
      importText = await file.text();
      error = "";
    } catch (err) {
      error = "Failed to read file: " + (err as Error).message;
    }
  }

  function onDragOver(e: DragEvent) {
    e.preventDefault();
    isDraggingOver = true;
  }

  function onDragLeave(e: DragEvent) {
    e.preventDefault();
    isDraggingOver = false;
  }

  async function onDrop(e: DragEvent) {
    e.preventDefault();
    isDraggingOver = false;
    const file = e.dataTransfer?.files?.[0];
    if (file) {
      try {
        importText = await file.text();
        error = "";
      } catch (err) {
        error = "Failed to read dropped file: " + (err as Error).message;
      }
    }
  }

  function doImport() {
    const trimmed = importText.trim();
    if (!trimmed) return;

    const col = fromOpenApi(trimmed);
    if (!col) {
      error = "Unable to parse OpenAPI or Swagger document. Ensure valid YAML or JSON syntax.";
      return;
    }

    addImportedCollection(col);
    const count =
      col.requests.length +
      col.folders.reduce(
        (acc, f) => acc + f.requests.length + f.folders.reduce((a2, f2) => a2 + f2.requests.length, 0),
        0,
      );
    toast.success(`Imported collection "${col.name}"`, `${count} requests configured`);
    close();
  }
</script>

{#if open}
  <Modal onclose={close} class="flex h-modal max-h-modal max-w-2xl flex-col">
    <!-- Header -->
    <div class="flex h-11 shrink-0 items-center gap-2 border-b border-line px-3">
      <Icon name="file" size={15} class="text-ink-muted" />
      <DialogTitle id="openapi-dialog-title" class="text-sm font-semibold text-ink">
        {mode === "export" ? "Export OpenAPI Specification" : "Import OpenAPI / Swagger"}
      </DialogTitle>

      {#if mode === "export"}
        <!-- Format Switcher -->
        <div class="ml-auto">
          <ChoiceGroup
            label="Export format"
            bind:value={exportFormat}
            options={[
              { id: "yaml", label: "YAML" },
              { id: "json", label: "JSON" },
            ]}
          />
        </div>

        <CopyButton text={exportText} message="Copied specification to clipboard" />

        <Button variant="outline" size="sm" disabled={!preview.data} onclick={downloadFile} class="text-xs" title="Download file">
          <Icon name="download" size={13} />
          Download
        </Button>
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
        <pre class="p-4 font-mono text-13 leading-relaxed whitespace-pre text-ink"><code>{exportText}</code
          ></pre>
      </div>
      <div
        class="flex h-11 shrink-0 items-center justify-between border-t border-line px-3 text-11 text-ink-faint"
      >
        <div class="flex items-center gap-1.5">
          <Icon name="code" size={12} />
          <span>OpenAPI 3.1.0 · Tags, schemas, query parameters &amp; auth preserved</span>
        </div>
        <span class="font-mono text-10">{exportFormat.toUpperCase()}</span>
      </div>
    {:else}
      <!-- Import Mode -->
      <div class="flex min-h-0 flex-1 flex-col gap-2 p-3">
        <!-- Drop zone / Upload trigger -->
        <!-- svelte-ignore a11y_no_static_element_interactions -->
        <div
          ondragover={onDragOver}
          ondragleave={onDragLeave}
          ondrop={onDrop}
          class="flex items-center justify-between rounded-lg border border-dashed px-3 py-2 transition-colors {isDraggingOver
            ? 'border-brand bg-brand/10'
            : 'border-line hover:border-line-strong'}"
        >
          <div class="flex items-center gap-2">
            <Button
              variant="outline"
              size="sm"
              onclick={() => fileInput?.click()}
              class="text-xs text-ink-muted"
            >
              <Icon name="upload" size={13} />
              Choose OpenAPI file…
            </Button>
            <span class="text-11 text-ink-faint">or drop YAML / JSON file here</span>
            <Input
              bind:ref={fileInput}
              onchange={onFile}
              type="file"
              accept=".json,.yaml,.yml,application/json,text/yaml,text/x-yaml"
              class="hidden"
            />
          </div>
          <span class="text-10 text-ink-faint">Swagger 2.0, OpenAPI 3.0, 3.1</span>
        </div>

        <!-- Spec text area -->
        <TextArea
          bind:value={importText}
          oninput={() => (error = "")}
          spellcheck="false"
          placeholder={"openapi: 3.1.0\ninfo:\n  title: My Service API\n  version: 1.0.0\npaths:\n  /users:\n    get:\n      summary: List all users"}
          class="min-h-0 flex-1 "
        ></TextArea>

        <!-- Spec status badge & inspection info -->
        {#if specInfo?.valid}
          <div
            class="flex items-center justify-between rounded-md border border-brand/30 bg-brand/5 px-2.5 py-1.5 text-11"
          >
            <div class="flex items-center gap-2">
              <span class="inline-flex items-center gap-1 font-semibold text-brand">
                <span class="size-1.5 rounded-full bg-brand"></span>
                {specInfo.type === "swagger" ? "Swagger" : "OpenAPI"}
                {specInfo.version}
              </span>
              <span class="text-ink-faint">·</span>
              <span class="font-medium text-ink truncate max-w-xs">{specInfo.title}</span>
            </div>
            <span class="rounded bg-panel-2 px-1.5 py-0.5 text-10 font-medium text-ink-muted">
              {specInfo.endpointCount}
              {specInfo.endpointCount === 1 ? "endpoint" : "endpoints"}
            </span>
          </div>
        {:else if specInfo?.error && importText.trim()}
          <p class="flex items-center gap-1.5 text-11 text-warn">
            <Icon name="alert-triangle" size={12} />
            {specInfo.error}
          </p>
        {/if}

        {#if error}
          <p class="flex items-center gap-1.5 text-11 text-danger">
            <Icon name="alert-triangle" size={12} />
            {error}
          </p>
        {/if}
      </div>

      <!-- Footer -->
      <div class="flex h-12 shrink-0 items-center justify-end gap-2 border-t border-line px-3">
        <Button variant="outline" size="sm" onclick={close} class="text-xs">Cancel</Button>
        <Button variant="default" size="sm" onclick={doImport} disabled={!specInfo?.valid} class="text-xs">
          <Icon name="download" size={13} />
          Import Collection
        </Button>
      </div>
    {/if}
  </Modal>
{/if}
