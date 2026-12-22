<script lang="ts">
  import { Dialog } from "bits-ui";
  import type { Snippet } from "svelte";
  import { cn } from "#lib/utils/cn";

  let {
    children,
    onclose,
    dismissible = true,
    label,
    class: cls,
    layer = "z-50",
    top = false,
  }: {
    children: Snippet;
    onclose: () => void;
    dismissible?: boolean;
    label?: string;
    class?: string;
    layer?: "z-50" | "z-nested" | "z-overlay";
    top?: boolean;
  } = $props();
</script>

<Dialog.Root
  open
  onOpenChange={(open) => {
    if (!open) onclose();
  }}
>
  <Dialog.Portal>
    <Dialog.Overlay class={cn("fixed inset-0 bg-black/60 backdrop-blur-sm", layer)} />
    <Dialog.Content
      aria-label={label}
      escapeKeydownBehavior={dismissible ? "close" : "ignore"}
      interactOutsideBehavior={dismissible ? "close" : "ignore"}
      class={cn(
        "fixed left-1/2 w-[calc(100%-2rem)] -translate-x-1/2 overflow-hidden rounded-xl border border-line bg-panel shadow-2xl shadow-black/50",
        layer,
        top ? "top-[10vh]" : "top-1/2 -translate-y-1/2",
        cls,
      )}
    >
      {@render children()}
    </Dialog.Content>
  </Dialog.Portal>
</Dialog.Root>
