<script lang="ts">
  import { Checkbox, ChoiceGroup, FieldLabel, Input, Modal, Select } from "#lib/components/ui/controls";
  import { Button } from "#lib/components/ui/button";
  import Icon from "#lib/components/ui/Icon.svelte";
  import { scriptTrust } from "./stores/scriptTrust.svelte";
  import { humanMs } from "#lib/utils/format";
  import {
    runnerState,
    closeRunner,
    startRunner,
    cancelRunner,
    toggleRunnerItem,
    toggleAllRunnerItems,
    moveRunnerItem,
    getRunnerSummary,
    exportRunnerReport,
    methodColor,
    statusTone,
    wb,
    composePath,
  } from "./state.svelte";

  let viewMode = $state<"config" | "results">("config");
  let expandedStep = $state<number | null>(null);

  // Automatically switch to results view once runner starts
  $effect(() => {
    if (runnerState.running) {
      viewMode = "results";
    }
  });

  const enabledItems = $derived(runnerState.items.filter((i) => i.enabled));
  const totalStepsExpected = $derived(enabledItems.length * runnerState.config.iterations);
  const summary = $derived(getRunnerSummary());
  const progressPercent = $derived(
    totalStepsExpected > 0
      ? Math.min(100, Math.round((runnerState.results.length / totalStepsExpected) * 100))
      : 0,
  );

  function toggleAccordion(stepIndex: number) {
    expandedStep = expandedStep === stepIndex ? null : stepIndex;
  }
</script>

