import { WORKSPACE_ROOT } from "../../../tools/app-config";

export function formatted(text: string, file: string): string {
  const done = Bun.spawnSync(["bun", "x", "--no-install", "prettier", "--stdin-filepath", file], {
    cwd: WORKSPACE_ROOT,
    stdin: Buffer.from(text),
    stderr: "inherit",
  });

  if (done.exitCode !== 0) {
    throw new Error(`prettier could not format ${file}`);
  }

  return done.stdout.toString();
}
