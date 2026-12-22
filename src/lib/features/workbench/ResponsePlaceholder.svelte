<script lang="ts">
  import { Braces, Send } from "@lucide/svelte";
  import { Kbd } from "#lib/components/ui/kbd";

  let { hasUrl, modifier }: { hasUrl: boolean; modifier: string } = $props();
</script>

<div class="flex shrink-0 flex-col items-center gap-2">
  <div aria-hidden="true" class="relative mb-1 flex h-20 w-56 items-center justify-center">
    <div class="dots absolute inset-0"></div>
    <div class="relative grid size-10 -rotate-6 place-items-center rounded-xl border border-input bg-background text-muted-foreground shadow-sm">
      <Send size={18} />
    </div>
    <svg class="relative text-primary" width="68" height="28" viewBox="0 0 68 28" fill="none" stroke="currentColor" stroke-linecap="round" stroke-linejoin="round">
      <path d="M6 9H60 M62 19H8" stroke-dasharray="2 4" opacity=".6" />
      <path d="m55 5 5 4-5 4M13 15l-5 4 5 4" stroke-width="1.5" />
    </svg>
    <div class="relative grid size-11 rotate-6 place-items-center rounded-xl border border-primary/30 bg-background text-primary shadow-sm ring-4 ring-primary/5">
      <Braces size={21} />
    </div>
  </div>
  <p class="text-sm font-semibold tracking-tight text-foreground">
    {hasUrl ? "Ready to send" : "Enter a request URL"}
  </p>
  <p class="flex items-center gap-1 text-xs text-muted-foreground">
    {#if hasUrl}
      Press <Kbd class="border border-border">{modifier}</Kbd><Kbd class="border border-border">Enter</Kbd> to see the response
    {:else}
      Paste a URL or cURL command in the request field.
    {/if}
  </p>
</div>

<style>
  .dots {
    background: radial-gradient(var(--input) 1px, transparent 1px) center / 10px 10px;
    mask-image: radial-gradient(ellipse, black 20%, transparent 74%);
  }
</style>
