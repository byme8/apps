import { mkdirSync, rmSync } from "node:fs";
import { join } from "node:path";

import { WORKSPACE_ROOT } from "../../../tools/app-config";
import { ABI, ANDROID_TARGET_DIR, APP_ROOT, CARGO, RUST_TARGET, STRIP, rustEnv } from "./sdk";

export type BuildType = "debug" | "release";

const CRATE = "harness-remote-ffi";
const LIBRARY = "libharness_remote_ffi.so";

function run(command: string[]): void {
  const result = Bun.spawnSync(command, {
    cwd: WORKSPACE_ROOT,
    env: rustEnv(),
    stdio: ["ignore", "inherit", "inherit"],
  });

  if (result.exitCode !== 0) {
    throw new Error(`${command.slice(0, 2).join(" ")} failed (exit ${result.exitCode})`);
  }
}

export function buildRust(type: BuildType): void {
  const profile = type === "release" ? ["--release"] : [];
  const library = join(ANDROID_TARGET_DIR, RUST_TARGET, type, LIBRARY);
  const out = join(APP_ROOT, "app", "build", "rust", type);
  const bindings = join(out, "kotlin");
  const packed = join(out, "jniLibs", ABI);
  const bindgen = ["--features", "bindgen", "--bin", "harness-remote-bindgen"];
  const generate = ["generate", library, "--language", "kotlin", "--no-format"];

  run([CARGO, "build", "-p", CRATE, "--lib", "--target", RUST_TARGET, ...profile]);

  rmSync(out, { recursive: true, force: true });
  mkdirSync(packed, { recursive: true });
  run([CARGO, "run", "-q", "-p", CRATE, ...bindgen, "--", ...generate, "--out-dir", bindings]);
  run([STRIP, "--strip-unneeded", "-o", join(packed, LIBRARY), library]);
}
