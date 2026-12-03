import { tmpdir } from "node:os";
import { join } from "node:path";
import { type AppConfig, cargo, cargoEnv, commandArgs } from "../../Core/tools/app-config";
import { buildDemoRepo } from "./demo-repo";

const SHOT = join(import.meta.dir, "..", "..", "Core", "tools", "shot.ts");

export async function runDemo(config: AppConfig, rest: string[]): Promise<never> {
  const build = cargo(config, commandArgs(config).build);
  if (build.exitCode !== 0) process.exit(build.exitCode ?? 1);
  const repo = await buildDemoRepo();
  const appArgs = [repo, "--compare", "refs/heads/main", "refs/heads/feature/greetings", ...rest.filter((a) => a !== "shot")];
  const stdio: ["inherit", "inherit", "inherit"] = ["inherit", "inherit", "inherit"];
  const shot = rest.includes("shot");
  const out = join(tmpdir(), "nobs-git-demo.png");
  const cmd = shot
    ? ["bun", SHOT, "--out", out, "--settle", "2500", "--", config.exe, ...appArgs]
    : [config.exe, ...appArgs];
  const result = Bun.spawnSync(cmd, { cwd: config.root, env: cargoEnv(config), stdio });
  process.exit(result.exitCode ?? 1);
}
