<script lang="ts">
  import { onDestroy } from "svelte";
  import { Button } from "./button";
  import Icon from "./Icon.svelte";
  import { toast } from "./toasts.svelte";

  let { text, class: cls = "", message }: { text: string; class?: string; message?: string } = $props();
  let copied = $state(false);
  let timer: ReturnType<typeof setTimeout>;
  onDestroy(() => clearTimeout(timer));

  async function copy() {
    try {
      await navigator.clipboard.writeText(text);
      copied = true;
      clearTimeout(timer);
      timer = setTimeout(() => (copied = false), 1400);
      if (message) toast.info(message);
    } catch {
      toast.error("Could not copy to clipboard");
    }
  }
</script>

<Button
  variant="outline"
  size="sm"
  onclick={copy}
  disabled={!text}
  class={[cls, "text-xs", copied && "text-brand border-brand"]}
>
  <Icon name={copied ? "check" : "copy"} size={13} />
  {copied ? "Copied" : "Copy"}
</Button>
