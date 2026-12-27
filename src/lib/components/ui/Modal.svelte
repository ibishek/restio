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
        "modal-panel fixed inset-x-0 mx-auto w-[calc(100%-2rem)] overflow-hidden rounded-xl border border-line bg-panel font-sans text-xs leading-5 font-normal text-ink shadow-2xl shadow-black/50",
        layer,
        top ? "top-[10vh]" : "inset-y-0 my-auto",
        cls,
      )}
    >
      {@render children()}
    </Dialog.Content>
  </Dialog.Portal>
</Dialog.Root>
