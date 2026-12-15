import { copyFileSync, existsSync, mkdirSync, mkdtempSync } from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";
import { type AppConfig, cargoEnv, commandArgs, localKitArgs, withLocalKit } from "./app-config";
import { type Difference, compareImage, compareLayout, writeLosslessWebp } from "./snapshot-compare";

const SHOT = join(import.meta.dir, "shot.ts");
export const WINDOW_SIZE = "1300x800";
const DEFAULT_SETTLE_MS = 1500;

export type Scene = {
  name: string;
  args: string[];
  env?: (scratch: string) => Record<string, string>;
  settle?: number;
  prepare?: (scratch: string) => Promise<string[] | void> | string[] | void;
};

function platformDir(): string {
  if (process.platform === "darwin") return "macos";
  if (process.platform === "win32") return "windows";
  return process.platform;
}

const ARG_SEPARATOR = "\u001f";

function captureHeadless(config: AppConfig, scene: Scene, outDir: string, scratch: string, args: string[]) {
  const testArgs = [...commandArgs(config).test, "snapshot_entry::snapshot_scene", "--", "--exact", "--nocapture"];
  const run = Bun.spawnSync(["cargo", ...withLocalKit(testArgs, localKitArgs(config.root))], {
    cwd: config.root,
    env: {
      ...cargoEnv(config),
      ...scene.env?.(scratch),
      UI_KIT_SNAPSHOT_SCENE: scene.name,
      UI_KIT_SNAPSHOT_ARGS: args.join(ARG_SEPARATOR),
      UI_KIT_SNAPSHOT_CWD: scratch,
      UI_KIT_SNAPSHOT_OUT: outDir,
    },
    stdout: "pipe",
    stderr: "pipe",
  });
  return run;
}

async function capture(config: AppConfig, scene: Scene, outDir: string) {
  const image = join(outDir, `${scene.name}.webp`);
  const txt = join(outDir, `${scene.name}.txt`);
  const scratch = join(outDir, `${scene.name}-scratch`);
  mkdirSync(scratch, { recursive: true });
  const extra = (await scene.prepare?.(scratch)) ?? [];
  if (process.platform !== "win32") {
    const run = captureHeadless(config, scene, outDir, scratch, [...scene.args, ...extra]);
    if (run.exitCode !== 0 || !existsSync(image) || !existsSync(txt)) {
      const output = `${run.stdout.toString()}\n${run.stderr.toString()}`.trim().split("\n").slice(-30).join("\n");
      throw new Error(`${scene.name}: headless capture failed\n${output}`);
    }
    return { image, txt };
  }
  const png = join(outDir, `${scene.name}.png`);
  const flags = [
    "--out",
    png,
    "--settle",
    String(scene.settle ?? DEFAULT_SETTLE_MS),
    "--size",
    WINDOW_SIZE,
    "--background",
  ];
  const run = Bun.spawnSync(["bun", SHOT, ...flags, "--", config.exe, ...scene.args, ...extra], {
    cwd: scratch,
    env: { ...cargoEnv(config), ...scene.env?.(scratch), UI_KIT_SNAPSHOT: txt },
    stdout: "pipe",
    stderr: "pipe",
  });
  if (run.exitCode !== 0 || !existsSync(png) || !existsSync(txt)) {
    throw new Error(`${scene.name}: capture failed\n${run.stderr.toString().trim()}`);
  }
  await writeLosslessWebp(png, image);
  return { image, txt };
}

export async function runSnapshots(config: AppConfig, scenes: Scene[], rest: string[]): Promise<number> {
  const update = rest.includes("--update");
  const only = rest.filter((a) => !a.startsWith("--"));
  const chosen = scenes.filter((s) => only.length === 0 || only.includes(s.name));
  if (chosen.length === 0) {
    console.error(`no scene named ${only.join(", ")}; scenes: ${scenes.map((s) => s.name).join(", ")}`);
    return 2;
  }
  const refDir = join(config.root, "snapshots", platformDir());
  const outDir = mkdtempSync(join(tmpdir(), "nobs-snapshots-"));
  mkdirSync(refDir, { recursive: true });
  let failed = 0;
  for (const scene of chosen) {
    let differences: Difference[];
    try {
      const { image, txt } = await capture(config, scene, outDir);
      const refImage = join(refDir, `${scene.name}.webp`);
      const refTxt = join(refDir, `${scene.name}.txt`);
      if (update) {
        await writeLosslessWebp(image, refImage);
        copyFileSync(txt, refTxt);
        console.log(`updated  ${scene.name}`);
        continue;
      }
      differences = [
        compareLayout(refTxt, txt),
        await compareImage(refImage, image, join(outDir, `${scene.name}.diff.webp`)),
      ].filter((d): d is Difference => d !== null);
      if (differences.length > 0) {
        console.log(`  actual ${image}`);
      }
    } catch (error) {
      differences = [{ kind: "missing", detail: (error as Error).message }];
    }
    if (differences.length === 0) {
      console.log(`PASS  ${scene.name}`);
      continue;
    }
    failed++;
    console.log(`FAIL  ${scene.name}`);
    for (const d of differences) console.log(`  ${d.kind}: ${d.detail.replaceAll("\n", "\n  ")}`);
  }
  if (!update) console.log(`\n${chosen.length - failed} of ${chosen.length} scenes match (${outDir})`);
  return failed === 0 ? 0 : 1;
}
