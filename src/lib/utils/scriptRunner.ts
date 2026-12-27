import { scriptFailure, type ScriptContext, type ScriptExecutionOutput } from "./scriptResult";
export type { ScriptContext, ScriptExecutionOutput, RequestUpdates } from "./scriptResult";

export async function runScript(
  code: string,
  context: ScriptContext,
  timeoutMs = 5000,
): Promise<ScriptExecutionOutput> {
  if (!code.trim()) return { success: true, testResults: [], environmentUpdates: {}, logs: [] };
  // Serialize Svelte proxies and pass only data to the isolated runtime.
  const response = context.response;
  const input = JSON.stringify({
    code,
    context: {
      environment: context.environment,
      request: context.request,
      response: response && {
        status: response.status,
        statusText: response.statusText,
        headers: response.headers,
        timeMs: response.timeMs,
        body: response.body,
      },
    },
  });
  if (input.length > 8 * 1024 * 1024) return scriptFailure("Script input exceeds 8 Mi characters");
  if (import.meta.env.SSR) {
    const { executeGuest } = await import("./scriptRuntime");
    return executeGuest(input, timeoutMs);
  }
  return new Promise((resolve) => {
    const worker = new Worker(new URL("./script.worker.ts", import.meta.url), { type: "module" });
    const finish = (output: ScriptExecutionOutput) => {
      clearTimeout(timer);
      worker.terminate();
      resolve(output);
    };
    const timer = setTimeout(() => finish(scriptFailure("Script timed out")), timeoutMs);
    worker.addEventListener("message", (event) => finish(event.data));
    worker.addEventListener("error", (event) => {
      const detail = event.message ? `: ${event.message}` : "";
      finish(scriptFailure(`Script worker failed${detail}`));
    });
    // oxlint-disable-next-line unicorn/require-post-message-target-origin -- dedicated worker, no target origin
    worker.postMessage({ input, timeoutMs });
  });
}
