import { tmpdir } from "node:os";
import { join } from "node:path";
import { type AppConfig, cargo, cargoEnv, commandArgs } from "../../Core/tools/app-config";
import { DEMO_DIR, STATE_DIR, buildDemoRepo } from "./demo-repo";

const SHOT = join(import.meta.dir, "..", "..", "Core", "tools", "shot.ts");

export async function runDemo(config: AppConfig, rest: string[]): Promise<never> {
  const build = cargo(config, commandArgs(config).build);
  if (build.exitCode !== 0) process.exit(build.exitCode ?? 1);
  const repo = await buildDemoRepo();
  const start = rest.includes("start");
  const passed = rest.filter((a) => a !== "shot" && a !== "start");
  const appArgs = start
    ? passed
    : [repo, "--compare", "refs/heads/main", "refs/heads/feature/greetings", ...passed];
  const stdio: ["inherit", "inherit", "inherit"] = ["inherit", "inherit", "inherit"];
  const shot = rest.includes("shot");
  const popup = passed[passed.indexOf("--popup") + 1];
  const name = start ? "start" : passed.includes("--popup") && popup ? popup : "demo";
  const out = join(tmpdir(), `nobs-git-${name}.png`);
  const cmd = shot
    ? ["bun", SHOT, "--out", out, "--settle", "2500", "--", config.exe, ...appArgs]
    : [config.exe, ...appArgs];
  const env = { ...cargoEnv(config), NOBS_GIT_STATE_DIR: STATE_DIR };
  const result = Bun.spawnSync(cmd, { cwd: start ? DEMO_DIR : config.root, env, stdio });
  if (shot) console.log(out);
  process.exit(result.exitCode ?? 1);
}
