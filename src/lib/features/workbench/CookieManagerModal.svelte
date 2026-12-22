<script lang="ts">
  import { Checkbox, FieldLabel, Input, Modal, Select } from "#lib/components/ui/controls";
  import { Button } from "#lib/components/ui/button";
  import Icon from "#lib/components/ui/Icon.svelte";
  import type { Cookie } from "#lib/types";
  import { getCookies, saveCookie, deleteCookie, clearCookies } from "#lib/ipc";
  import { wb } from "./state.svelte";

  let { open = $bindable(false) }: { open?: boolean } = $props();

  let cookies = $state<Cookie[]>([]);
  let loading = $state(false);
  let filter = $state("");
  let selectedDomain = $state<string | null>(null);

  // Add Cookie form state
  let addingCookie = $state(false);
  let newName = $state("");
  let newValue = $state("");
  let newDomain = $state("");
  let newPath = $state("/");
  let newHttpOnly = $state(false);
  let newSecure = $state(false);
  let newSameSite = $state("");

  async function load() {
    loading = true;
    try {
      cookies = await getCookies();
      if (!selectedDomain && domains.length > 0) {
        selectedDomain = domains[0];
      }
    } catch (err) {
      console.error("Failed to load cookies", err);
    } finally {
      loading = false;
    }
  }

  $effect(() => {
    if (open) {
      load();
    }
  });

  const domains = $derived.by(() => {
    const set = new Set<string>();
    for (const c of cookies) {
      if (c.domain) set.add(c.domain);
    }
    return Array.from(set).toSorted();
  });

  const domainCounts = $derived.by(() => {
    const map = new Map<string, number>();
    for (const c of cookies) {
      map.set(c.domain, (map.get(c.domain) ?? 0) + 1);
    }
    return map;
  });

  const displayedCookies = $derived.by(() => {
    let list = cookies;
    if (selectedDomain) {
      list = list.filter((c) => c.domain === selectedDomain);
    }
    const q = filter.trim().toLowerCase();
    if (!q) return list;
    return list.filter(
      (c) =>
        c.name.toLowerCase().includes(q) ||
        c.value.toLowerCase().includes(q) ||
        c.domain.toLowerCase().includes(q) ||
        c.path.toLowerCase().includes(q),
    );
  });

  function close() {
    open = false;
    addingCookie = false;
  }

  async function handleDelete(id: string) {
    await deleteCookie(id);
    cookies = cookies.filter((c) => c.id !== id);
    if (selectedDomain && !cookies.some((c) => c.domain === selectedDomain)) {
      selectedDomain = domains[0] ?? null;
    }
  }

  async function handleClearDomain(dom: string) {
    if (!confirm(`Are you sure you want to clear all cookies for ${dom}?`)) return;
    await clearCookies(dom);
    cookies = cookies.filter((c) => c.domain !== dom);
    selectedDomain = domains[0] ?? null;
  }

  async function handleClearAll() {
    if (!confirm("Are you sure you want to purge all cookies for this entire workspace?")) return;
    await clearCookies();
    cookies = [];
    selectedDomain = null;
  }

  async function handleSaveNew() {
    if (!newName.trim() || !newDomain.trim()) return;
    const cookie: Cookie = {
      id: `ck-${Date.now()}`,
      workspaceId: wb.activeWorkspaceId ?? "default",
      domain: newDomain.trim().toLowerCase(),
      path: newPath.trim() || "/",
      name: newName.trim(),
      value: newValue,
      hostOnly: true,
      httpOnly: newHttpOnly,
      secure: newSecure,
      sameSite: newSameSite,
      createdAt: Math.floor(Date.now() / 1000),
    };
    await saveCookie(cookie);
    await load();
    selectedDomain = cookie.domain;
    addingCookie = false;
    newName = "";
    newValue = "";
  }

  function startAddCookie() {
    newDomain = selectedDomain || "localhost";
    newPath = "/";
    newName = "";
    newValue = "";
    newHttpOnly = false;
    newSecure = false;
    newSameSite = "";
    addingCookie = true;
  }
</script>

