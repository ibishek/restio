<script lang="ts">
  import { Checkbox } from "bits-ui";
  import Icon from "./Icon.svelte";
  import { cn } from "#lib/utils/cn";

  let { checked = $bindable(), class: cls, ...props }: Checkbox.RootProps = $props();
</script>

<Checkbox.Root
  bind:checked={() => checked ?? false, (v) => (checked = v)}
  {...props}
  class={cn(
    "grid size-3.5 shrink-0 cursor-pointer place-items-center rounded border border-line-strong bg-panel focus-visible:ring-2 focus-visible:ring-brand data-[state=checked]:border-brand data-[state=checked]:bg-brand data-[state=checked]:text-slate-950",
    cls,
  )}
>
  {#if checked}<Icon name="check" size={12} />{/if}
</Checkbox.Root>
