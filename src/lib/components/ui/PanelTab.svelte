<script lang="ts">
  import { Tabs } from "bits-ui";
  import type { Snippet } from "svelte";
  let { value, children }: { value: string; children: Snippet } = $props();
</script>

<Tabs.Trigger
  {value}
  class="relative flex shrink-0 items-center gap-1.5 rounded-t-md px-2.5 py-2 text-13 font-medium text-ink-muted transition-colors hover:bg-panel-2/60 hover:text-ink focus-visible:-outline-offset-2 data-[state=active]:text-ink data-[state=active]:after:absolute data-[state=active]:after:inset-x-2 data-[state=active]:after:bottom-0 data-[state=active]:after:h-0.5 data-[state=active]:after:bg-brand @max-[480px]/request:px-1.5 @max-[480px]/request:text-xs"
>
  {@render children()}
</Tabs.Trigger>
