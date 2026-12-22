<script lang="ts">
  import { methodColor } from "./state.svelte";

  let { method }: { method: string } = $props();
</script>

<span class="inline-flex h-5 min-w-10 shrink-0 items-center justify-center rounded-[5px] bg-current/10 px-1.5 font-mono text-[10px] font-bold tracking-wide {methodColor(method)}">
  {method}
</span>
