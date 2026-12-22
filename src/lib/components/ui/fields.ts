// The variable highlight mirror must use exactly the same typography and padding as its input.
const gridInputBase =
  "grid-input h-full w-full border-l border-line bg-transparent px-2.5 py-1.5 placeholder:text-ink-faint focus:z-10 focus:ring-1 focus:ring-inset focus:ring-brand/60 focus:outline-none";

export const gridInputClass = `${gridInputBase} font-mono text-13 text-ink`;
export const requestInputClass = `${gridInputBase} font-sans text-xs leading-5 font-normal text-ink-muted`;
