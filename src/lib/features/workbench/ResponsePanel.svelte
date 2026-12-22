<script lang="ts">
  import {
    ChoiceGroup,
    Input,
    Menu,
    MenuItem,
    MenuSeparator,
    PanelTab,
    Tabs,
  } from "#lib/components/ui/controls";
  import ResponsePlaceholder from "./ResponsePlaceholder.svelte";
  import { ArrowDownToLine } from "@lucide/svelte";
  import { Button } from "#lib/components/ui/button";
  import { browser } from "$app/env";
  import Icon from "#lib/components/ui/Icon.svelte";
  import { toast } from "#lib/components/ui/toasts.svelte";
  import { openFile, pickSaveFile, saveResponseBody, saveResponseToFile } from "#lib/ipc";
  import type { HttpResponse, SavedResponse } from "#lib/types";
  import { extForContentType, humanBytes, saveFiltersForContentType } from "#lib/utils/format";
  import { formatJsonPreview, highlightJson } from "#lib/utils/highlight";
  import ServerTimingViewer from "./ServerTimingViewer.svelte";
  import StreamViewer from "./StreamViewer/StreamViewer.svelte";
  import WebSocketPane from "./WebSocketPane.svelte";
  import { summarizeServerTiming } from "#lib/utils/serverTiming";
  import {
    activeTab,
    deleteSavedResponse,
    openCookieManager,
    renameSavedResponse,
    saveResponseAsExample,
    send,
    setActiveExample,
    statusTone,
    type ResTab,
  } from "./state.svelte";

  const isMac = browser && /Mac|iPhone|iPad/.test(navigator.platform || navigator.userAgent);
  const sendMod = isMac ? "⌘" : "Ctrl";

  // The focused tab — its response (or saved example) is what this panel shows.
  const tab = $derived(activeTab()!);

  // Above this, rendering the body in the DOM (or even parsing/highlighting it)
  // can freeze the webview — so we don't render it, we offer a download instead.
  const MAX_RENDER_BYTES = 3 * 1024 * 1024; // 3 MB
  // Highlighting produces one span per token; cap it well below the render limit.
  const MAX_HIGHLIGHT_BYTES = 512 * 1024; // 512 KB

  let copied = $state(false);
  let htmlView = $state<"preview" | "raw">("preview");
  let downloading = $state(false);
  let savedPath = $state<string | null>(null);
  let downloadError = $state<string | null>(null);
  let headerFilter = $state("");
  let headersCopied = $state(false);
  let copiedHeader = $state<string | null>(null);

  let saveMenuOpen = $state(false);
  let examplesMenuOpen = $state(false);
  let editingExampleName = $state(false);
  let exampleNameInput = $state("");

  const activeExample = $derived.by((): SavedResponse | null => {
    if (!tab.activeExampleId || !tab.request.savedResponses) return null;
    return tab.request.savedResponses.find((e) => e.id === tab.activeExampleId) ?? null;
  });

  const isViewingExample = $derived(Boolean(activeExample));

  const currentResponse = $derived<HttpResponse | SavedResponse | null>(activeExample ?? tab.response);

  const isWs = $derived(
    tab.request.protocol === "websocket" ||
      tab.request.url.startsWith("ws://") ||
      tab.request.url.startsWith("wss://"),
  );

  const timingSummary = $derived.by(() =>
    summarizeServerTiming(currentResponse?.headers, currentResponse?.timeMs ?? 0),
  );

  const hasStream = $derived(
    tab.streamTruncated || tab.streamEvents.length > 0 ||
      (currentResponse?.headers["content-type"] ?? "").toLowerCase().includes("text/event-stream"),
  );

  const tabs = $derived<{ id: ResTab; label: string }[]>(
    isViewingExample
      ? [
          { id: "body", label: "Body" },
          { id: "headers", label: "Headers" },
          { id: "timing", label: "Timing" },
        ]
      : [
          { id: "body", label: "Body" },
          ...(hasStream
            ? [
                {
                  id: "stream" as ResTab,
                  label: `Stream${tab.streamEvents.length ? ` (${tab.streamEvents.length})` : ""}`,
                },
              ]
            : []),
          { id: "cookies", label: "Cookies" },
          { id: "headers", label: "Headers" },
          { id: "timing", label: "Timing" },
          { id: "tests", label: "Test Results" },
        ],
  );

  const headerEntries = $derived.by(() => {
    const r = currentResponse;
    if (!r || !r.headers) return [];
    return Object.entries(r.headers);
  });

  const filteredHeaders = $derived.by(() => {
    const q = headerFilter.trim().toLowerCase();
    if (!q) return headerEntries;
    return headerEntries.filter(
      ([name, val]) => name.toLowerCase().includes(q) || val.toLowerCase().includes(q),
    );
  });

  const size = $derived(currentResponse?.sizeBytes ?? 0);
  const prettySize = $derived.by(() => humanBytes(size));

  const activeSavedPath = $derived((currentResponse as HttpResponse | null)?.savedPath ?? savedPath);
  const tooLarge = $derived(
    size > MAX_RENDER_BYTES || Boolean((currentResponse as HttpResponse | null)?.savedPath),
  );
  const contentType = $derived((currentResponse?.headers["content-type"] ?? "").toLowerCase());
  const isBase64 = $derived(currentResponse?.bodyEncoding === "base64");

  // How to render the body.
  const kind = $derived.by((): "image" | "html" | "json" | "text" => {
    const r = currentResponse;
    if (!r) return "text";
    if (contentType.startsWith("image/")) return "image";
    if (contentType.includes("html")) return "html";
    if (contentType.includes("json")) return "json";
    const t = r.body.trim();
    if (!contentType && (t.startsWith("{") || t.startsWith("["))) return "json";
    return "text";
  });

  const formattedJson = $derived(
    kind === "json" && !tooLarge && !isBase64 && currentResponse && size < MAX_HIGHLIGHT_BYTES
      ? formatJsonPreview(currentResponse.body)
      : null,
  );
  const prettyBody = $derived(
    !currentResponse || tooLarge || isBase64 ? "" : (formattedJson ?? currentResponse.body),
  );
  const highlighted = $derived(formattedJson ? highlightJson(formattedJson) : "");
  const dataUrl = $derived(
    isBase64 && !tooLarge && currentResponse ? `data:${contentType};base64,${currentResponse.body}` : "",
  );

  // Reset the download state whenever a new response arrives.
  $effect(() => {
    void tab.response;
    savedPath = null;
    downloadError = null;
    saveMenuOpen = false;
    examplesMenuOpen = false;
  });

  async function copyBody() {
    if (!currentResponse) return;
    await navigator.clipboard?.writeText(prettyBody);
    copied = true;
    setTimeout(() => (copied = false), 1400);
  }

  async function copyHeaders() {
    if (!currentResponse?.headers) return;
    const text = Object.entries(currentResponse.headers)
      .map(([k, v]) => `${k}: ${v}`)
      .join("\n");
    await navigator.clipboard?.writeText(text);
    headersCopied = true;
    setTimeout(() => (headersCopied = false), 1400);
  }

  async function copyHeaderValue(val: string, name: string) {
    try {
      await navigator.clipboard?.writeText(val);
      copiedHeader = name;
      setTimeout(() => {
        if (copiedHeader === name) copiedHeader = null;
      }, 1400);
    } catch (err) {
      console.error("Failed to copy header value:", err);
    }
  }

  function defaultExportFilename(): string {
    const ext = extForContentType(contentType);
    const raw = (tab.request.name || "response")
      .trim()
      .toLowerCase()
      .replace(/[^a-z0-9_-]+/gi, "-")
      .replace(/^-+|-+$/g, "");
    const base = raw || "response";
    return `${base}-${currentResponse?.status ?? 200}.${ext}`;
  }

  async function saveToFile() {
    const r = currentResponse;
    if (!r) return;
    saveMenuOpen = false;

    const filename = defaultExportFilename();

    try {
      const selectedPath = await pickSaveFile({
        title: "Save Response As",
        defaultPath: filename,
        filters: saveFiltersForContentType(contentType),
      });

      if (!selectedPath) return;

      const saved = await saveResponseToFile(
        selectedPath,
        r.body,
        r.bodyEncoding,
        (r as HttpResponse).savedPath ?? null,
      );
      savedPath = saved;
      toast.success("Response saved to file", saved.split("/").pop() || saved);
    } catch (err) {
      if (browser) {
        try {
          const mime = contentType || "text/plain";
          let blob: Blob;
          if (r.bodyEncoding === "base64") {
            const binaryStr = atob(r.body);
            const bytes = new Uint8Array(binaryStr.length);
            for (let i = 0; i < binaryStr.length; i++) {
              bytes[i] = binaryStr.charCodeAt(i);
            }
            blob = new Blob([bytes], { type: mime });
          } else {
            blob = new Blob([r.body], { type: mime });
          }
          const url = URL.createObjectURL(blob);
          const a = document.createElement("a");
          a.href = url;
          a.download = filename;
          a.click();
          URL.revokeObjectURL(url);
          toast.success("Response downloaded", filename);
          return;
        } catch (blobErr) {
          console.error("Download fallback failed:", blobErr);
        }
      }
      toast.error("Failed to save response", err instanceof Error ? err.message : String(err));
    }
  }

  async function quickDownload() {
    const r = currentResponse;
    if (!r || downloading) return;
    saveMenuOpen = false;
    downloading = true;
    downloadError = null;
    try {
      savedPath = await saveResponseBody(r.body, r.bodyEncoding, contentType);
      toast.success("Saved to Downloads", savedPath.split("/").pop() || savedPath);
    } catch (e) {
      downloadError = e instanceof Error ? e.message : String(e);
      toast.error("Download failed", downloadError);
    } finally {
      downloading = false;
    }
  }

  async function openSaved() {
    if (!activeSavedPath) return;
    try {
      await openFile(activeSavedPath);
    } catch (e) {
      downloadError = e instanceof Error ? e.message : String(e);
      toast.error("Could not open file", downloadError);
    }
  }

  function handleSaveExample() {
    saveMenuOpen = false;
    if (!tab.response) {
      toast.warn("No live response to save as example");
      return;
    }
    saveResponseAsExample(tab);
  }

  function startRenameExample() {
    if (!activeExample) return;
    exampleNameInput = activeExample.name;
    editingExampleName = true;
  }

  function commitRenameExample() {
    if (!activeExample) return;
    if (exampleNameInput.trim()) {
      renameSavedResponse(tab, activeExample.id, exampleNameInput.trim());
    }
    editingExampleName = false;
  }
