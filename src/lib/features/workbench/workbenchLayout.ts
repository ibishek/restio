// Leave room for both toolbars and the editable part of the URL.
export const MIN_PANE_WIDTH = 470;

export function splitBounds(columns: boolean, width: number) {
  const min = columns ? Math.min(50, Math.ceil((MIN_PANE_WIDTH / width) * 100)) : 15;
  return { min, max: 100 - min };
}

export function clampSplit(value: number, bounds: { min: number; max: number }) {
  return Math.max(bounds.min, Math.min(bounds.max, Math.round(value * 10) / 10));
}
