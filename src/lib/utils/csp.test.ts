import { readFileSync } from "node:fs";
import { describe, expect, it } from "vitest";
import { REMOTE_VERSION_URL } from "./version";

const { app } = JSON.parse(readFileSync("src-tauri/tauri.conf.json", "utf8"));
const policy = app.security.csp;

describe("bundled webview CSP", () => {
  it("limits executable code to local resources and Tauri-authorized startup code", () => {
    expect(policy["default-src"]).toBe("'none'");
    expect(policy["script-src"]).toBe("'self'");
    expect(policy["script-src-attr"]).toBe("'none'");
    expect(policy["worker-src"]).toBe("'self'");
    expect(app.security.dangerousDisableAssetCspModification).toBeFalsy();
    // Rust creates the window with the worker response handler attached.
    expect(app.windows[0].create).toBe(false);
  });

  it("keeps remote API access out of the webview", () => {
    expect(policy["connect-src"].split(/\s+/)).toEqual([
      "'self'",
      "ipc:",
      "http://ipc.localhost",
      REMOTE_VERSION_URL,
    ]);
    for (const name of ["base-uri", "object-src", "form-action", "frame-src", "frame-ancestors"]) {
      expect(policy[name]).toBe("'none'");
    }
  });
});
