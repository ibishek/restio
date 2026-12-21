import { executeGuest } from "./scriptRuntime";

self.addEventListener("message", async ({ data }) => {
  const output = await executeGuest(data.input, data.timeoutMs);
  // oxlint-disable-next-line unicorn/require-post-message-target-origin -- dedicated worker, no target origin
  self.postMessage(output);
});
