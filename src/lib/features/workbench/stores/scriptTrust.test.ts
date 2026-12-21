import { beforeEach, describe, expect, it, vi } from "vitest";
import { sendRequest } from "#lib/ipc";
import { send } from "./actions.svelte";
import { scriptTrust } from "./scriptTrust.svelte";
import { makeRequest, makeTab } from "./types";
import { wb } from "./workbench.svelte";

vi.mock("#lib/ipc", () => ({
  sendRequest: vi.fn(),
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

  it("skips review for script-free requests", async () => {
    wb.tabs[0].request.testScript = "";
    await send();
    expect(scriptTrust.review).toBeNull();
    expect(sendRequest).toHaveBeenCalledTimes(1);
  });
});
