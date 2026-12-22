import { beforeEach, describe, expect, it, vi } from "vitest";
import { sendRequest, wsConnect } from "#lib/ipc";
import { send } from "./actions.svelte";
import { scriptTrust } from "./scriptTrust.svelte";
import { makeRequest, makeTab } from "./types";
import { wb } from "./workbench.svelte";

vi.mock("#lib/ipc", () => ({
  sendRequest: vi.fn(),
  wsConnect: vi.fn(async () => {}),
  appendHistoryEntry: vi.fn(async (entry) => entry),
}));

describe("script review on Send", () => {
  beforeEach(() => {
    vi.clearAllMocks();
    const request = makeRequest("Example", "GET", "https://example.test", {
      testScript: 'rio.test("original", () => {});',
    });
    wb.tabs = [makeTab(request, null)];
    wb.activeTabId = wb.tabs[0].id;
    vi.mocked(sendRequest).mockResolvedValue({
      status: 200,
      statusText: "OK",
      headers: {},
      timeMs: 1,
      sizeBytes: 0,
      body: "",
      bodyEncoding: "utf8",
    });
  });

  it("requires approval before sending even for post-response scripts", async () => {
    const run = send();
    expect(scriptTrust.review?.scripts[0].phase).toBe("Tests");
    scriptTrust.review?.finish(false);
    await run;
    expect(sendRequest).not.toHaveBeenCalled();
    expect(wb.tabs[0].sending).toBe(false);
  });

  it("runs only the reviewed code and requires fresh approval on the next send", async () => {
    const run = send();
    wb.tabs[0].request.testScript = 'throw Error("changed")';
    scriptTrust.review?.finish(true);
    await run;
    expect(sendRequest).toHaveBeenCalledTimes(1);
    expect(wb.tabs[0].testResults[0]?.name).toBe("original");
    const retry = send();
    expect(scriptTrust.review?.scripts[0].source).toContain("changed");
    scriptTrust.review?.finish(false);
    await retry;
    expect(sendRequest).toHaveBeenCalledTimes(1);
  });

  it("discards approval if the workspace changes during review", async () => {
    const original = wb.activeWorkspaceId;
    try {
      const run = send();
      expect(scriptTrust.review).not.toBeNull();
      wb.activeWorkspaceId = "another-workspace";
      scriptTrust.review?.finish(true);
      await run;
      expect(sendRequest).not.toHaveBeenCalled();
      expect(wb.tabs[0].sending).toBe(false);
    } finally {
      wb.activeWorkspaceId = original;
    }
  });

  it("routes WebSocket sends separately from HTTP scripts", async () => {
    wb.tabs[0].request.url = "wss://example.test/socket";
    const run = send();
    expect(scriptTrust.review).toBeNull();
    await run;
    expect(wsConnect).toHaveBeenCalledTimes(1);
    expect(sendRequest).not.toHaveBeenCalled();
  });

  it("skips review for script-free requests", async () => {
    wb.tabs[0].request.testScript = "";
    await send();
    expect(scriptTrust.review).toBeNull();
    expect(sendRequest).toHaveBeenCalledTimes(1);
  });
});
