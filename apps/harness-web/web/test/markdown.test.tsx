import { renderToStaticMarkup } from "react-dom/server";
import { expect, test, vi } from "vitest";

import { Markdown } from "../src/conversation/text/Markdown";

vi.mock("../src/link/store", () => ({ intend: vi.fn(), intendHere: vi.fn() }));

const ADDRESS = "https://example.com/a.png";

const PICTURES = {
  markdown: `![](${ADDRESS})`,
  "markdown with a reference": `![a][b]\n\n[b]: ${ADDRESS}`,
  "a line of HTML": `<img src="${ADDRESS}">`,
  "HTML inside a sentence": `before <img src="${ADDRESS}"> after`,
  "an unclosed tag while the text streams": `<picture><img src="${ADDRESS}"`,
};

test.each(Object.entries(PICTURES))("a picture as %s gives no element that loads", (_, text) => {
  const html = renderToStaticMarkup(<Markdown text={text} />);

  expect(html).not.toMatch(/<(img|picture|source)/i);
  expect(html).toContain(ADDRESS);
});

test("the rest of Markdown is still drawn", () => {
  const html = renderToStaticMarkup(
    <Markdown text={"# Title\n\n- **one**\n- [two](https://a.b)"} />,
  );

  expect(html).toContain("<h1>Title</h1>");
  expect(html).toContain("<strong>one</strong>");
  expect(html).toContain('href="https://a.b"');
});

const BUTTONS = {
  "a link to a page": ["See [the page](out/build.html).", "out/build.html"],
  "a link to a file": ["See [the page](file:///tmp/a%20b.html).", "/tmp/a b.html"],
  "code that is a path": ["It is in `build.html`.", "build.html"],
  "code with a space in a path": ["It is in `/tmp/a page.html`.", "/tmp/a page.html"],
  "a word with a folder": ["It is in (out/build.html), look.", "out/build.html"],
};

test.each(Object.entries(BUTTONS))("%s gets one button", (_, [text = "", path = ""]) => {
  const html = renderToStaticMarkup(<Markdown text={text} />);

  expect(html.match(/<button/g)).toHaveLength(1);
  expect(html).toContain(`data-tip="${path}"`);
});

const PLAIN = {
  "a word without a folder": "I wrote build.html today.",
  "code with more than a path": "`open build.html`",
  "a block of code": "```\nout/build.html\n```",
  "a hidden file": "`.cache/build.html`",
  "an address": "https://example.com/a/build.html",
};

test.each(Object.entries(PLAIN))("%s gets no button", (_, text) => {
  expect(renderToStaticMarkup(<Markdown text={text} />)).not.toContain("Open page");
});

test("the text around a page stays as it is", () => {
  const html = renderToStaticMarkup(<Markdown text={"It is in (out/build.html), look."} />);

  expect(html.replace(/<button.*<\/button>/, "")).toContain("It is in (out/build.html), look.");
});

test("an address of a local site is a link, also as code and by number", () => {
  const code = renderToStaticMarkup(<Markdown text={"Open `http://localhost:4173/`."} />);
  const number = renderToStaticMarkup(<Markdown text={"Open http://[::1]:3000/a."} />);

  expect(code).toContain('<a href="http://localhost:4173/" rel="noreferrer"><code>');
  expect(number).toContain('<a href="http://[::1]:3000/a" rel="noreferrer">');
});

test("a link to a file that is no page leads nowhere", () => {
  const html = renderToStaticMarkup(<Markdown text={"[a](file:///etc/hosts)"} />);

  expect(html).not.toContain("/etc/hosts");
});
