import { join } from "node:path";
import { fileURLToPath } from "node:url";

const CORE_URL = "ssh://git@github.com/NoBS-OS/core.git";
const CORE_CRATES = ["ui-kit-gpui", "ui-kit-terminal", "build-icon"];

export type Exception = { command: string; reason: string };

export type AppConfig = {
  root: string;
  exe: string;
  profileArgs: string[];
  featureArgs: string[];
  env: Record<string, string>;
  exceptions: Exception[];
  sourceDirs: string[];
  macSigningIdentity?: string;
  macMenuBarAgent?: boolean;
  macUsageDescriptions?: Record<string, string>;
};

export function rootOf(toolsUrl: string): string {
  return fileURLToPath(new URL("..", toolsUrl));
}

export function exePath(root: string, name: string, platform: NodeJS.Platform = process.platform): string {
  const suffix = platform === "win32" ? ".exe" : "";
  return join(root, "target", "debug", `${name}${suffix}`);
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

export function localKitArgs(root: string, enabled = process.env.NOBS_LOCAL_KIT === "1"): string[] {
  if (!enabled) return [];
  const core = join(root, "..", "Core").replaceAll("\\", "/");
  return CORE_CRATES.flatMap((crate) => ["--config", `patch."${CORE_URL}".${crate}.path="${core}/${crate}"`]);
}

export function withLocalKit(args: string[], local: string[]): string[] {
  const [subcommand, ...rest] = args;
  if (local.length === 0 || subcommand === undefined || subcommand === "fmt") return args;
  return [subcommand, ...local, ...rest];
}

export function cargo(config: AppConfig, args: string[], inherit = true) {
  return Bun.spawnSync(["cargo", ...withLocalKit(args, localKitArgs(config.root))], {
    cwd: config.root,
    env: cargoEnv(config),
    stdout: inherit ? "inherit" : "pipe",
    stderr: inherit ? "inherit" : "pipe",
  });
}
