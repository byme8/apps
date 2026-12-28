import { expect, test } from "vitest";

import { isLocalSite, pageLinked, pageNamed } from "../../src/conversation/pages/names";

const PAGES = {
  "build.html": "build.html",
  "./out/build.HTML": "./out/build.HTML",
  "../shared/a.html": "../shared/a.html",
  "/tmp/a page.html": "/tmp/a page.html",
  "file:///tmp/a%20page.html": "/tmp/a page.html",
  "file://localhost/tmp/a.html": "/tmp/a.html",
};

test.each(Object.entries(PAGES))("%s names a page", (text, path) => {
  expect(pageNamed(text)).toBe(path);
});

const OTHERS = [
  "",
  ".html",
  "a/.html",
  "build.htm",
  "build.html ",
  "a.html\nb.html",
  ".cache/build.html",
  "/a/.git/b.html",
  "file:///a/%2Egit/b.html",
  "https://example.com/a.html",
  "//example.com/a.html",
  "file://example.com/a.html",
  "javascript:a.html",
];

test.each(OTHERS)("%j names no page", (text) => {
  expect(pageNamed(text)).toBeNull();
});

test("a link may be encoded and name a place in the page", () => {
  expect(pageLinked("out/a%20page.html#top")).toBe("out/a page.html");
  expect(pageLinked("file:///tmp/a.html?x=1")).toBe("/tmp/a.html");
  expect(pageLinked("https://a.b/c.html")).toBeNull();
});

test("only plain http to this machine is a local site", () => {
  const sites = ["http://localhost:3000", "http://127.0.0.1/a?b", "http://[::1]:80/"];

  const others = [
    "https://localhost:3000",
    "http://localhost.example.com",
    "http://localhost:3000 now",
    "http://user@localhost/",
  ];

  expect(sites.every(isLocalSite)).toBe(true);
  expect(others.some(isLocalSite)).toBe(false);
});
