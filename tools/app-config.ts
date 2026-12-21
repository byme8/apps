import { join } from "node:path";
import { fileURLToPath } from "node:url";

export const WORKSPACE_ROOT = fileURLToPath(new URL("..", import.meta.url));
export const TARGET_DIR = join(WORKSPACE_ROOT, "target");

export type Exception = { command: string; reason: string };

export type AppConfig = {
  root: string;
  exe: string;
  profileArgs: string[];
  featureArgs: string[];
  env: Record<string, string>;
  exceptions: Exception[];
  sourceDirs: string[];
  folderLimit?: number;
  styledDirs?: string[];
  typeCheckedDirs?: string[];
  macSigningIdentity?: string;
  macMenuBarAgent?: boolean;
  macUsageDescriptions?: Record<string, string>;
  windowsConsoleBin?: string;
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
  return {
    build: ["build", ...build],
    test: ["test", ...build],
    lint: ["clippy", "--all-targets", ...build, "--", "-D", "warnings"],
    release: ["build", "--release", ...config.featureArgs],
  };
}

export function cargoEnv(config: AppConfig): Record<string, string | undefined> {
  return { ...process.env, ...config.env };
}

export function cargo(config: AppConfig, args: string[], inherit = true) {
  return Bun.spawnSync(["cargo", ...args], {
    cwd: config.root,
    env: cargoEnv(config),
    stdout: inherit ? "inherit" : "pipe",
    stderr: inherit ? "inherit" : "pipe",
  });
}
