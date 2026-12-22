<script lang="ts">
  import { Select } from "bits-ui";
  import Icon from "./Icon.svelte";

  let {
    id,
    label,
    value = $bindable(""),
    options,
    class: cls,
  }: {
    id?: string;
    label?: string;
    value?: string;
    options: { value: string; label: string }[];
    class?: string;
  } = $props();
</script>

<Select.Root type="single" bind:value items={options}>
  <Select.Trigger
    {id}
    aria-label={label}
    class="flex items-center justify-between gap-2 rounded-md border border-line bg-panel px-2 text-xs text-ink focus:border-brand {cls ??
      ''}"
  >
    {options.find((option) => option.value === value)?.label}
    <Icon name="chevron-down" size={12} />
  </Select.Trigger>
  <Select.Portal>
    <Select.Content
      sideOffset={4}
      class="z-overlay min-w-[var(--bits-select-anchor-width)] rounded-md border border-line bg-panel p-1 text-xs text-ink shadow-lg"
    >
      <Select.Viewport class="max-h-64 overflow-y-auto">
        {#each options as option (option.value)}
          <Select.Item
            {...option}
            class="cursor-pointer rounded px-2 py-1.5 outline-none data-highlighted:bg-panel-2 data-selected:text-brand"
            >{option.label}</Select.Item
          >
        {/each}
      </Select.Viewport>
    </Select.Content>
  </Select.Portal>
</Select.Root>
