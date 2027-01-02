import { copyFileSync, mkdirSync } from "node:fs";
import { join } from "node:path";

import { gradle } from "./gradle";
import { type BuildType, buildRust } from "./rust";
import { ANDROID_TARGET_DIR, APP_ROOT, missing } from "./sdk";

const LOCKF = "/usr/bin/lockf";
const LOCKED = 75;

const assemble = { debug: ":app:assembleDebug", release: ":app:assembleRelease" };
const unitTests = ":app:testDebugUnitTest";

export type Order = { type: BuildType; test?: boolean; copyTo?: string };

export function apkOf(type: BuildType): string {
  return join(APP_ROOT, "app", "build", "outputs", "apk", type, `app-${type}.apk`);
}

async function underLock(order: Order, wait: string[]): Promise<number> {
  const lock = join(ANDROID_TARGET_DIR, "build.lock");
  const builder = ["bun", import.meta.path, JSON.stringify(order)];

  mkdirSync(ANDROID_TARGET_DIR, { recursive: true });

  return await Bun.spawn([LOCKF, "-s", "-k", ...wait, lock, ...builder], {
    stdio: ["inherit", "inherit", "inherit"],
  }).exited;
}

export async function build(order: Order): Promise<boolean> {
  const gaps = missing();

  if (gaps.length > 0) {
    console.error(`nothing was started\n${gaps.join("\n")}`);

    return false;
  }

  let exit = await underLock(order, ["-t", "0"]);

  if (exit === LOCKED) {
    console.log("another build is running; waiting for it");
    exit = await underLock(order, []);
  }

  return exit === 0;
}

async function buildNow({ type, test, copyTo }: Order): Promise<void> {
  buildRust(type);
  await gradle(assemble[type], ...(test ? [unitTests] : []));

  if (copyTo) {
    copyFileSync(apkOf(type), copyTo);
  }

  console.log(`built ${apkOf(type)}`);
}

if (import.meta.main) {
  try {
    await buildNow(JSON.parse(process.argv[2] ?? "{}") as Order);
  } catch (error) {
    console.error((error as Error).message);
    process.exit(1);
  }
}
