import { expect, test } from "vitest";

import { firstLine, LONGEST_NAME } from "../../src/conversation/marks/firstLine";

test("a note is offered its first line without the signs of Markdown", () => {
  expect(firstLine("\n## Release steps\n\nBuild.")).toBe("Release steps");
  expect(firstLine("- [ ] **Raise** the `version`")).toBe("Raise the version");
  expect(firstLine("See [the list](a/b.md) first")).toBe("See the list first");
  expect(firstLine("Call snake_case_name")).toBe("Call snake_case_name");
});

test("a line of code is the name only when there is no other text", () => {
  expect(firstLine("```\nbun build\n```\n\nThen sign.")).toBe("Then sign.");
  expect(firstLine("```\nbun build\n```")).toBe("bun build");
});

test("a long line is cut, and a text without words gives no name", () => {
  expect([...firstLine("\u{1F4CC}".repeat(80))]).toHaveLength(LONGEST_NAME);
  expect(firstLine("---\n")).toBe("");
});
