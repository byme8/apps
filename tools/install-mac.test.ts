import { expect, test } from "bun:test";
import { mkdtempSync, rmSync } from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";
import type { AppConfig } from "./app-config";
import { whyNotNow } from "./install-mac";

const PLAIN: AppConfig = {
  root: "/apps/harness",
  exe: "/target/debug/aharness",
  profileArgs: [],
  featureArgs: [],
  env: {},
  exceptions: [],
  sourceDirs: [],
};

// TEST_POINT: an install must not end a running Harness, which loses what is being written.
test("an app that must be closed is not replaced while it runs", async () => {
  if (process.platform !== "darwin") return;
  const dir = mkdtempSync(join(tmpdir(), "a-install-test-"));
  const exe = join(dir, `ainstall-${process.pid % 1000}`);
  Bun.spawnSync(["cp", process.execPath, exe]);
  const app = Bun.spawn([exe, "-e", "await Bun.sleep(30_000)"], { stdio: ["ignore", "ignore", "ignore"] });
  try {
    await Bun.sleep(300);
    expect(whyNotNow({ ...PLAIN, mustBeClosed: true }, [exe])).toBe(`Harness is open (${app.pid}). Quit it and install again.`);
    expect(app.exitCode).toBeNull();
    expect(whyNotNow(PLAIN, [exe])).toBeUndefined();
  } finally {
    app.kill();
    await app.exited;
  }
  expect(whyNotNow({ ...PLAIN, mustBeClosed: true }, [exe])).toBeUndefined();
  rmSync(dir, { recursive: true, force: true });
});
