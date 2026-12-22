<script lang="ts" generics="T extends string">
  import { RadioGroup } from "bits-ui";
  let {
    label,
    options,
    value = $bindable(),
    onChange,
  }: {
    label: string;
    options: readonly { id: T; label: string; disabled?: boolean; marked?: boolean }[];
    value: T;
    onChange?: (value: T) => void;
  } = $props();

  function select(id: string) {
    const option = options.find((item) => item.id === id);
    if (option) {
      value = option.id;
      onChange?.(value);
    }
  }
</script>

<RadioGroup.Root
  orientation="horizontal"
  aria-label={label}
  {value}
  onValueChange={select}
  class="flex flex-wrap items-center gap-1"
>
  {#each options as option (option.id)}
    <RadioGroup.Item
      disabled={option.disabled}
      value={option.id}
      class="rounded-md border border-line px-2.5 py-1 text-xs font-medium text-ink-muted transition-colors hover:border-line-strong aria-checked:border-brand aria-checked:bg-brand aria-checked:text-slate-950"
      >{option.label}{#if option.marked}<span class="ml-1 inline-block size-1.5 rounded-full bg-current"
        ></span>{/if}</RadioGroup.Item
    >
  {/each}
</RadioGroup.Root>
