import { readFileSync, readdirSync } from "node:fs";
import { dirname, join } from "node:path";
import { type AppConfig, cargo, commandArgs } from "./app-config";
import { checkDocsInvalidation, checkFreshness } from "./check-fresh";
import { checkCodeStyle } from "./code-style";

const LINE_LIMIT = 256;
const SOURCE_EXTENSIONS = [".rs", ".ts", ".tsx", ".kt", ".wgsl", ".hlsl"];

type Part = { name: string; failures: string[]; summary?: string };
export type Check = { name: string; check: () => string[] };

function sourceFiles(dir: string): string[] {
  const found: string[] = [];
  for (const entry of readdirSync(dir, { withFileTypes: true })) {
    const path = join(dir, entry.name);
    if (entry.isDirectory()) found.push(...sourceFiles(path));
    else if (SOURCE_EXTENSIONS.some((ext) => entry.name.endsWith(ext))) found.push(path);
  }
  return found;
}

function named({ root }: AppConfig, path: string): string {
  return path.startsWith(root) ? path.slice(root.length) : path;
}

export function checkLines(config: AppConfig): string[] {
  const files = config.sourceDirs.flatMap((dir) => sourceFiles(join(config.root, dir)));
  return files.flatMap((file) => {
    const lines = readFileSync(file, "utf8").split("\n").length - 1;
    return lines > LINE_LIMIT ? [`${named(config, file)}: ${lines} lines (limit ${LINE_LIMIT})`] : [];
  });
}

export function checkFolders(config: AppConfig, limit: number): string[] {
  const files = config.sourceDirs.flatMap((dir) => sourceFiles(join(config.root, dir)));
  const counts = new Map<string, number>();

  for (const file of files) {
    const folder = dirname(file);

    counts.set(folder, (counts.get(folder) ?? 0) + 1);
  }

  return [...counts]
    .filter(([, count]) => count > limit)
    .map(([folder, count]) => `${named(config, folder)}: ${count} source files (limit ${limit})`);
}

export function optionalChecks(config: AppConfig): Check[] {
  const { folderLimit, styledDirs } = config;
  const checks: Check[] = [];

  if (folderLimit !== undefined) {
    checks.push({ name: "folder limit", check: () => checkFolders(config, folderLimit) });
  }

  if (styledDirs) {
    checks.push({ name: "code style", check: () => checkCodeStyle(config) });
  }

  return checks;
}

function checkCommand(config: AppConfig, args: string[]): string[] {
  const result = cargo(config, args, false);
  if (result.exitCode === 0) return [];
  return [`cargo ${args.join(" ")} failed:\n${result.stdout.toString()}${result.stderr.toString()}`];
}

export function runBuildCheck(config: AppConfig, ownChecks: Check[] = []) {
  const parts: Part[] = [];
  const run = (name: string, check: () => string[]) => parts.push({ name, failures: check() });

  run("line limit", () => checkLines(config));
  for (const { name, check } of [...optionalChecks(config), ...ownChecks]) run(name, check);
  run("format", () => checkCommand(config, ["fmt", "--check"]));
  run("lint", () => checkCommand(config, commandArgs(config).lint));
  run("licenses", () => checkCommand(config, ["deny", "check", "licenses"]));
  run("one build", () => checkFreshness(config));
  run("docs do not invalidate", () => checkDocsInvalidation(config));

  console.log("exceptions to the shared build arguments:");
  for (const exception of config.exceptions) console.log(`  ${exception.command}: ${exception.reason}`);
  console.log();
  for (const part of parts) {
    const verdict = part.failures.length === 0 ? "PASS" : "FAIL";
    console.log(`${verdict}  ${part.name}${part.summary ? `  (${part.summary})` : ""}`);
    for (const failure of part.failures) console.log(`      ${failure.replaceAll("\n", "\n      ")}`);
  }
  process.exit(parts.every((part) => part.failures.length === 0) ? 0 : 1);
}
