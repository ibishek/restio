<script lang="ts">
  import { Separator } from "bits-ui";
  let {
    columns,
    ...props
  }: Pick<
    Separator.RootProps,
    | "title"
    | "aria-label"
    | "aria-valuenow"
    | "aria-valuemin"
    | "aria-valuemax"
    | "onpointerdown"
    | "ondblclick"
    | "onkeydown"
  > & { columns: boolean } = $props();
</script>

<Separator.Root
  {...props}
  decorative={false}
  tabindex={0}
  orientation={columns ? "vertical" : "horizontal"}
  class="group relative z-10 flex shrink-0 touch-none items-center justify-center transition-colors select-none hover:bg-primary/10 focus-visible:bg-primary/10 {columns
    ? '-mx-1 w-2 cursor-col-resize'
    : '-my-1 h-2 cursor-row-resize'}"
>
  <div
    class="bg-border transition-colors group-hover:bg-primary group-focus-visible:bg-primary {columns
      ? 'h-full w-px'
      : 'h-px w-full'}"
  ></div>
  <div
    class="absolute rounded-full bg-input transition-colors group-hover:bg-primary group-focus-visible:bg-primary {columns
      ? 'h-9 w-1'
      : 'h-1 w-9'}"
  ></div>
</Separator.Root>
