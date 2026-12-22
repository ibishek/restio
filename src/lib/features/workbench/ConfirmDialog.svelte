<script lang="ts">
  import { DialogTitle, Modal } from "#lib/components/ui/controls";
  import { Button } from "#lib/components/ui/button";
  import Icon from "#lib/components/ui/Icon.svelte";
  import { wb } from "./state.svelte";

  function cancel() {
    wb.confirm = null;
  }
  function discard() {
    const c = wb.confirm;
    wb.confirm = null;
    c?.onDiscard?.();
  }
  function confirm() {
    const c = wb.confirm;
    wb.confirm = null;
    c?.onConfirm();
  }
</script>

{#if wb.confirm}
  {@const c = wb.confirm}
  <Modal onclose={cancel} layer="z-overlay" class="max-w-sm">
    <div class="flex items-start gap-3 p-4">
      <span class="mt-0.5 grid size-8 shrink-0 place-items-center rounded-full bg-warn/15 text-warn">
        <Icon name="alert-triangle" size={16} />
      </span>
      <div class="min-w-0">
        <DialogTitle id="confirm-title" class="text-sm font-semibold text-ink">{c.title}</DialogTitle>
        <p class="mt-1 text-13 leading-relaxed text-ink-muted">{c.message}</p>
      </div>
    </div>
    <div class="flex items-center justify-end gap-2 border-t border-line px-4 py-3">
      <Button variant="outline" size="sm" onclick={cancel} class="text-xs">Cancel</Button>
      {#if c.discardLabel}
        <Button variant="outline" size="sm" onclick={discard} class="text-xs">
          {c.discardLabel}
        </Button>
      {/if}
      <Button variant="default" size="sm" onclick={confirm} class="text-xs">
        {c.confirmLabel}
      </Button>
    </div>
  </Modal>
{/if}
