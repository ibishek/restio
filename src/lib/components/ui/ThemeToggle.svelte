<script lang="ts">
  import { Moon, Sun } from "@lucide/svelte";
  import { Button } from "#lib/components/ui/button";

  const storageKey = "restio.theme";
  let dark = $state(true);

  function applyTheme(value: boolean) {
    dark = value;
    document.documentElement.classList.toggle("dark", value);
  }

  if (typeof document !== "undefined") {
    try {
      applyTheme(localStorage.getItem(storageKey) !== "light");
    } catch {
      // Keep the default theme when the webview blocks storage.
    }
  }

  function toggle() {
    applyTheme(!dark);
    try {
      localStorage.setItem(storageKey, dark ? "dark" : "light");
    } catch {
      // Theme switching still works for this session.
    }
  }
</script>

<Button
  variant="ghost"
  size="icon-sm"
  class="text-muted-foreground hover:text-foreground"
  onclick={toggle}
  title={dark ? "Switch to light theme" : "Switch to dark theme"}
  aria-label={dark ? "Switch to light theme" : "Switch to dark theme"}
>
  {#if dark}<Sun />{:else}<Moon />{/if}
</Button>
