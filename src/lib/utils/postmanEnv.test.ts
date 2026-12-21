import { expect, it } from "vitest";
import { toPostmanEnvironment } from "./postmanEnv";

it("exports a blank environment template even for disabled and innocuously named variables", () => {
  const env = {
    id: "1",
    name: "Demo",
    variables: [
      { id: "a", key: "TOKEN", value: "private", enabled: true },
      { id: "b", key: "OTHER", value: "private", enabled: false },
    ],
  };
  const output = toPostmanEnvironment(env);
  expect(output.values.map((v) => [v.key, v.value, v.enabled])).toEqual([
    ["TOKEN", "", true],
    ["OTHER", "", false],
  ]);
  expect(env.variables[0].value).toBe("private");
});
