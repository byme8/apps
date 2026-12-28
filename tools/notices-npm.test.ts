import { afterEach, beforeEach, expect, test } from "bun:test";
import { mkdirSync, mkdtempSync, rmSync, writeFileSync } from "node:fs";
import { tmpdir } from "node:os";
import { dirname, join } from "node:path";
import { npmLicenses, productionPackages } from "./notices-npm";

let root = "";

function put(at: string, manifest: object, license?: string) {
  const folder = join(root, at);
  mkdirSync(folder, { recursive: true });
  writeFileSync(join(folder, "package.json"), JSON.stringify(manifest));
  if (license !== undefined) writeFileSync(join(folder, "LICENSE"), license);
}

beforeEach(() => {
  root = mkdtempSync(join(tmpdir(), "a-notices-test-"));
  put(".", { name: "app", version: "1.0.0", dependencies: { a: "1" }, devDependencies: { tool: "1" } });
  put("node_modules/a", { name: "a", version: "1.0.0", license: "MIT", dependencies: { b: "2" } }, "one text");
  put("node_modules/a/node_modules/b", { name: "b", version: "2.0.0", license: "MIT", dependencies: { a: "1" } }, "one text");
  put("node_modules/b", { name: "b", version: "1.0.0", license: "MIT" }, "unused");
  put("node_modules/tool", { name: "tool", version: "1.0.0" });
});

afterEach(() => rmSync(root, { recursive: true, force: true }));

// TEST_POINT: a package is listed in the version that is really bundled, and dev tools are not.
test("production packages are found as node finds them", () => {
  const found = productionPackages(root).map(({ manifest }) => `${manifest.name} ${manifest.version}`);
  expect(found).toEqual(["a 1.0.0", "b 2.0.0"]);
});

test("equal texts are printed once with every name", () => {
  const parts = npmLicenses([root], []);
  expect(parts).toHaveLength(1);
  expect(parts[0]).toContain("  a 1.0.0 (MIT)\n  b 2.0.0 (MIT)\n\none text\n");
});

// TEST_POINT: a package whose terms nobody has read must stop the release.
test("a package without a license text fails unless it is listed", () => {
  put("node_modules/a", { name: "a", version: "1.0.0", license: "MIT", dependencies: { c: "1" } });
  put("node_modules/c", { name: "c", version: "1.0.0", license: "MIT", author: "Someone" });
  expect(() => npmLicenses([root], ["a"])).toThrow("c 1.0.0 has no license file");
  expect(npmLicenses([root], ["a", "c"]).join()).toContain("names the license MIT and the author Someone");
});

test("a package that is needed and not installed fails", () => {
  rmSync(join(root, dirname("node_modules/a/x")), { recursive: true });
  expect(() => productionPackages(root)).toThrow("a, which app needs, is not installed");
});
