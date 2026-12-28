import { renderToStaticMarkup } from "react-dom/server";
import { expect, test, vi } from "vitest";

import type { Body } from "../../src/link/types";
import { body, DIFF } from "../scenes";

let shown: Body | undefined;

vi.mock("../../src/link/store", () => ({ useBody: () => shown }));

const { ToolBody } = await import("../../src/conversation/tools/ToolBody");

function drawn(given: Body | undefined, room: "row" | "panel" = "row"): string {
  shown = given;

  const html = renderToStaticMarkup(<ToolBody entry={1} room={room} />);

  return html
    .replaceAll(/<[^>]*>/g, "\n")
    .replaceAll(/\n+/g, "\n")
    .trim();
}

function text(value: string, isCut = false) {
  return { kind: "text" as const, text: value, language: "rust", isCut };
}

test("nothing is said before the body has come", () => {
  expect(drawn(undefined)).toBe("");
});

test("an empty body says so", () => {
  expect(drawn(body({}))).toBe("No details");
});

test("a command stands above its output", () => {
  expect(drawn(body({ command: "ls", parts: [text("a.rs")] }))).toBe("$\nls\na.rs");
});

test("a read file stands under its path", () => {
  expect(drawn(body({ paths: ["src/a.rs"], parts: [text("fn a() {}")] }))).toBe(
    "src/\na.rs\nfn a() {}",
  );
});

test("fields are shown beside a command", () => {
  expect(drawn(body({ command: "ls", fields: "{}" }), "panel")).toBe("$\nls\n{}");
});

test("a part that cannot be shown is named", () => {
  expect(drawn(body({ parts: [{ kind: "hidden", what: "image" }] }))).toContain(
    "Not shown here: \nimage".replace("\n", ""),
  );
});

test("a change that is too large says so", () => {
  const large = { ...DIFF, isTooLarge: true } as typeof DIFF;

  expect(drawn(body({ parts: [large] }))).toContain("was too large to show.");
});
