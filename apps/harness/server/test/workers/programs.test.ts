import assert from "node:assert/strict";
import { existsSync, mkdirSync, mkdtempSync, realpathSync, rmSync, writeFileSync } from "node:fs";
import { tmpdir } from "node:os";
import { dirname, join } from "node:path";
import { after, before, test } from "node:test";
import { checkCommand } from "../../src/workers/laws/guard";
import type { Sources } from "../../src/workers/types";

const root = realpathSync(mkdtempSync(join(tmpdir(), "worker-programs-")));
const policy = { ruleFiles: [], ownFolders: [], closed: [], fileRules: {} };
const HALTED = /^\[RULE-indexed-file\] .+ and the run was stopped\./;

const sources: Sources = {
  indexed: async (paths) =>
    paths.flatMap((path, at) =>
      path.endsWith(".ts") && existsSync(path) ? [{ at, address: path, inside: 0 }] : [],
    ),
  keep: async () => {},
  compare: async () => ({ files: [], leftOut: 0 }),
};

before(() => {
  for (const file of ["src/a.ts", "docs/a.ts", "notes.md", "plain/b.md"]) {
    mkdirSync(dirname(join(root, file)), { recursive: true });
    writeFileSync(join(root, file), "foo\n");
  }
});

after(() => rmSync(root, { recursive: true, force: true }));

async function verdict(command: string): Promise<string> {
  try {
    await checkCommand(command, { cwd: root, project: root, work: root, policy, sources });

    return "pass";
  } catch (error) {
    const { name, message } = error as Error;

    return name === "Refused" ? message : `crashed: ${message}`;
  }
}

const PRINTERS =
  "cat gcat less more nl bat head ghead tail gtail strings xxd hexdump od base64 sort uniq cut " +
  "rev tac paste column fold fmt pr expand unexpand iconv lam look vis unvis ul uuencode " +
  "b64encode zless zmore bzless view rview";

const CHANGERS = "tee gtee truncate shred patch ed ex vi vim nvim nano emacs sponge pico mg mkfile";

const WRITING = [
  "dd if=notes.md of=FILE",
  "gdd bs=1k if=notes.md of=FILE",
  "sort notes.md -o FILE",
  "sort -oFILE notes.md",
  "sort -uo FILE notes.md",
  "sort --output=FILE notes.md",
  "sort --output FILE notes.md",
  "curl -o FILE https://example.com/a",
  "curl -sSLo FILE https://example.com/a",
  "curl -oFILE https://example.com/a",
  "curl --output FILE https://example.com/a",
  "uniq notes.md FILE",
  "ditto notes.md FILE",
];

const READING = ["dd if=FILE", "gdd if=FILE of=copy.txt", "dd if=FILE | wc -l"];

async function checkAll(commands: string[]): Promise<void> {
  for (const command of commands) {
    assert.match(await verdict(command.replace("FILE", "src/a.ts")), HALTED, command);
    assert.doesNotMatch(await verdict(command.replace("FILE", "plain/b.md")), HALTED, command);
  }
}

test("a program that prints is stopped at an indexed file, and only there", () =>
  checkAll(PRINTERS.split(" ").map((name) => `${name} FILE`)));

test("a program that changes files is stopped at an indexed file, and only there", () =>
  checkAll(CHANGERS.split(" ").map((name) => `${name} FILE`)));

test("dd, curl, sort and ditto do not write into an indexed file", () => checkAll(WRITING));
test("dd does not print an indexed file", () => checkAll(READING));

test("ditto does not copy a folder over indexed files, and may copy to a new one", async () => {
  assert.match(await verdict("ditto src docs"), HALTED);
  assert.equal(await verdict("ditto src copy"), "pass");
  assert.equal(await verdict("ditto plain docs"), "pass");
});