</script>

<section class="@container/response flex min-h-0 w-full min-w-0 flex-1 flex-col bg-canvas">
  {#if isWs}
    <WebSocketPane {tab} />
  {:else}
    <header class="flex min-h-11 shrink-0 flex-wrap items-center gap-x-3 gap-y-2 px-4 py-2.5">
      <div class="flex items-center gap-2">
        <h3 class="flex items-center gap-2 text-13 font-semibold text-foreground">
          <ArrowDownToLine size={15} class="text-muted-foreground" /> Response
        </h3>

        {#if tab.request.savedResponses && tab.request.savedResponses.length > 0}
          <div class="relative">
            <Menu
              bind:open={examplesMenuOpen}
              width="w-56 text-xs"
              class="flex items-center gap-1.5 rounded-md border border-line bg-panel-2 px-2 py-0.5 text-11 font-medium text-ink transition-colors hover:border-line-strong hover:bg-panel-3"
            >
              {#snippet trigger()}
                {#if isViewingExample}
                  <span class="size-1.5 rounded-full bg-amber-400"></span>
                  <span class="max-w-30 truncate">{activeExample?.name}</span>
                {:else}
                  <span class="size-1.5 rounded-full bg-emerald-400"></span>
                  <span>Live Response</span>
                {/if}
                <span class="rounded-full bg-panel px-1 text-10 text-ink-faint">
                  {tab.request.savedResponses?.length}
                </span>
                <Icon name="chevron-down" size={12} class="text-ink-faint" />
              {/snippet}
              <div class="px-2 py-1 text-10 font-bold uppercase tracking-wider text-ink-faint">
                Response View
              </div>

              {#if tab.response}
                <MenuItem
                  onSelect={() => {
                    setActiveExample(tab, null);
                  }}
                  class="justify-between {!isViewingExample ? 'font-semibold text-brand' : ''}"
                >
                  <span class="flex items-center gap-1.5 truncate">
                    <span class="size-1.5 rounded-full bg-emerald-400"></span>
                    Live Response
                  </span>
                  {#if !isViewingExample}
                    <Icon name="check" size={13} class="text-brand shrink-0" />
                  {/if}
                </MenuItem>
              {/if}

              <MenuSeparator class="my-1 border-t border-line" />
              <div class="px-2 py-1 text-10 font-bold uppercase tracking-wider text-ink-faint">
                Saved Examples ({tab.request.savedResponses?.length})
              </div>

              {#each tab.request.savedResponses as ex (ex.id)}
                <MenuItem
                  onSelect={() => {
                    setActiveExample(tab, ex.id);
                  }}
                  class="justify-between {activeExample?.id === ex.id ? 'font-semibold text-brand' : ''}"
                >
                  <span class="flex items-center gap-1.5 truncate">
                    <span class="size-1.5 rounded-full bg-amber-400"></span>
                    <span class="truncate">{ex.name}</span>
                  </span>
                  <span class="font-mono text-10 text-ink-faint shrink-0">
                    {ex.status}
                  </span>
                </MenuItem>
              {/each}

              {#if tab.response}
                <MenuSeparator class="my-1 border-t border-line" />
                <MenuItem
                  onSelect={() => {
                    handleSaveExample();
                  }}
                >
                  <Icon name="plus" size={13} />
                  <span>Save current as example</span>
                </MenuItem>
              {/if}
            </Menu>
          </div>
        {/if}
      </div>

      {#if currentResponse}
        <div class="flex items-center gap-3 text-13">
          <span class="flex items-center gap-1.5 font-semibold {statusTone(currentResponse.status)}">
            <span class="size-2 rounded-full bg-current"></span>
            {currentResponse.status}
            {currentResponse.statusText}
          </span>
          <span class="flex items-center gap-1 text-ink-muted">
            <Icon name="clock" size={13} />
            <span class="tabular-nums">{currentResponse.timeMs} ms</span>
          </span>
          <span class="tabular-nums text-ink-muted">{prettySize}</span>
        </div>

        <div class="ml-auto flex items-center gap-2">
          {#if tab.resTab === "headers"}
            <Button variant="outline" size="sm" onclick={copyHeaders} class="text-xs text-ink-muted">
              <Icon name={headersCopied ? "check" : "copy"} size={13} />
              {headersCopied ? "Copied" : "Copy headers"}
            </Button>
          {:else if kind !== "image" && !tooLarge}
            <Button variant="outline" size="sm" onclick={copyBody} class="text-xs text-ink-muted">
              <Icon name={copied ? "check" : "copy"} size={13} />
              {copied ? "Copied" : "Copy"}
            </Button>
          {/if}

          <!-- Save Response Dropdown Button -->
          <div class="relative">
            <Menu
              align="end"
              bind:open={saveMenuOpen}
              width="w-48 text-xs"
              class="flex items-center gap-1.5 rounded-md border border-line bg-panel-2 px-2.5 py-1 text-xs font-medium text-ink transition-colors hover:border-line-strong hover:bg-panel-3 active:scale-95"
            >
              {#snippet trigger()}
                <Icon name="save" size={13} />
                <span>Save<span class="hidden @2xl/response:inline">&nbsp;Response</span></span>
                <Icon name="chevron-down" size={11} class="text-ink-muted" />
              {/snippet}
              <MenuItem onSelect={saveToFile}>
                <Icon name="file" size={14} class="text-ink-muted" />
                <span>Save to file…</span>
              </MenuItem>
              <MenuItem onSelect={quickDownload}>
                <Icon name="download" size={14} class="text-ink-muted" />
                <span>Quick download</span>
              </MenuItem>
              <MenuSeparator class="my-1 border-t border-line" />
              <MenuItem
                onSelect={handleSaveExample}
                disabled={!tab.response}
                title={tab.response ? "Save response as request example" : "No live response available"}
              >
                <Icon name="bookmark" size={14} class="text-amber-400" />
                <span>Save as example</span>
              </MenuItem>
            </Menu>
          </div>
        </div>
      {:else if tab.isStreaming && tab.streamEvents.length > 0}
        <div class="flex items-center gap-3 text-13">
          <span class="flex items-center gap-1.5 font-semibold text-emerald-400">
            <span class="size-2 animate-ping rounded-full bg-emerald-400"></span>
            Streaming
          </span>
          <span class="tabular-nums text-ink-muted">~{tab.streamMetrics.tokenCount} tok</span>
          <span class="tabular-nums text-ink-muted">{humanBytes(tab.streamMetrics.totalBytes)}</span>
        </div>
      {/if}
    </header>

    {#if isViewingExample && activeExample}
      <!-- Saved example banner with rename and delete controls -->
      <div
        class="flex shrink-0 items-center justify-between border-y border-amber-500/20 bg-amber-500/10 px-4 py-1.5 text-xs text-amber-200"
      >
        <div class="flex items-center gap-2 min-w-0">
          <span
            class="rounded bg-amber-500/20 px-1.5 py-0.5 text-10 font-bold uppercase tracking-wider text-amber-300 shrink-0"
          >
            Saved Example
          </span>
          {#if editingExampleName}
            <Input
              type="text"
              selectOnMount
              bind:value={exampleNameInput}
              onkeydown={(e) => {
                if (e.key === "Enter") commitRenameExample();
                if (e.key === "Escape") editingExampleName = false;
              }}
              onblur={commitRenameExample}
              class="h-6 rounded border border-amber-500/40 bg-panel px-1.5 text-xs text-ink focus:outline-none"
            />
          {:else}
            <span class="font-medium truncate">{activeExample.name}</span>
            <Button
              variant="link"
              size="sm"
              onclick={startRenameExample}
              title="Rename example"
              class="text-11 h-auto p-0"
            >
              rename
            </Button>
          {/if}
        </div>

        <div class="flex items-center gap-3 shrink-0">
          <Button
            variant="ghost"
            size="compact"
            onclick={() => deleteSavedResponse(tab, activeExample.id)}
            class="flex items-center gap-1 text-rose-300 hover:text-rose-200 transition-colors"
          >
            <Icon name="trash" size={12} />
            Delete
          </Button>
          <span class="text-amber-500/40">|</span>
          <Button variant="link" size="sm" onclick={() => setActiveExample(tab, null)} class="h-auto p-0">
            View Live Response
          </Button>
        </div>
      </div>
    {/if}

    {#if currentResponse || tab.streamEvents.length > 0 || tab.streamTruncated}
      {#if tab.error && !tab.sending && !currentResponse}
        <p role="alert" class="px-4 py-2 text-xs text-danger">{tab.error}</p>
      {/if}
      <Tabs.Root bind:value={tab.resTab} class="contents">
        <Tabs.List
          aria-label="Response"
          class="flex shrink-0 items-center gap-1 overflow-x-auto border-y border-line px-3"
        >
          {#each tabs as rt (rt.id)}
            <PanelTab value={rt.id}>
              {rt.label}
              {#if rt.id === "cookies" && currentResponse && "cookies" in currentResponse && currentResponse.cookies && currentResponse.cookies.length > 0}
                <span
                  class="rounded-full bg-amber-500/15 px-1.5 text-10 font-medium tabular-nums text-amber-400"
                >
                  {currentResponse.cookies.length}
                </span>
              {:else if rt.id === "headers" && headerEntries.length > 0}
                <span class="rounded-full bg-panel-2 px-1.5 text-10 font-medium tabular-nums text-ink-muted">
                  {headerEntries.length}
                </span>
              {:else if rt.id === "timing" && timingSummary.hasTimings}
                <span class="rounded-full bg-sky-500/15 px-1.5 text-10 font-medium tabular-nums text-sky-400">
                  {timingSummary.metrics.length}
                </span>
              {:else if rt.id === "tests" && !isViewingExample && tab.testResults.length > 0}
                {@const passed = tab.testResults.filter((t) => t.passed).length}
                {@const total = tab.testResults.length}
                <span
                  class="rounded-full px-1.5 py-0.2 text-10 font-medium tabular-nums {passed === total
                    ? 'bg-emerald-500/15 text-emerald-400'
                    : 'bg-rose-500/15 text-rose-400'}"
                >
                  {passed}/{total}
                </span>
              {/if}
            </PanelTab>
          {/each}
        </Tabs.List>

        <Tabs.Content
          value={tab.resTab}
          class="min-h-0 w-full min-w-0 flex-1 overflow-y-auto {tab.resTab === 'stream'
            ? 'p-0 flex flex-col'
            : 'p-4'} overscroll-contain"
        >
          {#if tab.resTab === "stream"}
            <StreamViewer {tab} />
          {:else if tab.resTab === "body"}
            {#if tooLarge}
              <!-- Too large to render safely — offer download / save to file or open saved file -->
              <div class="flex min-h-full flex-col items-center justify-center gap-3 p-6 text-center">
                <span
                  class="grid size-11 shrink-0 place-items-center rounded-xl border border-brand/20 bg-brand/10 text-brand"
                >
                  <Icon name="layers" size={20} />
                </span>
                <p class="text-sm font-medium text-ink">Response is {prettySize}</p>
                <p class="max-w-xs text-xs text-ink-faint">
                  {#if (currentResponse as HttpResponse | null)?.savedPath}
                    Streamed directly to disk to protect memory.
                  {:else}
                    Too large to display without freezing the app. Save it to disk to view in another tool.
                  {/if}
                </p>

                {#if activeSavedPath}
                  <p class="flex items-center gap-1.5 text-xs font-medium text-brand">
                    <Icon name="check" size={13} />
                    {(currentResponse as HttpResponse | null)?.savedPath ? "Saved to disk" : "Saved"}
                  </p>
                  <p class="max-w-md font-mono text-11 break-all text-ink-muted">{activeSavedPath}</p>
                  <div class="mt-2 flex items-center gap-2">
                    <Button variant="outline" size="sm" onclick={openSaved} class="text-xs">
                      <Icon name="file" size={14} />
                      Open File
                    </Button>
                    <Button variant="outline" size="sm" onclick={saveToFile} class="text-xs">
                      <Icon name="save" size={14} />
                      Save Copy As…
                    </Button>
                  </div>
                {:else}
                  <div class="mt-1 flex items-center gap-2">
                    <Button variant="default" size="sm" onclick={saveToFile} class="text-sm">
                      <Icon name="save" size={15} />
                      Save to file…
                    </Button>
                    <Button
                      variant="outline"
                      size="sm"
                      onclick={quickDownload}
                      disabled={downloading}
                      class="text-sm"
                    >
                      {#if downloading}
                        <span class="size-4 animate-spin rounded-full border-2 border-ink/40 border-t-ink"
                        ></span>
                        Saving
                      {:else}
                        <Icon name="download" size={15} />
                        Download
                      {/if}
                    </Button>
                  </div>
                {/if}
                {#if downloadError}
                  <p class="max-w-md text-xs break-words text-danger">{downloadError}</p>
                {/if}
              </div>
            {:else if kind === "image"}
              <div class="flex min-h-full items-center justify-center">
                <img
                  src={dataUrl}
                  alt="Response body"
                  class="max-h-full max-w-full rounded-lg border border-line bg-panel-2/40 object-contain"
                />
              </div>
            {:else if kind === "html"}
              <div class="flex min-h-full flex-col gap-2">
                <ChoiceGroup
                  label="HTML view"
                  bind:value={htmlView}
                  options={[
                    { id: "preview", label: "Preview" },
                    { id: "raw", label: "Raw" },
                  ]}
                />
                {#if htmlView === "preview"}
                  <!-- sandbox="" blocks scripts/forms — safe preview of untrusted HTML -->
                  <iframe
                    title="Response preview"
                    sandbox=""
                    srcdoc={prettyBody}
                    class="min-h-editor w-full flex-1 rounded-lg border border-line bg-white"
                  ></iframe>
                {:else}
                  <pre
                    class="min-w-0 font-mono text-13 leading-relaxed break-words whitespace-pre-wrap text-ink">{prettyBody}</pre>
                {/if}
              </div>
            {:else if kind === "json" && highlighted}
              <pre class="min-w-0 font-mono text-13 leading-relaxed break-words whitespace-pre-wrap"><code
                  >{@html highlighted}</code
                ></pre>
            {:else}
              <pre
                class="min-w-0 font-mono text-13 leading-relaxed break-words whitespace-pre-wrap text-ink">{prettyBody}</pre>
            {/if}
          {:else if tab.resTab === "cookies"}
            {#await import("./CookieViewer.svelte") then { default: CookieViewer }}
              <CookieViewer
                cookies={currentResponse && "cookies" in currentResponse && currentResponse.cookies
                  ? currentResponse.cookies
                  : []}
                onManageCookies={openCookieManager}
              />
            {/await}
          {:else if tab.resTab === "headers"}
            <div class="space-y-3">
              {#if headerEntries.length > 3}
                <div class="flex items-center justify-between gap-3">
                  <div class="relative w-64 max-w-full">
                    <Input
                      type="text"
                      bind:value={headerFilter}
                      placeholder="Filter response headers…"
                      class="h-7 w-full rounded-md border border-line bg-panel-2 px-2.5 pl-7 text-xs text-ink placeholder:text-ink-faint focus:border-brand/60 focus:outline-none"
                    />
                    <span class="pointer-events-none absolute left-2 top-2 text-ink-faint">
                      <Icon name="search" size={11} />
                    </span>
                    {#if headerFilter}
                      <Button
                        variant="ghost"
                        size="icon-xs"
                        onclick={() => (headerFilter = "")}
                        class="absolute right-1.5 top-1.5 text-ink-faint hover:text-ink"
                        aria-label="Clear filter"
                      >
                        <Icon name="x" size={12} />
                      </Button>
                    {/if}
                  </div>

                  {#if headerFilter}
                    <span class="text-xs text-ink-faint">
                      {filteredHeaders.length} of {headerEntries.length}
                    </span>
                  {/if}
                </div>
              {/if}

              <div class="w-full overflow-x-auto rounded-lg border border-line bg-panel/30">
                <div class="min-w-[480px]">
                  {#each filteredHeaders as [name, value] (name)}
                    <div
                      class="group flex items-start gap-3 border-b border-line/60 px-3 py-2 last:border-b-0 hover:bg-panel-2/30 transition-colors"
                    >
                      <span
                        class="w-48 shrink-0 font-mono text-13 font-medium break-words text-sky-300 select-text"
                        >{name}</span
                      >
                      <span class="min-w-0 flex-1 font-mono text-13 break-all text-ink-muted select-text"
                        >{value}</span
                      >
                      <Button
                        variant="ghost"
                        size="compact"
                        onclick={() => copyHeaderValue(value, name)}
                        title="Copy header value"
                        class="shrink-0 p-1 text-ink-faint transition-opacity group-hover:opacity-100 opacity-0 hover:text-ink"
                        aria-label="Copy {name} value"
                      >
                        <Icon
                          name={copiedHeader === name ? "check" : "copy"}
                          size={13}
                          class={copiedHeader === name ? "text-brand" : ""}
                        />
                      </Button>
                    </div>
                  {:else}
                    <div class="p-6 text-center text-xs text-ink-faint">
                      No headers match “{headerFilter}”
                    </div>
                  {/each}
                </div>
              </div>
            </div>
          {:else if tab.resTab === "timing" && currentResponse}
            <ServerTimingViewer
              headers={currentResponse.headers}
              clientRoundTripMs={currentResponse.timeMs}
            />
          {:else if tab.resTab === "timing"}
            <div
              class="flex min-h-0 flex-1 flex-col items-center justify-center-safe gap-3 overflow-y-auto p-4 text-center text-ink-muted"
            >
              Timing metrics will appear once the stream or response completes.
            </div>
          {:else if tab.resTab === "tests"}
            {#if isViewingExample}
              <div
                class="flex min-h-0 flex-1 flex-col items-center justify-center-safe gap-3 overflow-y-auto p-4 text-center"
              >
                <span
                  class="grid size-11 shrink-0 place-items-center rounded-xl border border-brand/20 bg-brand/10 text-brand"
                >
                  <Icon name="bookmark" size={20} class="text-amber-400" />
                </span>
                <p class="text-sm font-medium text-ink">Saved Example Response</p>
                <p class="max-w-xs text-xs text-ink-faint">
                  Viewing a static saved example. Test assertions run against real responses when a request is
                  sent.
                </p>
              </div>
            {:else if tab.testResults.length === 0 && tab.scriptLogs.length === 0}
              <div
                class="flex min-h-0 flex-1 flex-col items-center justify-center-safe gap-3 overflow-y-auto p-4 text-center"
              >
                <span
                  class="grid size-11 shrink-0 place-items-center rounded-xl border border-brand/20 bg-brand/10 text-brand"
                >
                  <Icon name="code" size={20} />
                </span>
                <p class="text-sm font-medium text-ink">No test results</p>
                <p class="max-w-xs text-xs text-ink-faint">
                  Add test assertions under Request &gt; Scripts &gt; Post-response / Tests to validate
                  responses automatically.
                </p>
              </div>
            {:else}
              <div class="space-y-4">
                {#if tab.testResults.length > 0}
                  {@const passed = tab.testResults.filter((t) => t.passed).length}
                  {@const total = tab.testResults.length}
                  {@const failed = total - passed}

                  <!-- Summary banner -->
                  <div
                    class="flex items-center gap-4 rounded-lg border border-line bg-panel-2/40 px-4 py-2.5"
                  >
                    <span class="text-xs font-semibold uppercase tracking-wide text-ink-muted">Summary:</span>
                    <span class="flex items-center gap-1.5 text-xs font-semibold text-emerald-400">
                      <Icon name="check" size={13} />
                      {passed} Passed
                    </span>
                    {#if failed > 0}
                      <span class="flex items-center gap-1.5 text-xs font-semibold text-rose-400">
                        <Icon name="x" size={13} />
                        {failed} Failed
                      </span>
                    {/if}
                    <span class="text-xs text-ink-faint">
                      ({total} total {total === 1 ? "test" : "tests"})
                    </span>
                  </div>

                  <!-- List of test cards -->
                  <div class="space-y-2">
                    {#each tab.testResults as test, i (i)}
                      <div
                        class="rounded-lg border p-3 transition-colors {test.passed
                          ? 'border-emerald-500/20 bg-emerald-500/5'
                          : 'border-rose-500/30 bg-rose-500/5'}"
                      >
                        <div class="flex items-center justify-between gap-2">
                          <div class="flex items-center gap-2">
                            <span
                              class="grid size-5 place-items-center rounded-full text-xs font-bold {test.passed
                                ? 'bg-emerald-500/20 text-emerald-400'
                                : 'bg-rose-500/20 text-rose-400'}"
                            >
                              <Icon name={test.passed ? "check" : "x"} size={12} />
                            </span>
                            <span class="text-13 font-medium {test.passed ? 'text-ink' : 'text-rose-200'}">
                              {test.name}
                            </span>
                          </div>
                          {#if test.durationMs != null}
                            <span class="font-mono text-11 tabular-nums text-ink-muted">
                              {test.durationMs.toFixed(1)} ms
                            </span>
                          {/if}
                        </div>

                        {#if !test.passed && test.error}
                          <div
                            class="mt-2.5 rounded border border-rose-500/25 bg-canvas p-2.5 font-mono text-xs text-rose-300"
                          >
                            {test.error}
                          </div>
                        {/if}
                      </div>
                    {/each}
                  </div>
                {/if}

                {#if tab.scriptLogs.length > 0}
                  <div class="space-y-2 pt-2">
                    <h4 class="text-xs font-semibold uppercase tracking-wide text-ink-muted">
                      Console Output ({tab.scriptLogs.length})
                    </h4>
                    <div
                      class="overflow-x-auto rounded-lg border border-line bg-canvas p-3 font-mono text-xs leading-relaxed text-ink-muted"
                    >
                      {#each tab.scriptLogs as log, i (i)}
                        <div class="flex items-start gap-2">
                          <span class="select-none text-ink-faint">&gt;</span>
                          <span class="break-all whitespace-pre-wrap text-ink">{log}</span>
                        </div>
                      {/each}
                    </div>
                  </div>
                {/if}
              </div>
            {/if}
          {/if}
        </Tabs.Content>
      </Tabs.Root>
    {:else if tab.error && !tab.sending}
      <!-- Error state -->
      <div
        class="flex min-h-0 flex-1 flex-col items-center justify-center-safe gap-3 overflow-y-auto p-4 text-center"
      >
        <span
          class="grid size-12 place-items-center rounded-xl border border-danger/40 bg-danger/10 text-danger"
        >
          <Icon name="globe" size={20} />
        </span>
        <p class="text-sm font-medium text-ink">Request failed</p>
        <p class="max-w-md font-mono text-xs break-words text-danger/90">{tab.error}</p>
        {#if tab.scriptLogs.length > 0}
          <div class="w-full max-w-lg mt-2 text-left">
            <h4 class="text-xs font-semibold uppercase tracking-wide text-ink-muted mb-1">
              Pre-request Console Output:
            </h4>
            <div
              class="overflow-x-auto rounded border border-line bg-canvas p-2 font-mono text-xs text-ink-muted"
            >
              {#each tab.scriptLogs as log, i (i)}
                <div>&gt; {log}</div>
              {/each}
            </div>
          </div>
        {/if}
        <Button onclick={() => tab.request.url && send()} variant="outline" size="sm">Retry</Button>
      </div>
    {:else}
      <!-- Empty / loading state -->
      <div
        class="flex min-h-0 flex-1 flex-col items-center justify-center-safe gap-3 overflow-y-auto p-4 text-center"
      >
        {#if tab.sending}
          <span
            class="size-6 shrink-0 motion-safe:animate-spin rounded-full border-2 border-line-strong border-t-brand"
          ></span>
          <p role="status" class="text-sm text-ink-muted">Sending request…</p>
        {:else}
          <ResponsePlaceholder hasUrl={Boolean(tab.request.url.trim())} modifier={sendMod} />

          {#if tab.request.savedResponses && tab.request.savedResponses.length > 0}
            <div
              class="mt-4 flex flex-col items-center gap-2 rounded-xl border border-line bg-panel-2/30 p-3 max-w-sm w-full"
            >
              <p class="text-xs font-medium text-ink-muted">
                Saved Example Responses ({tab.request.savedResponses?.length})
              </p>
              <div class="flex flex-wrap justify-center gap-1.5 w-full">
                {#each tab.request.savedResponses as ex (ex.id)}
                  <Button
                    variant="outline"
                    size="sm"
                    onclick={() => setActiveExample(tab, ex.id)}
                    class="text-xs"
                  >
                    <span class="size-1.5 rounded-full bg-amber-400"></span>
                    <span class="font-medium truncate max-w-[140px]">{ex.name}</span>
                    <span class="font-mono text-10 text-ink-faint">({ex.status})</span>
                  </Button>
                {/each}
              </div>
            </div>
          {/if}
        {/if}
      </div>
    {/if}
  {/if}
</section>
