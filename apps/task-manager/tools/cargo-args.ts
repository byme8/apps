export const ROOT = new URL("..", import.meta.url).pathname.replace(/^\/([A-Za-z]:)/, "$1");
export const PROFILE_ARGS: string[] = [];
export const FEATURE_ARGS: string[] = [];
export const BUILD_ARGS = [...PROFILE_ARGS, ...FEATURE_ARGS];
export const BUILD_ENV: Record<string, string> = {};
export const EXE = `${ROOT}target/debug/task_manager.exe`;
export const RELEASE_ARGS = ["--release", ...FEATURE_ARGS];

export const EXCEPTIONS = [
  {
    command: "release",
    reason: "packaging only; LLVM thin-LTO release profile, never used by a dev command",
  },
  {
    command: "lint",
    reason:
      "cargo compiles clippy's own check-mode units and cannot reuse build output; " +
      "build-check proves they stay fresh and never invalidate the build's units",
  },
  {
    command: "test",
    reason:
      "test builds enable gpui test-support and keep their own gpui build; " +
      "[profile.test] codegen-backend = \"llvm\" makes test units unwind panics (Cranelift cannot on Windows) " +
      "and does not touch the dev units that build and run use",
  },
];

export function cargoEnv(): Record<string, string | undefined> {
  return { ...process.env, ...BUILD_ENV };
}

export function cargo(args: string[], inherit = true) {
  return Bun.spawnSync(["cargo", ...args], {
    cwd: ROOT,
    env: cargoEnv(),
    stdout: inherit ? "inherit" : "pipe",
    stderr: inherit ? "inherit" : "pipe",
  });
}
