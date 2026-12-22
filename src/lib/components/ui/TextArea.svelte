<script lang="ts">
  import { Textarea } from "bits-ui";
  import { cn } from "#lib/utils/cn";
  let { value = $bindable(""), class: cls, ...props }: Textarea.RootProps = $props();
</script>

<Textarea.Root
  bind:value
  {...props}
  class={cn(
    "resize-none rounded-lg border border-line bg-panel-2/60 p-3 font-mono text-13 leading-relaxed text-ink placeholder:text-ink-faint focus:border-brand/60 focus:outline-none",
    cls,
  )}
/>
