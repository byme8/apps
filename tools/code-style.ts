import { join } from "node:path";

import { type AppConfig, WORKSPACE_ROOT } from "./app-config";

const ESLINT = ["eslint", "--config", join(WORKSPACE_ROOT, "eslint.config.mjs")];

function styledFolders(config: AppConfig): string[] {
  return (config.styledDirs ?? []).map((dir) => join(config.root, dir));
}

function countFiles(folder: string): number {
  return [...new Bun.Glob("**/*.{ts,tsx}").scanSync(folder)].length;
}

function runTool(command: string[], cwd = WORKSPACE_ROOT): string[] {
  const result = Bun.spawnSync(["bun", "x", "--no-install", ...command], {
    cwd,
    stdout: "pipe",
    stderr: "pipe",
  });

  if (result.exitCode === 0) {
    return [];
  }

  return [`${command[0]} failed:\n${result.stdout.toString()}${result.stderr.toString()}`];
}

export function checkCodeStyle(config: AppConfig): string[] {
  const folders = styledFolders(config);
  const projects = (config.typeCheckedDirs ?? []).map((dir) => join(config.root, dir));

  return [
    ...runTool(["prettier", "--check", ...folders]),
    ...runTool([...ESLINT, "--max-warnings", "0", ...folders]),
    ...projects.flatMap((project) => runTool(["tsc", "--noEmit"], project)),
  ];
}

function fixCodeStyle(config: AppConfig): void {
  const folders = styledFolders(config);
  const format = ["prettier", "--write", ...folders];

  runTool(format);
  runTool([...ESLINT, "--fix", ...folders]);
  runTool(format);
}

export function runStyle(config: AppConfig, fix: boolean): number {
  if (!config.styledDirs) {
    console.log("this app sets no styledDirs, so it has no code style to check");

    return 0;
  }

  if (fix) {
    fixCodeStyle(config);
  }

  const failures = checkCodeStyle(config);
  const files = styledFolders(config).reduce((sum, folder) => sum + countFiles(folder), 0);
  const verdict = failures.length === 0 ? "PASS" : "FAIL";

  for (const failure of failures) {
    console.error(failure);
  }

  console.log(`${verdict}  code style  (${files} files in ${config.styledDirs.join(", ")})`);

  return failures.length === 0 ? 0 : 1;
}
