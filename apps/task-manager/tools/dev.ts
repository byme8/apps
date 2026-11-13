import { BUILD_ARGS, EXE, RELEASE_ARGS, ROOT, cargo, cargoEnv } from "./cargo-args";

export const LINT_ARGS = ["clippy", "--all-targets", ...BUILD_ARGS, "--", "-D", "warnings"];
export const TEST_ARGS = ["test", ...BUILD_ARGS];
export const BUILD_STEP_ARGS = ["build", ...BUILD_ARGS];

const KIT_SHOT = `${ROOT}../../DiskCleanup/crates/ui-kit-gpui/tools/shot.ts`;

function exitWith(result: { exitCode: number | null }) {
  process.exit(result.exitCode ?? 1);
}

function build() {
  const result = cargo(BUILD_STEP_ARGS);
  if (result.exitCode !== 0) exitWith(result);
}

if (import.meta.main) {
  const [command, ...rest] = process.argv.slice(2);
  switch (command) {
    case "build":
      exitWith(cargo(BUILD_STEP_ARGS));
    case "test":
      exitWith(cargo([...TEST_ARGS, ...rest, ...(rest.includes("--") ? [] : ["--"]), "--test-threads=1"]));
    case "lint":
      exitWith(cargo(LINT_ARGS));
    case "run":
      build();
      exitWith(Bun.spawnSync([EXE, ...rest], { cwd: ROOT, env: cargoEnv(), stdio: ["inherit", "inherit", "inherit"] }));
    case "shot":
      build();
      exitWith(Bun.spawnSync(["bun", KIT_SHOT, ...rest, "--", EXE], { cwd: ROOT, stdio: ["inherit", "inherit", "inherit"] }));
    case "release":
      exitWith(cargo(["build", ...RELEASE_ARGS]));
    default:
      console.error("usage: bun tools/dev.ts build|test|lint|run|shot|release [args]");
      process.exit(2);
  }
}
