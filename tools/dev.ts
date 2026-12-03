import { join } from "node:path";
import { type AppConfig, cargo, cargoEnv, commandArgs } from "./app-config";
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
  const build = () => {
    const result = cargo(config, args.build);
    if (result.exitCode !== 0) exitWith(result);
  };
  const [command, ...rest] = process.argv.slice(2);
  switch (command) {
    case "build":
      exitWith(cargo(config, args.build));
    case "test":
      exitWith(cargo(config, [...args.test, ...rest, ...(rest.includes("--") ? [] : ["--"]), "--test-threads=1"]));
    case "lint":
      exitWith(cargo(config, args.lint));
    case "run":
      build();
      exitWith(Bun.spawnSync([config.exe, ...rest], { cwd: config.root, env: cargoEnv(config), stdio: ["inherit", "inherit", "inherit"] }));
    case "restart": {
      const stopped = await stopRunning(config.exe);
      if (stopped.length > 0) console.log(`stopped ${stopped.join(", ")}`);
      build();
      exitWith(Bun.spawnSync([config.exe, ...rest], { cwd: config.root, env: cargoEnv(config), stdio: ["inherit", "inherit", "inherit"] }));
    }
    case "shot":
      build();
      const { shotArgs, appArgs } = splitShotArgs(rest);
      exitWith(Bun.spawnSync(["bun", SHOT, ...shotArgs, "--", config.exe, ...appArgs], { cwd: config.root, env: cargoEnv(config), stdio: ["inherit", "inherit", "inherit"] }));
    case "release":
      exitWith(cargo(config, args.release));
    default:
      console.error("usage: bun tools/dev.ts build|test|lint|run|restart|shot|release [args]");
      process.exit(2);
  }
}
