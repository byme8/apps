import { afterAll, beforeAll, expect, test } from "bun:test";
import { mkdirSync, mkdtempSync, rmSync, writeFileSync } from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";
import { type AppConfig, buildArgs, commandArgs, exePath, localKitArgs, withLocalKit } from "./app-config";
import { checkLines } from "./build-check";

const base: AppConfig = {
  root: "",
  exe: "app.exe",
  profileArgs: ["--profile", "dev"],
  featureArgs: ["--features", "x"],
  env: {},
  exceptions: [],
  sourceDirs: ["src"],
};

// TEST_POINT: build, test and lint must share the exact same profile and feature arguments or cargo rebuilds between commands.
test("build, test and lint share the build arguments", () => {
  const args = commandArgs(base);
  expect(buildArgs(base)).toEqual(["--profile", "dev", "--features", "x"]);
  expect(args.build).toEqual(["build", "--profile", "dev", "--features", "x"]);
  expect(args.test).toEqual(["test", "--profile", "dev", "--features", "x"]);
  expect(args.lint).toEqual(["clippy", "--all-targets", "--profile", "dev", "--features", "x", "--", "-D", "warnings"]);
});

// TEST_POINT: release is the one command that must not take the dev profile arguments, only the features.
test("release takes features but not profile args", () => {
  expect(commandArgs(base).release).toEqual(["build", "--release", "--features", "x"]);
});

// TEST_POINT: an app with no extra arguments must still get plain cargo commands.
test("empty config gives bare commands", () => {
  const args = commandArgs({ ...base, profileArgs: [], featureArgs: [] });
  expect(args.build).toEqual(["build"]);
  expect(args.test).toEqual(["test"]);
  expect(args.lint).toEqual(["clippy", "--all-targets", "--", "-D", "warnings"]);
  expect(args.release).toEqual(["build", "--release"]);
});

// TEST_POINT: cargo-clippy forwards --config to the cargo it starts only when the flag follows the subcommand; fmt reads --config as a rustfmt option, so it gets none.
test("local kit flags follow the subcommand and skip fmt", () => {
  const local = localKitArgs("D:/apps/App", true);
  expect(local).toEqual([
    "--config", 'patch."ssh://git@github.com/NoBS-OS/core.git".ui-kit-gpui.path="D:/apps/Core/ui-kit-gpui"',
    "--config", 'patch."ssh://git@github.com/NoBS-OS/core.git".build-icon.path="D:/apps/Core/build-icon"',
  ]);
  const lint = commandArgs(base).lint;
  expect(withLocalKit(lint, local)).toEqual(["clippy", ...local, ...lint.slice(1)]);
  expect(withLocalKit(["build", "--release"], local)).toEqual(["build", ...local, "--release"]);
  expect(withLocalKit(["fmt", "--check"], local)).toEqual(["fmt", "--check"]);
  expect(withLocalKit(lint, [])).toEqual(lint);
});

let root: string;

beforeAll(() => {
  root = mkdtempSync(join(tmpdir(), "core-tools-test-"));
  mkdirSync(join(root, "src", "nested"), { recursive: true });
  mkdirSync(join(root, "other"));
  mkdirSync(join(root, "clean"));
  writeFileSync(join(root, "clean", "small.ts"), "x\n");
  const lines = (n: number) => "x\n".repeat(n);
  writeFileSync(join(root, "src", "ok.rs"), lines(256));
  writeFileSync(join(root, "src", "big.rs"), lines(257));
  writeFileSync(join(root, "src", "nested", "deep.wgsl"), lines(300));
  writeFileSync(join(root, "src", "notes.md"), lines(900));
  writeFileSync(join(root, "other", "huge.rs"), lines(900));
});

afterAll(() => rmSync(root, { recursive: true, force: true }));

// TEST_POINT: the limit is inclusive at 256 lines and fails at 257, in nested dirs too; non-source files and dirs outside sourceDirs are ignored.
test("line limit flags only oversized source files in source dirs", () => {
  const failures = checkLines({ ...base, root });
  expect(failures.length).toBe(2);
  expect(failures.some((f) => f.includes("big.rs: 257 lines (limit 256)"))).toBe(true);
  expect(failures.some((f) => f.includes("deep.wgsl: 300 lines"))).toBe(true);
});

// TEST_POINT: a source dir with no oversized files reports nothing.
test("line limit passes a clean source dir", () => {
  expect(checkLines({ ...base, root, sourceDirs: ["clean"] })).toEqual([]);
});

// TEST_POINT: exePath appends .exe on Windows and omits it on Unix platforms.
test("exePath formats debug binary path per platform", () => {
  expect(exePath("/apps/App/", "app", "win32")).toBe(join("/apps/App/", "target", "debug", "app.exe"));
  expect(exePath("/apps/App/", "app", "darwin")).toBe(join("/apps/App/", "target", "debug", "app"));
  expect(exePath("/apps/App/", "app", "linux")).toBe(join("/apps/App/", "target", "debug", "app"));
});
