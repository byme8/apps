import type { ChangedFile } from "../../../../workers/types";
import type { FakeRun, Scenario } from "../../script/step";
import { say, use } from "../../script/steps";
import { card, group } from "../tools/workers";

const FILES = 200;
const LEFT_OUT = 104;
const FORMAT = "bun x biome format --write .";
const LINT = "bun run lint";

function formatted(at: number): ChangedFile {
  const path = `src/parts/part-${String(at).padStart(3, "0")}.ts`;

  return {
    path,
    address: path,
    what: "changed",
    old: `export const part=${at}\n`,
    new: `export const part = ${at};\n`,
  };
}

const many: FakeRun = {
  id: "fake-many-files",
  name: "Format the whole project",
  script: `await step("format", () => sh("${FORMAT}"));`,
  groups: [
    group(
      50,
      { type: "step.start", step: 1, parent: 0, name: "format" },
      { type: "command.start", command: 1, parent: 1, text: FORMAT },
    ),
    group(
      300,
      { type: "command.end", command: 1, code: 0, ms: 1_290, characters: 0 },
      { type: "step.end", step: 1, ok: true, ms: 1_292 },
      {
        type: "changed",
        files: Array.from({ length: FILES }, (_, at) => formatted(at)),
        leftOut: LEFT_OUT,
        problem: "the project has more files than the index takes, so some may be missing",
      },
      { type: "end", state: "ok", ms: 1_310 },
    ),
  ],
};

const uncompared: FakeRun = {
  id: "fake-uncompared",
  name: "Format the source",
  script: `await step("format", () => sh("${FORMAT}"));`,
  groups: [
    group(
      50,
      { type: "step.start", step: 1, parent: 0, name: "format" },
      { type: "command.start", command: 1, parent: 1, text: FORMAT },
      { type: "command.end", command: 1, code: 0, ms: 410, characters: 0 },
      { type: "step.end", step: 1, ok: true, ms: 412 },
      {
        type: "changed",
        files: [],
        leftOut: 0,
        problem: "The state of the source files before this run is not known.",
      },
      { type: "end", state: "ok", ms: 420 },
    ),
  ],
};

const unstarted: FakeRun = {
  id: "fake-unstarted",
  name: "Count the lines",
  script: `await step("count", () => sh("wc -l notes.md");`,
  groups: [],
};

const allowed: FakeRun = {
  id: "fake-allowed",
  name: "Look for warnings, then build",
  script: `
    await step("lint", () => sh("${LINT}", { allowFail: true }));
    await step("build", () => sh("cargo build"));
  `,
  groups: [
    group(
      50,
      { type: "step.start", step: 1, parent: 0, name: "lint" },
      { type: "command.start", command: 1, parent: 1, text: LINT },
      { type: "command.line", command: 1, line: "3 warnings" },
    ),
    group(
      300,
      { type: "command.end", command: 1, code: 1, ms: 820, characters: 412 },
      { type: "step.end", step: 1, ok: true, ms: 822 },
      { type: "step.start", step: 2, parent: 0, name: "build" },
      { type: "command.start", command: 2, parent: 2, text: "cargo build" },
      { type: "command.end", command: 2, code: 0, ms: 1_900, characters: 90 },
      { type: "step.end", step: 2, ok: true, ms: 1_902 },
      { type: "end", state: "ok", ms: 2_730 },
    ),
  ],
};

export const workerEnds: Scenario[] = [
  {
    name: "worker-many-files",
    about: "Runs a worker during which more source files change than are listed",
    steps: [
      use(
        card(many, {
          report: `ok · format 1.3 s\nchanged during this run, ${FILES + LEFT_OUT} source files`,
        }),
      ),
      say("The whole project is formatted."),
    ],
  },
  {
    name: "worker-uncompared",
    about: "Runs a worker whose source files cannot be compared",
    steps: [
      use(card(uncompared, { report: "ok · format 0.4 s" })),
      say("The source is formatted, as far as I can tell."),
    ],
  },
  {
    name: "worker-unstarted",
    about: "Runs a worker whose script has an error and does not start",
    steps: [
      use(card(unstarted, { outcome: "failed", report: "line 1: expected ) but found ;" })),
      say("I forgot a bracket."),
    ],
  },
  {
    name: "worker-allowed",
    about: "Runs a worker with a command that may fail, and does",
    steps: [
      use(card(allowed, { report: "ok · lint 0.8 s · build 1.9 s" })),
      say("It builds, with three warnings."),
    ],
  },
];
