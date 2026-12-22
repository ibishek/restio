import variant from "@jitl/quickjs-singlefile-cjs-release-sync";
import {
  newQuickJSWASMModuleFromVariant,
  shouldInterruptAfterDeadline,
} from "quickjs-emscripten-core";
import { scriptFailure, type ScriptExecutionOutput } from "./scriptResult";

declare const __SCRIPT_API__: string;

// No host objects, IPC, filesystem or network APIs are provided to QuickJS.
// Timer callbacks stay in the guest. The host only pumps its job queue.
const bootstrap = `
  const timers = new Map();
  let nextId = 0;
  globalThis.setTimeout = (fn, delay, ...args) => {
    const id = ++nextId;
    timers.set(id, { at: Date.now() + Number(delay || 0), fn, args });
    return id;
  };
  globalThis.clearTimeout = id => timers.delete(id);
  function tick() {
    for (const [id, timer] of timers) {
      if (timer.at <= Date.now()) {
        timers.delete(id);
        timer.fn(...timer.args);
        break;
      }
    }
  }
`;

function validate(raw: string): ScriptExecutionOutput {
  if (raw.length > 1024 * 1024) return scriptFailure("Script output too large");
  const out = JSON.parse(raw) as ScriptExecutionOutput;
  const updates = out.environmentUpdates;
  if (
    typeof out.success !== "boolean" ||
    (out.error !== undefined && typeof out.error !== "string") ||
    !updates ||
    typeof updates !== "object" ||
    Array.isArray(updates) ||
    Object.entries(updates).some(
      ([key, value]) =>
        ["__proto__", "constructor", "prototype"].includes(key) || typeof value !== "string",
    ) ||
    !Array.isArray(out.logs) ||
    out.logs.length > 5000 ||
    out.logs.some((line) => typeof line !== "string") ||
    !Array.isArray(out.testResults) ||
    out.testResults.some(
      (t) =>
        typeof t?.name !== "string" ||
        typeof t.passed !== "boolean" ||
        (t.error !== undefined && typeof t.error !== "string") ||
        (t.durationMs !== undefined && typeof t.durationMs !== "number"),
    ) ||
    (out.requestUpdates !== undefined &&
      (!out.requestUpdates ||
        typeof out.requestUpdates !== "object" ||
        Object.entries(out.requestUpdates).some(
          ([k, v]) => !["body", "url"].includes(k) || typeof v !== "string",
        )))
  ) {
    return scriptFailure("Invalid script output");
  }
  return out.error ? scriptFailure(out.error) : out;
}

export async function executeGuest(
  input: string,
  timeoutMs: number,
): Promise<ScriptExecutionOutput> {
  try {
    const engine = await newQuickJSWASMModuleFromVariant(variant);
    const vm = engine.newContext();
    const deadline = Date.now() + timeoutMs;
    vm.runtime.setMemoryLimit(64 * 1024 * 1024);
    vm.runtime.setMaxStackSize(512 * 1024);
    vm.runtime.setInterruptHandler(shouldInterruptAfterDeadline(deadline));
    try {
      for (const [name, convert] of Object.entries({ btoa, atob })) {
        const fn = vm.newFunction(name, (value) => vm.newString(convert(vm.getString(value))));
        vm.setProp(vm.global, name, fn);
        fn.dispose();
      }
      const data = vm.newString(input);
      vm.setProp(vm.global, "inputJSON", data);
      data.dispose();
      const promise = vm.unwrapResult(
        vm.evalCode(`${bootstrap}\n${__SCRIPT_API__}\n
        const {code, context} = JSON.parse(inputJSON);
        RestioGuest.runScript(code, context).then(JSON.stringify)
      `),
      );
      try {
        while (Date.now() < deadline) {
          vm.unwrapResult(vm.runtime.executePendingJobs(100));
          const state = vm.getPromiseState(promise);
          if (state.type === "fulfilled") {
            const result = state.value.consume((value) => vm.getString(value));
            return validate(result);
          }
          if (state.type === "rejected") {
            state.error.dispose();
            return scriptFailure("Script execution failed");
          }
          // oxlint-disable-next-line no-await-in-loop
          await new Promise((resolve) => setTimeout(resolve, 2));
          vm.unwrapResult(vm.evalCode("tick()")).dispose();
        }
        return scriptFailure("Script timed out");
      } finally {
        promise.dispose();
      }
    } finally {
      vm.dispose();
    }
  } catch (error) {
    return scriptFailure(error instanceof Error ? error.message : "Script execution failed");
  }
}
