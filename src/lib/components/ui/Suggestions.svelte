<script lang="ts" generics="T">
  import { Command, Portal } from "bits-ui";
  import type { Snippet } from "svelte";
  let {
    label,
    items,
    index = $bindable(),
    left,
    top,
    width,
    onSelect,
    children,
  }: {
    label: string;
    items: T[];
    index: number;
    left: number;
    top: number;
    width: number;
    onSelect: (item: T) => void;
    children: Snippet<[T]>;
  } = $props();
</script>

<Portal>
  <Command.Root
    {label}
    shouldFilter={false}
    value={String(index)}
    onValueChange={(value) => {
      if (value) index = Number(value);
    }}
    style="position: fixed; left: {left}px; top: {top}px; min-width: {width}px;"
    class="z-overlay max-w-[440px] overflow-hidden rounded-lg border border-line bg-panel shadow-xl"
  >
    <Command.List aria-label={label} class="max-h-56 overflow-y-auto py-1">
      <Command.Viewport>
        {#each items as item, i (i)}
          <Command.Item
            value={String(i)}
            onmousedown={(e) => e.preventDefault()}
            onSelect={() => onSelect(item)}
            class="flex cursor-pointer items-center justify-between gap-3 px-3 py-1.5 font-mono text-xs text-ink-muted aria-selected:bg-panel-2 aria-selected:text-ink"
          >
            {@render children(item)}
          </Command.Item>
        {/each}
      </Command.Viewport>
    </Command.List>
  </Command.Root>
</Portal>
