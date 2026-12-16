import { afterAll, beforeAll, expect, test } from "bun:test";
import { existsSync, lstatSync, mkdirSync, mkdtempSync, readlinkSync, rmSync, symlinkSync, writeFileSync } from "node:fs";
import { tmpdir } from "node:os";
import { delimiter, join } from "node:path";
import { expandWindowsVars, mergeUserPath, onPath, pathHint, registerLink } from "./path-register";

let scratch = "";
let bundles = "";
let bin = "";
let targetA = "";
let targetB = "";

beforeAll(() => {
  scratch = mkdtempSync(join(tmpdir(), "path-register-test-"));
  bundles = join(scratch, "bundles");
  bin = join(scratch, "bin");
  targetA = join(bundles, "A", "tool");
  targetB = join(bundles, "B", "tool");
  mkdirSync(join(bundles, "A"), { recursive: true });
  mkdirSync(join(bundles, "B"), { recursive: true });
  writeFileSync(targetA, "a");
  writeFileSync(targetB, "b");
});

afterAll(() => {
  rmSync(scratch, { recursive: true, force: true });
});

// TEST_POINT: a REG_EXPAND_SZ user PATH must keep %VAR% entries literal when we append, or the registry value loses its variables.
test("mergeUserPath keeps %VAR% entries unexpanded", () => {
  const current = "%USERPROFILE%\\bin;C:\\Tools";
  const merged = mergeUserPath(current, "C:\\NoBS\\bin", { USERPROFILE: "C:\\Users\\a" });
  expect(merged).toEqual({ path: "%USERPROFILE%\\bin;C:\\Tools;C:\\NoBS\\bin", added: true });
});

// TEST_POINT: an entry given through a variable counts as already present, so a second install adds nothing.
test("mergeUserPath detects a directory present through a variable", () => {
  const merged = mergeUserPath("%USERPROFILE%\\bin", "C:\\Users\\a\\bin", { userprofile: "C:\\Users\\a" });
  expect(merged).toEqual({ path: "%USERPROFILE%\\bin", added: false });
});

// TEST_POINT: Windows paths differ by case, slash direction and trailing separators; none of them may cause a duplicate entry.
test("mergeUserPath detects duplicates across case, slashes and trailing separators", () => {
  for (const current of ["c:\\noBS\\BIN", "C:/NoBS/bin", "C:\\NoBS\\bin\\", "C:\\NoBS\\bin\\\\", " C:\\NoBS\\bin ;D:\\x"]) {
    expect(mergeUserPath(current, "C:\\NoBS\\bin", {}).added).toBe(false);
  }
});

// TEST_POINT: empty or trailing-semicolon PATH values must not produce ";;" or a leading separator.
test("mergeUserPath joins cleanly on empty and trailing-semicolon values", () => {
  expect(mergeUserPath("", "C:\\x", {})).toEqual({ path: "C:\\x", added: true });
  expect(mergeUserPath("C:\\a;;", "C:\\x", {})).toEqual({ path: "C:\\a;C:\\x", added: true });
});

// TEST_POINT: variable expansion is case-insensitive and leaves unknown variables as written.
test("expandWindowsVars expands known names and keeps unknown ones", () => {
  expect(expandWindowsVars("%Home%\\a;%NOPE%", { HOME: "H" })).toBe("H\\a;%NOPE%");
});

// TEST_POINT: POSIX matching is case-sensitive unless asked, and ignores trailing slashes.
test("onPath matches by exact text on POSIX and ignores trailing slashes", () => {
  expect(onPath("/a/b/", "/x:/a/b", false, ":")).toBe(true);
  expect(onPath("/a/B", "/x:/a/b", false, ":")).toBe(false);
  expect(onPath("/a/B", "/x:/a/b", true, ":")).toBe(true);
  expect(onPath("/a", "::", false, ":")).toBe(false);
});

// TEST_POINT: the first install creates the link and says so.
test("registerLink creates a new link", () => {
  const dir = join(bin, "new");
  const result = registerLink(dir, "tool", targetA, [bundles]);
  expect(result.status).toBe("created");
  expect(readlinkSync(join(dir, "tool"))).toBe(targetA);
});

// TEST_POINT: a re-run with the same target changes nothing.
test("registerLink reports an unchanged link", () => {
  const dir = join(bin, "same");
  registerLink(dir, "tool", targetA, [bundles]);
  const again = registerLink(dir, "tool", targetA, [bundles]);
  expect(again.status).toBe("unchanged");
  expect(readlinkSync(join(dir, "tool"))).toBe(targetA);
});

// TEST_POINT: an update moves a link of ours that points at an older bundle.
test("registerLink replaces a stale link that points inside our bundles", () => {
  const dir = join(bin, "stale");
  registerLink(dir, "tool", targetA, [bundles]);
  const result = registerLink(dir, "tool", targetB, [bundles]);
  expect(result.status).toBe("replaced");
  expect(readlinkSync(join(dir, "tool"))).toBe(targetB);
});

// TEST_POINT: a regular file with our command name belongs to the user and must survive.
test("registerLink keeps a foreign regular file", () => {
  const dir = join(bin, "file");
  mkdirSync(dir, { recursive: true });
  writeFileSync(join(dir, "tool"), "mine");
  const result = registerLink(dir, "tool", targetA, [bundles]);
  expect(result.status).toBe("skipped");
  expect(lstatSync(join(dir, "tool")).isSymbolicLink()).toBe(false);
  expect(result.message).toContain("regular file");
});

// TEST_POINT: a symlink to somewhere outside our bundles belongs to the user and must survive.
test("registerLink keeps a foreign link", () => {
  const dir = join(bin, "foreign");
  mkdirSync(dir, { recursive: true });
  const elsewhere = join(scratch, "elsewhere");
  writeFileSync(elsewhere, "x");
  symlinkSync(elsewhere, join(dir, "tool"));
  const result = registerLink(dir, "tool", targetA, [bundles]);
  expect(result.status).toBe("skipped");
  expect(readlinkSync(join(dir, "tool"))).toBe(elsewhere);
  expect(existsSync(elsewhere)).toBe(true);
});

// TEST_POINT: the PATH hint appears only when the bin directory is missing from PATH.
test("pathHint is empty when on PATH and names the directory when not", () => {
  expect(pathHint("/a/bin", ["/x", "/a/bin"].join(delimiter))).toBeUndefined();
  const hint = pathHint("/a/bin", ["/x", "/y"].join(delimiter));
  expect(hint).toContain("/a/bin is not on your PATH");
  expect(hint).toContain('export PATH="/a/bin:$PATH"');
});
