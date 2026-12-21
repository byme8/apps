import { join } from "node:path";
import { mkdirSync } from "node:fs";
import { basename } from "node:path";
import { type AppConfig, TARGET_DIR, cargo, cargoEnv, commandArgs } from "./app-config";
import { bundle, launchExe } from "./bundle-mac";
import { runStyle } from "./code-style";
import { install } from "./install";
import { NOTICES_FILE, writeNotices } from "./notices";
import { runSnapshots } from "./snapshot";
import { stopRunning } from "./stop-running";

const SHOT = join(import.meta.dir, "shot.ts");

function exitWith(result: { exitCode: number | null }): never {
  process.exit(result.exitCode ?? 1);
}

export function splitShotArgs(rest: string[]): { shotArgs: string[]; appArgs: string[] } {
  const split = rest.indexOf("--");
  return {
    shotArgs: split < 0 ? rest : rest.slice(0, split),
    appArgs: split < 0 ? [] : rest.slice(split + 1),
  };
}

export async function runDev(config: AppConfig) {
  const args = commandArgs(config);
  const exe = launchExe(config);
  const build = () => {
    const result = cargo(config, args.build);
    if (result.exitCode !== 0) exitWith(result);
    bundle(config);
  };
  const [command, ...rest] = process.argv.slice(2);
  switch (command) {
    case "build":
      build();
      process.exit(0);
    case "test":
      exitWith(cargo(config, [...args.test, ...rest, ...(rest.includes("--") ? [] : ["--"]), "--test-threads=1"]));
    case "lint":
      exitWith(cargo(config, args.lint));
    case "style":
      process.exit(runStyle(config, rest.includes("--fix")));
    case "run":
      build();
      exitWith(Bun.spawnSync([exe, ...rest], { cwd: config.root, env: cargoEnv(config), stdio: ["inherit", "inherit", "inherit"] }));
    case "restart": {
      const stopped: number[] = [];
      for (const path of new Set([config.exe, exe])) stopped.push(...(await stopRunning(path)));
      if (stopped.length > 0) console.log(`stopped ${stopped.join(", ")}`);
      build();
      exitWith(Bun.spawnSync([exe, ...rest], { cwd: config.root, env: cargoEnv(config), stdio: ["inherit", "inherit", "inherit"] }));
    }
    case "shot":
      build();
      const { shotArgs, appArgs } = splitShotArgs(rest);
      exitWith(Bun.spawnSync(["bun", SHOT, ...shotArgs, "--", config.exe, ...appArgs], { cwd: config.root, env: cargoEnv(config), stdio: ["inherit", "inherit", "inherit"] }));
    case "release":
      exitWith(cargo(config, args.release));
    case "install":
      process.exit(await install(config));
    case "notices": {
      const dir = join(TARGET_DIR, "notices");
      mkdirSync(dir, { recursive: true });
      const out = rest[0] ?? join(dir, `${basename(config.exe, ".exe")}-${NOTICES_FILE}`);
      writeNotices(config, out);
      console.log(`notices  ${out}`);
      process.exit(0);
    }
    case "snapshot": {
      if (process.platform === "win32") build();
      const { scenes } = await import(join(config.root, "tools", "snapshots.ts"));
      process.exit(await runSnapshots(config, scenes, rest));
    }
    default:
      console.error("usage: bun tools/dev.ts build|test|lint|style|run|restart|shot|release|install|notices|snapshot [args]");
      process.exit(2);
  }
}
