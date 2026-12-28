import { mkdtemp, readFile, realpath, rm, writeFile } from "node:fs/promises";
import { tmpdir } from "node:os";
import { join, sep } from "node:path";

const HEARD = "heard.jsonl";

const SCRIPT = `const fs = require("node:fs");
const path = require("node:path");
const heard = path.join(__dirname, "${HEARD}");
fs.appendFileSync(heard, JSON.stringify({ argv: process.argv.slice(2) }) + "\\n");
process.stdin.on("data", (said) => fs.appendFileSync(heard, said));
process.stdin.on("end", () => process.exit(0));
setTimeout(() => process.exit(0), 1000);
`;

export type Line = { argv?: string[]; type?: string; [key: string]: unknown };

export type Cli = { path: string; heard(): Promise<Line[]> };

async function linesOf(file: string): Promise<Line[]> {
  const text = await readFile(file, "utf8");

  return text
    .split("\n")
    .filter((line) => line !== "")
    .map((line) => JSON.parse(line) as Line);
}

export async function withSilentCli(body: (cli: Cli) => Promise<void>): Promise<void> {
  const base = await realpath(tmpdir());
  const root = await mkdtemp(join(base, "harness-test-cli-"));
  const path = join(root, "cli.js");

  try {
    await writeFile(path, SCRIPT);
    await body({ path, heard: () => linesOf(join(root, HEARD)) });
  } finally {
    if (root.startsWith(`${base}${sep}harness-test-cli-`)) {
      await rm(root, { recursive: true, force: true });
    }
  }
}
