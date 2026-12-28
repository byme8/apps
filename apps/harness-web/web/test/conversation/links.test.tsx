import { renderToStaticMarkup } from "react-dom/server";
import { expect, test, vi } from "vitest";

import { Markdown } from "../../src/conversation/text/Markdown";

vi.mock("../../src/link/store", () => ({ intend: vi.fn(), intendHere: vi.fn() }));

function linksIn(text: string): string[] {
  const html = renderToStaticMarkup(<Markdown text={text} />);

  return [...html.matchAll(/<a [^>]*href="([^"]*)"/g)].map(([, address = ""]) => address);
}

test("a plain web address is a link, without the full stop after it", () => {
  expect(linksIn("See https://example.com/lists/heights.")).toEqual([
    "https://example.com/lists/heights",
  ]);

  expect(linksIn("Or http://example.com/a?b=1, or [mail](mailto:me@example.com)")).toEqual([
    "http://example.com/a?b=1",
    "mailto:me@example.com",
  ]);
});

test("an address that Harness does not open is no link", () => {
  const texts = ["[a](javascript:alert(1))", "[b](file:///etc/hosts)", "[c](data:text/html,x)"];

  expect(texts.flatMap(linksIn).filter((address) => address !== "")).toEqual([]);
});
