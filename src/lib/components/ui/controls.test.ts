import { expect, it } from "vitest";

const views = import.meta.glob(["../../features/**/*.svelte", "../../../routes/**/*.svelte"], {
  eager: true,
  query: "?raw",
  import: "default",
});

it("uses shared controls for interactive elements in feature and route templates", () => {
  expect(Object.keys(views).length).toBeGreaterThan(0);
  for (const [file, source] of Object.entries(views)) {
    const template = String(source).replace(
      /<!--[\s\S]*?-->|<script\b[^>]*>[\s\S]*?<\/script>/g,
      "",
    );
    expect(template, file).not.toMatch(
      /<(?:button|input|textarea|select|dialog|label|kbd)\b|role="(?:button|dialog|menu|tablist|radio|listbox)"/,
    );
  }
});
