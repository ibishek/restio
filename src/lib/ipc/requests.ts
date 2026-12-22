import type { HttpRequest, HttpResponse, StreamChunk } from "#lib/types";
import { call, Channel } from "./client";

/** Send a request through the Rust HTTP engine, tagged with a run-id. */
export const sendRequest = (
  runId: string,
  req: HttpRequest,
  onChunk?: (chunk: StreamChunk) => void,
) => {
  const onStream = new Channel<StreamChunk>(onChunk);
  // Examples and script sources never participate in the native transfer.
  const payload = {
    ...req,
    savedResponses: undefined,
    preRequestScript: undefined,
    testScript: undefined,
  };
  return call<HttpResponse>("send_request", { runId, req: payload, onStream, preview: !!onChunk });
};

/** Abort an in-flight request by its run-id. */
export const cancelRequest = (runId: string) => call<void>("cancel_request", { runId });