{#if runnerState.open}
  <Modal
    onclose={closeRunner}
    dismissible={!runnerState.running && !scriptTrust.review}
    label="Collection Runner"
    class="flex max-h-[92vh] max-w-4xl flex-col"
  >
    <!-- Dialog Header -->
    <div class="flex items-center justify-between border-b border-line px-5 py-3.5">
      <div class="flex items-center gap-3">
        <span class="grid size-8 place-items-center rounded-lg border border-line bg-panel-2 text-ink-muted">
          <Icon name={runnerState.isCollection ? "layers" : "folder"} size={16} />
        </span>
        <div>
          <h2 class="text-sm font-semibold text-ink">
            Runner — {runnerState.containerName}
          </h2>
          <p class="text-11 text-ink-faint">Automated multi-request execution & test suite</p>
        </div>
      </div>

      <div class="flex items-center gap-2">
        <!-- View switcher when results exist -->
        {#if runnerState.results.length > 0 || runnerState.running}
          <ChoiceGroup
            label="Runner view"
            bind:value={viewMode}
            options={[
              { id: "config", label: "Configure", disabled: runnerState.running },
              { id: "results", label: `Results (${runnerState.results.length})` },
            ]}
          />
        {/if}

        <Button
          variant="ghost"
          size="icon-sm"
          onclick={closeRunner}
          disabled={runnerState.running}
          class="text-ink-faint"
          aria-label="Close runner"
        >
          <Icon name="x" size={16} />
        </Button>
      </div>
    </div>

    <!-- Dialog Body -->
    <div class="flex min-h-0 flex-1 flex-col overflow-y-auto">
      {#if viewMode === "config"}
        <!-- CONFIGURATION VIEW -->
        <div class="space-y-5 p-5">
          <!-- Settings Bar -->
          <div class="grid grid-cols-1 gap-4 rounded-xl border border-line bg-panel-2/30 p-4 sm:grid-cols-3">
            <!-- Environment picker -->
            <div>
              <FieldLabel for="runner-env" class="block text-xs font-medium text-ink-muted"
                >Environment</FieldLabel
              >
              <Select
                id="runner-env"
                class="mt-1.5 h-8 w-full"
                bind:value={
                  () => runnerState.config.envId ?? "", (v) => (runnerState.config.envId = v || null)
                }
                options={[
                  { value: "", label: "No environment" },
                  ...wb.environments.map((env) => ({ value: env.id, label: env.name })),
                ]}
              />
            </div>

            <!-- Iterations -->
            <div>
              <FieldLabel for="runner-iterations" class="block text-xs font-medium text-ink-muted"
                >Iterations</FieldLabel
              >
              <Input
                id="runner-iterations"
                type="number"
                min="1"
                max="100"
                bind:value={runnerState.config.iterations}
                variant="field"
                class="mt-1.5 h-8 w-full font-mono text-xs"
              />
            </div>

            <!-- Delay (ms) -->
            <div>
              <FieldLabel for="runner-delay" class="block text-xs font-medium text-ink-muted"
                >Delay between calls (ms)</FieldLabel
              >
              <Input
                id="runner-delay"
                type="number"
                min="0"
                step="50"
                max="60000"
                placeholder="0"
                bind:value={runnerState.config.delayMs}
                variant="field"
                class="mt-1.5 h-8 w-full font-mono text-xs"
              />
            </div>

            <!-- Toggles -->
            <div class="col-span-full flex flex-wrap items-center gap-6 pt-1 text-xs">
              <FieldLabel class="flex items-center gap-2 cursor-pointer text-ink">
                <Checkbox bind:checked={runnerState.config.stopOnFailure} />
                <span>Stop run on first failed test or error</span>
              </FieldLabel>

              <FieldLabel class="flex items-center gap-2 cursor-pointer text-ink">
                <Checkbox bind:checked={runnerState.config.persistVariables} />
                <span>Persist variables updated by <code>rio.setEnv()</code></span>
              </FieldLabel>
            </div>
          </div>

          <!-- Queue Selection -->
          <div class="space-y-2">
            <div class="flex items-center justify-between">
              <div class="flex items-center gap-2">
                <h3 class="text-xs font-semibold uppercase tracking-wide text-ink-muted">Execution Queue</h3>
                <span
                  class="rounded-full bg-panel-2 px-2 py-0.5 text-10 font-medium tabular-nums text-ink-muted"
                >
                  {enabledItems.length} of {runnerState.items.length} selected
                </span>
              </div>

              <div class="flex items-center gap-2 text-xs">
                <Button
                  variant="ghost"
                  size="compact"
                  onclick={() => toggleAllRunnerItems(true)}
                  class="rounded px-2 py-1 text-ink-muted transition-colors hover:bg-panel-2 hover:text-ink"
                >
                  Select all
                </Button>
                <span class="text-ink-faint">·</span>
                <Button
                  variant="ghost"
                  size="compact"
                  onclick={() => toggleAllRunnerItems(false)}
                  class="rounded px-2 py-1 text-ink-muted transition-colors hover:bg-panel-2 hover:text-ink"
                >
                  Deselect all
                </Button>
              </div>
            </div>

            <!-- Reorderable List of Requests -->
            <div class="overflow-hidden rounded-lg border border-line bg-panel">
              {#if runnerState.items.length === 0}
                <div class="p-8 text-center text-xs text-ink-faint">No requests found in this container.</div>
              {:else}
                <div class="divide-y divide-line/60">
                  {#each runnerState.items as item, index (item.id)}
                    <div
                      class="flex items-center gap-3 px-3.5 py-2.5 transition-colors hover:bg-panel-2/40 {item.enabled
                        ? ''
                        : 'opacity-50'}"
                    >
                      <!-- Order buttons -->
                      <div class="flex items-center gap-0.5 text-ink-faint">
                        <Button
                          variant="ghost"
                          size="icon-xs"
                          disabled={index === 0}
                          onclick={() => moveRunnerItem(index, index - 1)}
                          title="Move up"
                        >
                          <span class="text-10">▲</span>
                        </Button>
                        <Button
                          variant="ghost"
                          size="icon-xs"
                          disabled={index === runnerState.items.length - 1}
                          onclick={() => moveRunnerItem(index, index + 1)}
                          title="Move down"
                        >
                          <span class="text-10">▼</span>
                        </Button>
                      </div>

                      <!-- Checkbox -->
                      <Checkbox
                        checked={item.enabled}
                        onCheckedChange={() => toggleRunnerItem(item.id)}
                        aria-label="Toggle request"
                      />

                      <!-- Method badge -->
                      <span class="w-14 font-mono text-xs font-bold {methodColor(item.request.method)}">
                        {item.request.method}
                      </span>

                      <!-- Name and URL -->
                      <div class="min-w-0 flex-1 truncate">
                        <span class="text-xs font-medium text-ink"
                          >{item.request.name || "Untitled Request"}</span
                        >
                        <span class="ml-2 font-mono text-11 text-ink-faint break-all">
                          {composePath(item.request.url, item.location)}
                        </span>
                      </div>

                      <!-- Script indicators -->
                      <div class="flex items-center gap-1.5 shrink-0 text-10">
                        {#if item.request.preRequestScript?.trim()}
                          <span
                            class="rounded bg-sky-500/10 px-1.5 py-0.5 font-medium text-sky-400"
                            title="Pre-request script configured"
                          >
                            pre
                          </span>
                        {/if}
                        {#if item.request.testScript?.trim()}
                          <span
                            class="rounded bg-emerald-500/10 px-1.5 py-0.5 font-medium text-emerald-400"
                            title="Test script configured"
                          >
                            test
                          </span>
                        {/if}
                      </div>
                    </div>
                  {/each}
                </div>
              {/if}
            </div>
          </div>
        </div>
      {:else}
        <!-- RESULTS VIEW -->
        <div class="space-y-4 p-5">
          <!-- Progress Bar -->
          <div class="space-y-1.5">
            <div class="flex items-center justify-between text-xs font-medium">
              <div class="flex items-center gap-2">
                {#if runnerState.running}
                  <span class="size-3 animate-spin rounded-full border-2 border-brand/30 border-t-brand"
                  ></span>
                  <span class="text-brand">Running ({runnerState.results.length}/{totalStepsExpected})</span>
                {:else if runnerState.cancelled}
                  <span class="flex items-center gap-1 text-warn">
                    <Icon name="alert-triangle" size={13} />
                    Run cancelled
                  </span>
                {:else if summary.failedTests > 0}
                  <span class="flex items-center gap-1 text-rose-400">
                    <Icon name="x" size={13} />
                    Completed with failures
                  </span>
                {:else}
                  <span class="flex items-center gap-1 text-emerald-400">
                    <Icon name="check" size={13} />
                    Completed successfully
                  </span>
                {/if}
              </div>
              <span class="font-mono text-ink-muted">{progressPercent}%</span>
            </div>

            <div class="h-1.5 w-full overflow-hidden rounded-full bg-panel-2">
              <div
                class="h-full rounded-full transition-all duration-200 {summary.failedTests > 0
                  ? 'bg-rose-500'
                  : 'bg-brand'}"
                style="width: {progressPercent}%"
              ></div>
            </div>
          </div>

          <!-- KPI Metric Cards -->
          <div class="grid grid-cols-2 gap-3 sm:grid-cols-4">
            <!-- Requests Card -->
            <div class="rounded-lg border border-line bg-panel-2/40 p-3">
              <span class="text-10 font-semibold uppercase tracking-wide text-ink-faint">Requests Run</span>
              <p class="mt-1 font-mono text-base font-bold text-ink">
                {summary.completedRequests}
                <span class="text-xs font-normal text-ink-muted">/ {totalStepsExpected}</span>
              </p>
            </div>

            <!-- Tests Card -->
            <div class="rounded-lg border border-line bg-panel-2/40 p-3">
              <span class="text-10 font-semibold uppercase tracking-wide text-ink-faint">Tests Result</span>
              <p class="mt-1 font-mono text-base font-bold">
                <span class="text-emerald-400">{summary.passedTests} passed</span>
                {#if summary.failedTests > 0}
                  <span class="text-rose-400 text-xs font-normal ml-1">/ {summary.failedTests} failed</span>
                {/if}
              </p>
            </div>

            <!-- Total Duration Card -->
            <div class="rounded-lg border border-line bg-panel-2/40 p-3">
              <span class="text-10 font-semibold uppercase tracking-wide text-ink-faint">Total Duration</span>
              <p class="mt-1 font-mono text-base font-bold text-ink">
                {humanMs(summary.totalDurationMs)}
              </p>
            </div>

            <!-- Avg Latency Card -->
            <div class="rounded-lg border border-line bg-panel-2/40 p-3">
              <span class="text-10 font-semibold uppercase tracking-wide text-ink-faint">Avg Latency</span>
              <p class="mt-1 font-mono text-base font-bold text-ink">
                {summary.avgTimeMs} <span class="text-xs font-normal text-ink-muted">ms</span>
              </p>
            </div>
          </div>

          <!-- Execution Steps Feed -->
          <div class="space-y-2">
            <h3 class="text-xs font-semibold uppercase tracking-wide text-ink-muted">
              Run Steps ({runnerState.results.length})
            </h3>

            <div class="divide-y divide-line/60 overflow-hidden rounded-lg border border-line bg-panel">
              {#if runnerState.results.length === 0}
                <div class="p-8 text-center text-xs text-ink-faint">
                  No results yet. Click "Start Run" to begin testing.
                </div>
              {:else}
                {#each runnerState.results as step (step.stepIndex)}
                  {@const isExpanded = expandedStep === step.stepIndex}
                  <div class="transition-colors hover:bg-panel-2/30">
                    <Button
                      variant="row"
                      size="row"
                      onclick={() => toggleAccordion(step.stepIndex)}
                      class="flex w-full items-center gap-3 px-3.5 py-2.5 text-left text-xs transition-colors"
                    >
                      <!-- Status Icon -->
                      <span
                        class="grid size-5 shrink-0 place-items-center rounded-full text-10 font-bold {step.passed
                          ? 'bg-emerald-500/20 text-emerald-400'
                          : 'bg-rose-500/20 text-rose-400'}"
                      >
                        <Icon name={step.passed ? "check" : "x"} size={11} />
                      </span>

                      <!-- Step index / Iteration -->
                      <span class="font-mono text-11 text-ink-faint">
                        #{step.stepIndex}
                        {#if runnerState.config.iterations > 1}
                          <span class="text-10 text-ink-muted">(Iter {step.iteration})</span>
                        {/if}
                      </span>

                      <!-- Method -->
                      <span class="w-14 font-mono font-bold {methodColor(step.method)}">
                        {step.method}
                      </span>

                      <!-- Request name and URL -->
                      <div class="min-w-0 flex-1 truncate">
                        <span class="font-medium text-ink">{step.requestName}</span>
                        <span class="ml-2 font-mono text-11 text-ink-faint break-all">{step.url}</span>
                      </div>

                      <!-- Status badge -->
                      {#if step.status}
                        <span class="font-mono font-semibold {statusTone(step.status)}">
                          {step.status}
                          {step.statusText}
                        </span>
                      {:else if step.error}
                        <span class="font-mono font-semibold text-danger">Error</span>
                      {/if}

                      <!-- Latency -->
                      {#if step.timeMs != null}
                        <span class="font-mono text-11 tabular-nums text-ink-muted">
                          {step.timeMs} ms
                        </span>
                      {/if}

                      <!-- Tests badge -->
                      {#if step.testResults.length > 0}
                        {@const passedTests = step.testResults.filter((t) => t.passed).length}
                        {@const totalTests = step.testResults.length}
                        <span
                          class="rounded-full px-2 py-0.5 text-10 font-semibold tabular-nums {passedTests ===
                          totalTests
                            ? 'bg-emerald-500/15 text-emerald-400'
                            : 'bg-rose-500/15 text-rose-400'}"
                        >
                          {passedTests}/{totalTests} tests
                        </span>
                      {/if}

                      <!-- Accordion chevron -->
                      <Icon
                        name="chevron-right"
                        size={13}
                        class="shrink-0 text-ink-faint transition-transform duration-150 {isExpanded
                          ? 'rotate-90'
                          : ''}"
                      />
                    </Button>

                    <!-- Expanded Details Drawer -->
                    {#if isExpanded}
                      <div class="space-y-2.5 border-t border-line/40 bg-canvas p-3.5 text-xs">
                        <!-- Error message if any -->
                        {#if step.error}
                          <div
                            class="rounded-md border border-danger/30 bg-danger/10 p-2.5 font-mono text-xs text-danger"
                          >
                            {step.error}
                          </div>
                        {/if}

                        <!-- Test assertions -->
                        {#if step.testResults.length > 0}
                          <div class="space-y-1.5">
                            <span class="text-10 font-semibold uppercase tracking-wide text-ink-faint">
                              Test Assertions ({step.testResults.length})
                            </span>
                            {#each step.testResults as t}
                              <div class="flex items-start gap-2">
                                {#if t.passed}
                                  <Icon name="check" size={13} class="mt-0.5 shrink-0 text-emerald-400" />
                                {:else}
                                  <Icon name="x" size={13} class="mt-0.5 shrink-0 text-rose-400" />
                                {/if}
                                <div class="min-w-0 flex-1">
                                  <span class={t.passed ? "text-ink" : "text-rose-300 font-medium"}>
                                    {t.name}
                                  </span>
                                  {#if !t.passed && t.error}
                                    <pre
                                      class="mt-1 rounded border border-rose-500/30 bg-background p-2 font-mono text-11 text-rose-300 whitespace-pre-wrap break-all">{t.error}</pre>
                                  {/if}
                                </div>
                              </div>
                            {/each}
                          </div>
                        {/if}

                        <!-- Console logs -->
                        {#if step.logs.length > 0}
                          <div class="space-y-1">
                            <span class="text-10 font-semibold uppercase tracking-wide text-ink-faint"
                              >Console Logs</span
                            >
                            <div
                              class="rounded border border-line bg-background p-2 font-mono text-11 text-ink-muted"
                            >
                              {#each step.logs as log}
                                <div>&gt; {log}</div>
                              {/each}
                            </div>
                          </div>
                        {/if}
                      </div>
                    {/if}
                  </div>
                {/each}
              {/if}
            </div>
          </div>
        </div>
      {/if}
    </div>

    <!-- Dialog Footer -->
    <div class="flex items-center justify-between border-t border-line bg-panel-2/50 px-5 py-3">
      {#if viewMode === "config"}
        <span class="text-xs text-ink-faint">
          {enabledItems.length}
          {enabledItems.length === 1 ? "request" : "requests"} queued
        </span>

        <div class="flex items-center gap-2">
          <Button variant="outline" size="sm" onclick={closeRunner} class="text-xs text-ink-muted">
            Close
          </Button>
          <Button
            variant="default"
            size="sm"
            onclick={startRunner}
            disabled={enabledItems.length === 0}
            class="text-xs"
          >
            <Icon name="send" size={14} />
            Start Run
          </Button>
        </div>
      {:else}
        <div class="flex items-center gap-2">
          {#if !runnerState.running && runnerState.results.length > 0}
            <Button variant="outline" size="sm" onclick={exportRunnerReport} class="text-xs text-ink-muted">
              <Icon name="download" size={13} />
              Export Report
            </Button>
          {/if}
        </div>

        <div class="flex items-center gap-2">
          {#if runnerState.running}
            <Button variant="destructive" size="sm" onclick={cancelRunner} class="text-xs">Cancel Run</Button>
          {:else}
            <Button
              variant="outline"
              size="sm"
              onclick={() => (viewMode = "config")}
              class="text-xs text-ink-muted"
            >
              Configure
            </Button>
            <Button variant="default" size="sm" onclick={startRunner} class="text-xs">
              <Icon name="send" size={14} />
              Run Again
            </Button>
          {/if}
        </div>
      {/if}
    </div>
  </Modal>
{/if}
