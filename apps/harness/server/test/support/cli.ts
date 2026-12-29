import { mkdtemp, readFile, realpath, rm, writeFile } from "node:fs/promises";
import { tmpdir } from "node:os";
import { join, sep } from "node:path";

const CLI = "cli.js";
const HEARD = "heard.jsonl";

const SCRIPT = `const fs = require("node:fs");
const path = require("node:path");
const heard = path.join(__dirname, "${HEARD}");
fs.appendFileSync(heard, JSON.stringify({ argv: process.argv.slice(2) }) + "\\n");
process.stdin.on("data", (said) => fs.appendFileSync(heard, said));
process.stdin.on("end", () => process.exit(0));
setTimeout(() => process.exit(0), 1000);
`;

const TOLD = "told.json";

const TELLING = `const fs = require("node:fs");
const path = require("node:path");
const file = path.join(__dirname, "${TOLD}");
const account = { email: "a@example.com", subscriptionType: "Claude Max", tokenSource: "oauth" };
const lines = require("node:readline").createInterface({ input: process.stdin });
const told = {
  initialize: () => ({ commands: [], models: [], account, settings_applied: true }),
  get_usage: () => {
    const [next, ...rest] = JSON.parse(fs.readFileSync(file, "utf8"));
    fs.writeFileSync(file, JSON.stringify(rest));
    return next;
  },
};
lines.on("line", (line) => {
  const { type, request_id, request } = JSON.parse(line);
  if (type === "control_request") {
    const answer = { subtype: "success", request_id, response: told[request.subtype]?.() ?? {} };
    console.log(JSON.stringify({ type: "control_response", response: answer }));
  }
});
lines.on("close", () => process.exit(0));
setTimeout(() => process.exit(0), 10000);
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

async function withCli(
  files: Record<string, string>,
  body: (cli: Cli) => Promise<void>,
): Promise<void> {
  const base = await realpath(tmpdir());
  const root = await mkdtemp(join(base, "harness-test-cli-"));
  const path = join(root, CLI);

  try {
    for (const [name, text] of Object.entries(files)) {
      await writeFile(join(root, name), text);
    }

    await body({ path, heard: () => linesOf(join(root, HEARD)) });
  } finally {
    if (root.startsWith(`${base}${sep}harness-test-cli-`)) {
      await rm(root, { recursive: true, force: true });
    }
  }
}

export function withSilentCli(body: (cli: Cli) => Promise<void>): Promise<void> {
  return withCli({ [CLI]: SCRIPT }, body);
}

export function withUsageCli(
  answers: object[],
  body: (path: string) => Promise<void>,
): Promise<void> {
  const files = { [CLI]: TELLING, [TOLD]: JSON.stringify(answers) };

  return withCli(files, ({ path }) => body(path));
}
