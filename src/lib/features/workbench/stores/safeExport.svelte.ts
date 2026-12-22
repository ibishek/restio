import { redactForExport } from "#lib/ipc";
import type { Collection, HttpRequest } from "#lib/types";

/** Copy, download and preview must all use the same sanitized snapshot. */
export function useSafeExport<T extends Collection | HttpRequest>(source: () => T | null) {
  let preview = $state.raw<{ data: T | null; error: string }>({ data: null, error: "" });
  $effect(() => {
    const document = source();
    preview = { data: null, error: "" };
    if (!document) return;
    let current = true;
    void redactForExport($state.snapshot(document) as T)
      .then((safe) => {
        if (current) preview = { data: safe, error: "" };
      })
      .catch(() => {
        if (current)
          preview = { data: null, error: "Unable to prepare a safe preview. Export is disabled." };
      });
    return () => {
      current = false;
    };
  });
  return {
    get data() {
      return preview.data;
    },
    get error() {
      return preview.error;
    },
  };
}
