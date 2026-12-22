import { expect, it } from "vitest";
import { clampSplit, MIN_PANE_WIDTH, splitBounds } from "./workbenchLayout";

it("keeps both side-by-side panels usable after a resize", () => {
  for (const width of [1000, 1144, 1440, 1920]) {
    const bounds = splitBounds(true, width);
    expect((clampSplit(-1, bounds) * width) / 100).toBeGreaterThanOrEqual(MIN_PANE_WIDTH);
    expect(((100 - clampSplit(110, bounds)) * width) / 100).toBeGreaterThanOrEqual(MIN_PANE_WIDTH);
    expect(clampSplit(50, bounds)).toBe(50);
  }
});

it("preserves the stacked layout range regardless of width", () => {
  const bounds = splitBounds(false, 640);
  expect(clampSplit(10, bounds)).toBe(15);
  expect(clampSplit(90, bounds)).toBe(85);
  expect(clampSplit(42.39, bounds)).toBe(42.4);
});
