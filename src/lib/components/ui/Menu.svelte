<script lang="ts">
  import { DropdownMenu } from "bits-ui";
  import type { Snippet } from "svelte";
  let {
    open = $bindable(false),
    trigger,
    children,
    class: cls,
    align = "start",
    width = "w-56",
    title,
    label,
  }: {
    open?: boolean;
    trigger: Snippet;
    children: Snippet;
    class: string;
    align?: "start" | "end";
    width?: string;
    title?: string;
    label?: string;
  } = $props();
</script>

<DropdownMenu.Root bind:open>
  <DropdownMenu.Trigger class={cls} {title} aria-label={label}>
    {@render trigger()}
  </DropdownMenu.Trigger>
  <DropdownMenu.Portal>
    <DropdownMenu.Content
      {align}
      sideOffset={5}
      collisionPadding={8}
      class="z-50 max-h-[var(--bits-dropdown-menu-content-available-height)] overflow-y-auto rounded-lg border border-line bg-panel p-1 text-sm shadow-xl shadow-black/40 {width}"
    >
      {@render children()}
    </DropdownMenu.Content>
  </DropdownMenu.Portal>
</DropdownMenu.Root>
