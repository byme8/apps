import { join } from "node:path";
import { fileURLToPath } from "node:url";

export const WORKSPACE_ROOT = fileURLToPath(new URL("..", import.meta.url));
export const TARGET_DIR = join(WORKSPACE_ROOT, "target");

export type Exception = { command: string; reason: string };

export type Bundled = "phosphor" | "inter" | "symbols";

export type NoticesConfig = { bundled: Bundled[]; npm: string[]; files: string[]; withoutText: string[] };

export type AppConfig = {
  root: string;
  cargoRoot?: string;
  exe: string;
  profileArgs: string[];
  featureArgs: string[];
  commandFeatures?: Partial<Record<"test" | "lint" | "snapshot", string[]>>;
  env: Record<string, string>;
  exceptions: Exception[];
  sourceDirs: string[];
  folderLimit?: number;
  styledDirs?: string[];
  typeCheckedDirs?: string[];
  macSigningIdentity?: string;
  macMenuBarAgent?: boolean;
  macUsageDescriptions?: Record<string, string>;
  macAllowsLocalNetworking?: boolean;
  windowsConsoleBin?: string;
  notices?: NoticesConfig;
  mustBeClosed?: boolean;
};

export function rootOf(toolsUrl: string): string {
  return fileURLToPath(new URL("..", toolsUrl));
}

export function exePath(name: string, platform: NodeJS.Platform = process.platform, targetDir = TARGET_DIR): string {
  const suffix = platform === "win32" ? ".exe" : "";
  return join(targetDir, "debug", `${name}${suffix}`);
}

export function buildArgs(config: AppConfig): string[] {
  return [...config.profileArgs, ...config.featureArgs];
}

export function commandArgs(config: AppConfig) {
  const build = buildArgs(config);
  const own = (command: "test" | "lint" | "snapshot") => {
    const features = config.commandFeatures?.[command];
    return features ? [...build, "--features", features.join(",")] : build;
  };
  return {
    build: ["build", ...build],
    test: ["test", ...own("test")],
    lint: ["clippy", "--all-targets", ...own("lint"), "--", "-D", "warnings"],
    snapshot: ["build", ...own("snapshot")],
    release: ["build", "--release", ...config.featureArgs],
  };
}

export function cargoEnv(config: AppConfig): Record<string, string | undefined> {
  return { ...process.env, ...config.env };
}

export function cargo(config: AppConfig, args: string[], inherit = true) {
  return Bun.spawnSync(["cargo", ...args], {
    cwd: config.cargoRoot ?? config.root,
    env: cargoEnv(config),
    stdout: inherit ? "inherit" : "pipe",
    stderr: inherit ? "inherit" : "pipe",
  });
}
