import { parse, type AST } from "svelte/compiler";
import { expect, it } from "vitest";

const views = import.meta.glob<string>(
  ["../../features/**/*.svelte", "../../../routes/**/*.svelte"],
  {
    eager: true,
    query: "?raw",
    import: "default",
  },
);

const nativeControls = new Set(["button", "input", "textarea", "select", "dialog", "label", "kbd"]);
const controlRoles = new Set(["button", "dialog", "menu", "tablist", "radio", "listbox"]);

function findControls(source: string) {
  const violations: string[] = [];

  function visit(value: unknown) {
    if (!value || typeof value !== "object") return;
    const node = value as AST.TemplateNode;
    if (node.type === "RegularElement" && nativeControls.has(node.name)) {
      violations.push(`<${node.name}>`);
    }
    if (node.type === "Attribute" && node.name === "role" && Array.isArray(node.value)) {
      const [role] = node.value;
      if (node.value.length === 1 && role?.type === "Text" && controlRoles.has(role.data)) {
        violations.push(`role="${role.data}"`);
      }
    }
    for (const child of Object.values(value)) visit(child);
  }

  visit(parse(source, { modern: true }).fragment);
  return violations;
}

it("ignores control examples in scripts, comments and text expressions", () => {
  expect(
    findControls(`
    <script>const example = '<button>Save</button>';</script>
    <!-- <input /> -->
    <Button>{'<label>Example</label>'}</Button>
  `),
  ).toEqual([]);
});

it("detects native controls and explicit roles inside nested blocks", () => {
  expect(
    findControls(`{#if ready}<div><input /><span role='button'>Save</span></div>{/if}`),
  ).toEqual(["<input>", 'role="button"']);
});

it("uses shared controls for interactive elements in feature and route templates", () => {
  expect(Object.keys(views).length).toBeGreaterThan(0);
  for (const [file, source] of Object.entries(views)) {
    expect(findControls(source), file).toEqual([]);
  }
});