{#if open}
  <Modal
    onclose={close}
    label="Cookie manager"
    class="flex h-[80vh] max-w-4xl flex-col animate-in fade-in zoom-in-95 duration-100"
  >
    <!-- Dialog Header -->
    <div class="flex items-center justify-between border-b border-line px-5 py-3.5 bg-panel-2">
      <div class="flex items-center gap-2.5">
        <span class="text-base">🍪</span>
        <div>
          <h2 class="text-sm font-semibold text-ink">Cookie Jar & Session Manager</h2>
          <p class="text-xs text-ink-faint">
            Persisted per-workspace in SQLite. Automatically matches outbound domain requests.
          </p>
        </div>
      </div>
      <div class="flex items-center gap-2">
        {#if cookies.length > 0}
          <Button variant="destructive" size="sm" onclick={handleClearAll} class="text-xs">
            Purge All Cookies
          </Button>
        {/if}
        <Button
          variant="ghost"
          size="icon-xs"
          onclick={close}
          class="text-ink-muted"
          aria-label="Close dialog"
        >
          <Icon name="x" class="size-4" />
        </Button>
      </div>
    </div>

    <!-- Split body -->
    <div class="flex flex-1 min-h-0 divide-x divide-line">
      <!-- Domains Sidebar -->
      <div class="w-56 shrink-0 flex flex-col bg-panel-2/50 overflow-y-auto p-3 space-y-1">
        <div
          class="flex items-center justify-between px-2 py-1 text-10 font-semibold uppercase tracking-wider text-ink-faint"
        >
          <span>Domains ({domains.length})</span>
          <Button
            variant="ghost"
            size="compact"
            onclick={startAddCookie}
            class="text-ink-muted hover:text-ink font-normal text-xs transition-colors"
            title="Add Cookie"
          >
            + Add
          </Button>
        </div>

        {#if domains.length === 0}
          <div class="p-3 text-center text-xs text-ink-faint">No cookies saved.</div>
        {:else}
          <Button
            variant="row"
            size="row"
            onclick={() => (selectedDomain = null)}
            class="flex w-full items-center justify-between rounded-md px-2.5 py-1.5 text-xs font-medium text-left transition-colors {selectedDomain ===
            null
              ? 'bg-brand/15 text-brand'
              : 'text-ink hover:bg-hover'}"
          >
            <span class="truncate">All Domains</span>
            <span class="rounded bg-panel px-1.5 py-0.2 text-10 text-ink-faint font-mono">
              {cookies.length}
            </span>
          </Button>

          {#each domains as dom}
            <Button
              variant="row"
              size="row"
              onclick={() => (selectedDomain = dom)}
              class="flex w-full items-center justify-between rounded-md px-2.5 py-1.5 text-xs font-medium text-left transition-colors {selectedDomain ===
              dom
                ? 'bg-brand/15 text-brand'
                : 'text-ink hover:bg-hover'}"
            >
              <span class="truncate font-mono">{dom}</span>
              <span class="rounded bg-panel px-1.5 py-0.2 text-10 text-ink-faint font-mono">
                {domainCounts.get(dom) ?? 0}
              </span>
            </Button>
          {/each}
        {/if}
      </div>

      <!-- Cookies Main Area -->
      <div class="flex flex-1 flex-col min-w-0 bg-panel overflow-hidden">
        <!-- Main top bar -->
        <div class="flex items-center justify-between border-b border-line px-4 py-2.5 bg-panel-2/30 gap-3">
          <div class="flex items-center gap-2">
            <span class="text-xs font-semibold text-ink font-mono">
              {selectedDomain ? selectedDomain : "All Domains"}
            </span>
            <span class="text-xs text-ink-faint">
              ({displayedCookies.length}
              {displayedCookies.length === 1 ? "cookie" : "cookies"})
            </span>
          </div>

          <div class="flex items-center gap-2">
            <Input
              type="search"
              placeholder="Search cookies..."
              bind:value={filter}
              class="h-7 w-48 rounded border border-line bg-panel-2 px-2 text-xs text-ink placeholder:text-ink-faint focus:border-brand focus:outline-none"
            />
            <Button variant="outline" size="sm" onclick={startAddCookie} class="text-xs">+ Add Cookie</Button>
            {#if selectedDomain}
              <Button
                variant="destructive"
                size="sm"
                onclick={() => handleClearDomain(selectedDomain!)}
                class="text-xs text-ink-faint"
                title="Clear all cookies for {selectedDomain}"
              >
                Clear Domain
              </Button>
            {/if}
          </div>
        </div>

        <!-- Add Cookie drawer/form -->
        {#if addingCookie}
          <div class="border-b border-line bg-panel-2/40 p-4 space-y-3">
            <div class="flex items-center justify-between">
              <h3 class="text-xs font-semibold text-ink">Add Cookie</h3>
              <Button
                variant="ghost"
                size="compact"
                onclick={() => (addingCookie = false)}
                class="text-xs text-ink-faint hover:text-ink"
              >
                Cancel
              </Button>
            </div>
            <div class="grid grid-cols-2 gap-3 text-xs">
              <div>
                <FieldLabel for="c-name" class="block font-medium text-ink-faint mb-1">Name</FieldLabel>
                <Input
                  id="c-name"
                  type="text"
                  bind:value={newName}
                  placeholder="session_id"
                  variant="field"
                  class="h-7 w-full font-mono"
                />
              </div>
              <div>
                <FieldLabel for="c-val" class="block font-medium text-ink-faint mb-1">Value</FieldLabel>
                <Input
                  id="c-val"
                  type="text"
                  bind:value={newValue}
                  placeholder="token_value"
                  variant="field"
                  class="h-7 w-full font-mono"
                />
              </div>
              <div>
                <FieldLabel for="c-dom" class="block font-medium text-ink-faint mb-1">Domain</FieldLabel>
                <Input
                  id="c-dom"
                  type="text"
                  bind:value={newDomain}
                  placeholder="example.com"
                  variant="field"
                  class="h-7 w-full font-mono"
                />
              </div>
              <div>
                <FieldLabel for="c-path" class="block font-medium text-ink-faint mb-1">Path</FieldLabel>
                <Input
                  id="c-path"
                  type="text"
                  bind:value={newPath}
                  placeholder="/"
                  variant="field"
                  class="h-7 w-full font-mono"
                />
              </div>
            </div>

            <div class="flex items-center justify-between pt-1">
              <div class="flex items-center gap-4 text-xs text-ink">
                <FieldLabel class="flex items-center gap-1.5 cursor-pointer">
                  <Checkbox bind:checked={newHttpOnly} />
                  <span>HttpOnly</span>
                </FieldLabel>
                <FieldLabel class="flex items-center gap-1.5 cursor-pointer">
                  <Checkbox bind:checked={newSecure} />
                  <span>Secure</span>
                </FieldLabel>
                <div class="flex items-center gap-1.5">
                  <span class="text-ink-faint">SameSite:</span>
                  <Select
                    label="SameSite"
                    bind:value={newSameSite}
                    class="h-6"
                    options={["", "Lax", "Strict", "None"].map((value) => ({
                      value,
                      label: value || "Default",
                    }))}
                  />
                </div>
              </div>

              <Button
                variant="outline"
                size="sm"
                onclick={handleSaveNew}
                disabled={!newName.trim() || !newDomain.trim()}
                class="text-xs"
              >
                Save Cookie
              </Button>
            </div>
          </div>
        {/if}

        <!-- Cookie Table -->
        <div class="flex-1 overflow-y-auto">
          {#if displayedCookies.length === 0}
            <div class="flex flex-col items-center justify-center py-16 text-center">
              <span class="text-2xl mb-1">🍪</span>
              <p class="text-xs font-medium text-ink">No cookies found</p>
              <p class="mt-0.5 text-xs text-ink-faint">
                {cookies.length === 0
                  ? "Send a request that sets a cookie or click + Add Cookie above."
                  : "No cookies match your current filter."}
              </p>
            </div>
          {:else}
            <table class="w-full text-left text-xs">
              <thead class="sticky top-0 z-10 border-b border-line bg-panel-2 font-medium text-ink-muted">
                <tr>
                  <th class="px-4 py-2">Name</th>
                  <th class="px-4 py-2">Value</th>
                  <th class="px-4 py-2">Domain</th>
                  <th class="px-4 py-2">Path</th>
                  <th class="px-4 py-2">Attributes</th>
                  <th class="px-4 py-2 text-right">Action</th>
                </tr>
              </thead>
              <tbody class="divide-y divide-line bg-panel">
                {#each displayedCookies as c (c.id)}
                  <tr class="hover:bg-hover/50 transition-colors group">
                    <td class="px-4 py-2 font-mono font-medium text-ink">
                      {c.name}
                    </td>
                    <td class="px-4 py-2 font-mono text-ink-muted max-w-xs truncate" title={c.value}>
                      <div class="flex items-center gap-1.5">
                        <span class="truncate">{c.value}</span>
                        <Button
                          variant="ghost"
                          size="compact"
                          onclick={() => navigator.clipboard.writeText(c.value)}
                          class="opacity-0 group-hover:opacity-100 text-10 text-ink-faint hover:text-ink px-1 rounded transition-opacity"
                          title="Copy value"
                        >
                          📋
                        </Button>
                      </div>
                    </td>
                    <td class="px-4 py-2 font-mono text-ink-muted">{c.domain}</td>
                    <td class="px-4 py-2 font-mono text-ink-muted">{c.path}</td>
                    <td class="px-4 py-2 whitespace-nowrap">
                      <div class="inline-flex items-center gap-1">
                        {#if c.httpOnly}
                          <span
                            class="rounded bg-amber-500/15 px-1.5 py-0.2 text-10 font-medium text-amber-400"
                          >
                            HttpOnly
                          </span>
                        {/if}
                        {#if c.secure}
                          <span
                            class="rounded bg-emerald-500/15 px-1.5 py-0.2 text-10 font-medium text-emerald-400"
                          >
                            Secure
                          </span>
                        {/if}
                        {#if c.sameSite}
                          <span class="rounded bg-sky-500/15 px-1.5 py-0.2 text-10 font-medium text-sky-400">
                            {c.sameSite}
                          </span>
                        {/if}
                      </div>
                    </td>
                    <td class="px-4 py-2 text-right">
                      <Button
                        variant="ghost"
                        size="icon-xs"
                        onclick={() => handleDelete(c.id)}
                        class="text-ink-faint"
                        title="Delete cookie"
                      >
                        <Icon name="trash" class="size-3.5" />
                      </Button>
                    </td>
                  </tr>
                {/each}
              </tbody>
            </table>
          {/if}
        </div>
      </div>
    </div>
  </Modal>
{/if}
