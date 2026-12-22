import { expect, it } from "vitest";
import { formatJsonPreview } from "./highlight";

it("skips expensive JSON formatting and retains ordinary quoted punctuation", () => {
  expect(formatJsonPreview("[".repeat(65) + "]".repeat(65))).toBeNull();
  expect(formatJsonPreview(JSON.stringify(Array(11000).fill(1)))).toBeNull();
  const value = { text: '"' + "[".repeat(100) };
  expect(formatJsonPreview(JSON.stringify(value))).toBe(JSON.stringify(value, null, 2));
});
