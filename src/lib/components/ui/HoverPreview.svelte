<script lang="ts">
  import { Tooltip } from "bits-ui";
  import type { Snippet } from "svelte";
  let { x, y, children }: { x: number; y: number; children: Snippet } = $props();
</script>

<Tooltip.Provider>
  <Tooltip.Root open>
    <Tooltip.Portal>
      <Tooltip.ContentStatic
        style="position: fixed; left: {x}px; top: {y}px;"
        class="pointer-events-none z-overlay flex max-w-sm flex-col gap-1.5 rounded-lg border border-line bg-panel p-2.5 font-mono text-xs shadow-xl shadow-black/50"
      >
        {@render children()}
      </Tooltip.ContentStatic>
    </Tooltip.Portal>
  </Tooltip.Root>
</Tooltip.Provider>
