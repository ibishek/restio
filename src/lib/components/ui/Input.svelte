<script lang="ts">
  import { Input } from "bits-ui";
  import { onMount } from "svelte";
  import { cn } from "#lib/utils/cn";

  let {
    ref = $bindable(null),
    value = $bindable(),
    selectOnMount,
    oninput,
    variant,
    class: cls,
    ...props
  }: Omit<Input.RootProps, "value" | "oninput"> & {
    value?: string | number;
    variant?: "field";
    selectOnMount?: boolean;
    oninput?: (input: HTMLInputElement) => void;
  } = $props();

  const classes = $derived(
    cn(
      variant === "field" &&
        "rounded-md border border-line bg-panel px-2 text-ink focus:border-brand focus:outline-none",
      cls,
    ),
  );
  onMount(() => {
    if (selectOnMount) {
      ref?.focus();
      ref?.select();
    }
  });
</script>

{#if props.type === "file"}
  <input {...props} class={classes} type="file" bind:this={ref} />
{:else if props.type === "number"}
  <input {...props} class={classes} type="number" bind:this={ref} bind:value />
{:else}
  <Input.Root
    {...props}
    class={classes}
    bind:ref
    value={String(value ?? "")}
    onValueChange={(next) => {
      value = next;
      if (ref) oninput?.(ref);
    }}
  />
{/if}
