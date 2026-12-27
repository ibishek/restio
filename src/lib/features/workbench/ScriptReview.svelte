<script lang="ts">
  import { scriptTrust } from "./stores/scriptTrust.svelte";

  import { Button } from "#lib/components/ui/button";
  import { Modal, DialogTitle, DialogDescription } from "#lib/components/ui/controls";

  // Cancel the pending run if the review is destroyed without a decision.
  $effect(() => {
    const review = scriptTrust.review;
    return () => review?.finish(false);
  });
</script>

{#if scriptTrust.review}
  {@const review = scriptTrust.review}
  <Modal onclose={() => review.finish(false)} layer="z-overlay" class="max-w-2xl max-h-[92vh] overflow-y-auto p-5 text-ink">
    <DialogTitle class="dialog-title">Review scripts before sending</DialogTitle>
    <DialogDescription class="my-3 text-ink-muted">
      Scripts can read and change environment variables, redirect requests, and read responses.
      Only run code you trust. Approval applies to this run
      {#if review.iterations > 1}({review.iterations} iterations){/if} only.
    </DialogDescription>
    <div class="max-h-[50vh] overflow-auto rounded border border-line p-3">
      {#each review.scripts as script}
        <h3 class="text-xs font-medium">{script.phase}</h3>
        <p class="break-all font-mono text-xs text-ink-muted">{script.method} {script.url}</p>
        <pre dir="ltr" class="my-3 whitespace-pre-wrap break-all text-xs">{script.source}</pre>
      {/each}
    </div>
    <div class="mt-4 flex justify-end gap-3 text-xs">
      <Button class="text-xs" variant="outline" onclick={() => review.finish(false)}>Cancel</Button>
      <Button class="text-xs" onclick={() => review.finish(true)}>Run scripts and send</Button>
    </div>
  </Modal>
{/if}
