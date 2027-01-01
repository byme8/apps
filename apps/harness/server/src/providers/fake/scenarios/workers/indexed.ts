import type { FakeRun, Scenario } from "../../script/step";
import { say, use } from "../../script/steps";
import { card, group } from "../tools/workers";

const FILE = "src/server/link.rs";
const SED = `sed -i '' 's/serve/run/' ${FILE}`;

const REASON =
  `[RULE-indexed-file] ${FILE} is an indexed source file, so it was not changed and the run ` +
  `was stopped. Use the symbol tools: read with the address ${FILE}#<name> gives one symbol ` +
  "of it, outline names them, and edit changes them, with the address and mark that read gave.";

const stopped: FakeRun = {
  id: "fake-indexed-refused",
  name: "Rename a method of the link",
  script: `
    await step("rename", () => sh(${JSON.stringify(SED)}));
    await step("build", () => sh("cargo build"));
  `,
  groups: [
    group(
      50,
      { type: "step.start", step: 1, parent: 0, name: "rename" },
      { type: "refused", parent: 1, what: SED, reason: REASON },
      { type: "step.end", step: 1, ok: false, ms: 12, error: REASON },
      { type: "end", state: "refused", ms: 60, error: REASON },
    ),
  ],
};

const OLD = "pub fn serve(port:u16)->Link {\n    Link { port }\n}\n";
const NEW = "pub fn serve(port: u16) -> Link {\n    Link { port }\n}\n";

const formatted: FakeRun = {
  id: "fake-indexed-changed",
  name: "Format the source and generate the types",
  script: `
    await step("format", () => sh("cargo fmt"));
    await step("types", () => sh("bun tools/types-gen.ts"));
  `,
  groups: [
    group(
      50,
      { type: "step.start", step: 1, parent: 0, name: "format" },
      { type: "command.start", command: 1, parent: 1, text: "cargo fmt" },
    ),
    group(
      600,
      { type: "command.end", command: 1, code: 0, ms: 590, characters: 0 },
      { type: "step.end", step: 1, ok: true, ms: 592 },
      { type: "step.start", step: 2, parent: 0, name: "types" },
      { type: "command.start", command: 2, parent: 2, text: "bun tools/types-gen.ts" },
    ),
    group(
      400,
      { type: "command.end", command: 2, code: 0, ms: 390, characters: 0 },
      { type: "step.end", step: 2, ok: true, ms: 391 },
      {
        type: "changed",
        files: [
          { path: FILE, address: FILE, what: "changed", old: OLD, new: NEW },
          { path: "web/types/large.ts", address: "web/types/large.ts", what: "changed" },
          {
            path: "web/types/keys.ts",
            address: "web/types/keys.ts",
            what: "changed",
            withheld: "your permission rules forbid reading it",
          },
          {
            path: "web/types/link.ts",
            address: "web/types/link.ts",
            what: "made",
            new: "export type Link = { port: number };\n",
          },
          {
            path: "web/types/old.ts",
            address: "web/types/old.ts",
            what: "deleted",
            old: "export type Old = { port: string };\n",
            new: "",
          },
        ],
        leftOut: 0,
      },
      { type: "end", state: "ok", ms: 1_050 },
    ),
  ],
};

const PLAN = "src/server/plan.rs";

const HELD =
  "[RULE-indexed-file] it holds 3 indexed source files, such as ../kit/src/server/link.rs, so it " +
  "was not removed and the run was stopped. rm, mv and remove(file) take source files only " +
  "inside the folder you work in, and mv only to a place inside it. Elsewhere use git rm or " +
  "git mv through sh. A file that git does not track yet needs git add first, then git rm -f.";

type Halted = { id: string; name: string; what: string; reason: string };

function halted({ id, name, what, reason }: Halted): FakeRun {
  return {
    id,
    name,
    script: `await ${what.split(" ")[0]}(${JSON.stringify(what.split("/").slice(1).join("/"))});`,
    groups: [
      group(
        50,
        { type: "refused", parent: 0, what, reason },
        { type: "end", state: "refused", ms: 40, error: reason },
      ),
    ],
  };
}

const read = halted({
  id: "fake-indexed-read",
  name: "Read the plan",
  what: `read <folder>/${PLAN}`,
  reason:
    `[RULE-indexed-file] ${PLAN} is an indexed source file, so it was not printed and the run ` +
    `was stopped. Use the symbol tools: read with the address ${PLAN}#<name> gives one symbol ` +
    "of it, outline names them, search and uses find them. In a script, find gives the lines " +
    "that match.",
});

const removed = halted({
  id: "fake-indexed-removed",
  name: "Remove the server",
  what: "remove <folder>/../kit/src/server",
  reason: HELD,
});

const CHANGED =
  `${FILE}, web/types/large.ts, web/types/keys.ts, ` +
  "web/types/link.ts (new), web/types/old.ts (deleted)";

export const indexedWorkers: Scenario[] = [
  {
    name: "worker-indexed-functions",
    about: "Two stopped workers: one reads an indexed file, one removes a folder elsewhere",
    steps: [
      use(card(read, { outcome: "failed", report: "still running" })),
      use(card(removed, { outcome: "failed", report: `refused\n${HELD}` })),
      say("I go on with the symbol tools and git."),
    ],
  },
  {
    name: "worker-indexed-refused",
    about: "Runs a worker that is stopped because it changes an indexed source file",
    steps: [
      use(card(stopped, { outcome: "failed", report: `refused · rename 0.0 s\n${REASON}` })),
      say("I change it with the symbol tools instead."),
    ],
  },
  {
    name: "worker-changed-files",
    about: "Runs a worker during which source files are changed, made and deleted",
    steps: [
      use(
        card(formatted, {
          report: `
            ok · format 0.6 s · types 0.4 s
            changed during this run, 5 source files: ${CHANGED}
          `,
        }),
      ),
      say("The source is formatted."),
    ],
  },
];
