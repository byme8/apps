import { cpSync, mkdtempSync, renameSync, rmSync, writeFileSync } from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";

import { cargoEnv } from "../../../tools/app-config";
import { launchExe } from "../../../tools/bundle-mac";
import { build, type Rolldown } from "../web/node_modules/vite/dist/node/index.js";
import { config } from "./cargo-args";

const KEPT = 2;
const WEB = join(config.root, "web");

function buildApp(): number {
  const { exitCode } = Bun.spawnSync(["bun", join(import.meta.dir, "dev.ts"), "build"], {
    cwd: config.root,
    stdio: ["ignore", "inherit", "inherit"],
  });

  return exitCode ?? 1;
}

function show(folder: string, made: string, turn: number): void {
  cpSync(made, join(folder, String(turn)), { recursive: true });
  writeFileSync(join(folder, "next"), String(turn));
  renameSync(join(folder, "next"), join(folder, "now"));
  rmSync(join(folder, String(turn - KEPT)), { recursive: true, force: true });
}

async function watchWeb(folder: string): Promise<Rolldown.RolldownWatcher> {
  const made = join(folder, "made");

  process.chdir(WEB);

  const watcher = await build({
    root: WEB,
    logLevel: "error",
    build: { outDir: made, emptyOutDir: true, watch: {} },
  });

  if (!("on" in watcher)) {
    throw new Error("vite does not watch the web app");
  }

  let turn = 0;
  let isBroken = false;

  await new Promise<void>((shown) => {
    watcher.on("event", (event) => {
      if (event.code === "START") {
        isBroken = false;
      } else if (event.code === "ERROR") {
        isBroken = true;
        console.error(`not shown: ${event.error.message}`);
      } else if (event.code === "END" && !isBroken) {
        turn += 1;
        show(folder, made, turn);
        console.log(`shown ${turn}`);
        shown();
      }
    });
  });

  return watcher;
}

export async function live(args: string[]): Promise<number> {
  const built = buildApp();

  if (built !== 0) {
    return built;
  }

  const folder = mkdtempSync(join(tmpdir(), "harness-live-"));

  process.once("exit", () => rmSync(folder, { recursive: true, force: true }));
  process.once("SIGINT", () => process.exit(130));

  const watcher = await watchWeb(folder);

  const app = Bun.spawn([launchExe(config), ...args, "--live", folder], {
    cwd: config.root,
    env: cargoEnv(config),
    stdio: ["inherit", "inherit", "inherit"],
  });

  const code = await app.exited;

  await watcher.close();

  return code;
}
