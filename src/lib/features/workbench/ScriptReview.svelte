<script lang="ts">
  import { scriptTrust } from "./stores/scriptTrust.svelte";

  function show(node: HTMLDialogElement) {
    const review = scriptTrust.review;
    node.showModal();
    return { destroy: () => review?.finish(false) };
  }
</script>

{#if scriptTrust.review}
  {@const review = scriptTrust.review}
  <dialog
    use:show
    aria-labelledby="script-review-title"
    aria-describedby="script-warning"
    oncancel={() => review.finish(false)}
    class="m-auto w-[min(42rem,92vw)] rounded-xl border border-line bg-panel p-5 text-ink shadow-2xl backdrop:bg-black/60"
  >
    <h2 id="script-review-title" class="font-semibold">Review scripts before sending</h2>
    <p id="script-warning" class="my-3 text-sm">
      Scripts can read and change environment variables, redirect requests, and read responses.
      Only run code you trust. Approval applies to this run
      {#if review.iterations > 1}({review.iterations} iterations){/if} only.
    </p>
    <div class="max-h-[50vh] overflow-auto rounded border border-line p-3">
      {#each review.scripts as script}
        <h3 class="text-sm font-semibold">{script.phase}</h3>
        <p class="break-all font-mono text-xs text-ink-muted">{script.method} {script.url}</p>
        <pre dir="ltr" class="my-3 whitespace-pre-wrap break-all text-xs">{script.source}</pre>
      {/each}
    </div>
    <div class="mt-4 flex justify-end gap-3 text-sm">
      <button class="rounded border border-line px-3 py-2" onclick={() => review.finish(false)}>Cancel</button>
      <button class="rounded bg-accent px-3 py-2 font-medium text-white" onclick={() => review.finish(true)}>Run scripts and send</button>
    </div>
  </dialog>
{/if}
