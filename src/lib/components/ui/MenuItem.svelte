<script lang="ts">
  import { DropdownMenu } from "bits-ui";
  import { cn } from "#lib/utils/cn";
  let { class: cls, ...props }: DropdownMenu.ItemProps = $props();
</script>

<DropdownMenu.Item
  {...props}
  class={cn(
    "flex cursor-pointer items-center gap-2 rounded-md px-2 py-1.5 text-ink-muted outline-none transition-colors data-highlighted:bg-panel-2 data-highlighted:text-ink data-disabled:pointer-events-none data-disabled:opacity-50",
    cls,
  )}
/>
