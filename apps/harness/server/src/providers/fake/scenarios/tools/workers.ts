import type { Happening } from "../../../../workers/types";
import type { FakeRun, RunGroup, Scenario } from "../../script/step";
import { ask, say, use } from "../../script/steps";
import { dedent, said } from "../../script/text";

export type Told = { outcome?: "completed" | "failed"; report: string };

const BUILD = "cargo build --package list";
const TESTS = 40;

export function group(after: number, ...events: Happening[]): RunGroup {
  return { after, events };
}

function lines(command: number, said: string[]): RunGroup[] {
  return said.map((line) => group(180, { type: "command.line", command, line }));
}

export function card(run: FakeRun, { outcome = "completed", report }: Told) {
  return {
    title: run.name,
    kind: "execute" as const,
    before: [],
    after: [said(dedent(report))],
    outcome,
    ms: 0,
    run: { ...run, script: dedent(run.script) },
  };
}

const COMPILED = ["Compiling scroll v0.1.0", "Compiling list v0.1.0", "Finished in 1.92s"];

const good: FakeRun = {
  id: "fake-good",
  name: "Build the list and run its tests",
  script: `
    await step("build", () => sh("${BUILD}"));
    await step("test", async () => {
      for (let at = 0; at < ${TESTS}; at += 10) {
        await sh(\`cargo test --package list part_\${at / 10}\`);
        progress(at + 10, ${TESTS}, "tests");
      }
    });
    log("nothing left to build");
    return "${TESTS} tests pass";
  `,
  groups: [
    group(
      50,
      { type: "progress", step: 0, done: 0, total: 2, label: "parts" },
      { type: "step.start", step: 1, parent: 0, name: "build" },
      { type: "command.start", command: 1, parent: 1, text: BUILD },
    ),
    ...lines(1, COMPILED),
    group(
      200,
      { type: "command.end", command: 1, code: 0, ms: 1920, characters: 96 },
      { type: "step.end", step: 1, ok: true, ms: 1924 },
      { type: "progress", step: 0, done: 1, total: 2, label: "parts" },
      { type: "step.start", step: 2, parent: 0, name: "test" },
    ),
    ...[0, 1, 2, 3].flatMap((part) => {
      const command = part + 2;
      const text = `cargo test --package list part_${part}`;

      return [
        group(100, { type: "command.start", command, parent: 2, text }),
        ...lines(command, [`test part_${part}::case_10 ... ok`]),
        group(
          150,
          { type: "command.end", command, code: 0, ms: 330, characters: 412 },
          { type: "progress", step: 2, done: (part + 1) * 10, total: TESTS, label: "tests" },
        ),
      ];
    }),
    group(
      100,
      { type: "step.end", step: 2, ok: true, ms: 1730 },
      { type: "progress", step: 0, done: 2, total: 2, label: "parts" },
      { type: "log", step: 0, text: "nothing left to build" },
      { type: "end", state: "ok", ms: 3_660, result: `${TESTS} tests pass` },
    ),
  ],
};

const failed: FakeRun = {
  id: "fake-failed",
  name: "Build the list",
  script: `await step("build", () => sh("${BUILD}"));`,
  groups: [
    group(
      50,
      { type: "step.start", step: 1, parent: 0, name: "build" },
      { type: "command.start", command: 1, parent: 1, text: BUILD },
    ),
    ...lines(1, ["Compiling list v0.1.0", "error[E0432]: unresolved import `scroll::Area`"]),
    group(
      400,
      { type: "command.end", command: 1, code: 101, ms: 2310, characters: 18_204 },
      { type: "step.end", step: 1, ok: false, ms: 2312, error: `command 1, exit 101: ${BUILD}` },
      { type: "end", state: "failed", ms: 2_315, error: `command 1, exit 101: ${BUILD}` },
    ),
  ],
};

const SIDES = ["server", "web", "core"];

const parallel: FakeRun = {
  id: "fake-parallel",
  name: "Check all three parts at once",
  script: `
    await step("check", () => Promise.all([
      step("server", () => sh("bun run check:server")),
      step("web", () => sh("bun run check:web")),
      step("core", () => sh("bun run check:core")),
    ]));
  `,
  groups: [
    group(
      50,
      { type: "step.start", step: 1, parent: 0, name: "check" },
      ...SIDES.flatMap((name, at): Happening[] => [
        { type: "step.start", step: at + 2, parent: 1, name },
        { type: "command.start", command: at + 1, parent: at + 2, text: `bun run check:${name}` },
      ]),
    ),
    ...[1, 2, 3, 1, 2, 3].map((command, at) =>
      group(200, { type: "command.line", command, line: `${10 * (at + 1)} files checked` }),
    ),
    ...[2, 1, 3].map((command, at) =>
      group(
        350,
        { type: "command.end", command, code: 0, ms: 1600 + at * 350, characters: 300 },
        { type: "step.end", step: command + 1, ok: true, ms: 1602 + at * 350 },
      ),
    ),
    group(
      50,
      { type: "step.end", step: 1, ok: true, ms: 2_360 },
      { type: "end", state: "ok", ms: 2_365 },
    ),
  ],
};

const PUSH = "git push --force origin main";
const REASON = "Harness refuses it, because the user's settings deny it.";

const refused: FakeRun = {
  id: "fake-refused",
  name: "Publish the list",
  script: `
    await step("look", () => sh("git status --short"));
    await step("publish", () => sh("${PUSH}"));
  `,
  groups: [
    group(
      50,
      { type: "step.start", step: 1, parent: 0, name: "look" },
      { type: "command.start", command: 1, parent: 1, text: "git status --short" },
    ),
    group(
      300,
      { type: "command.end", command: 1, code: 0, ms: 41, characters: 0 },
      { type: "step.end", step: 1, ok: true, ms: 43 },
      { type: "step.start", step: 2, parent: 0, name: "publish" },
      { type: "refused", parent: 2, what: PUSH, reason: REASON },
      { type: "step.end", step: 2, ok: false, ms: 3, error: REASON },
      { type: "end", state: "refused", ms: 350, error: REASON },
    ),
  ],
};

export const workers: Scenario[] = [
  {
    name: "worker",
    about: "Asks to run a worker, which builds, tests and ends well",
    steps: [
      ask(card(good, { report: `ok · build 1.9 s · test 1.7 s\n${TESTS} tests pass` }), {
        yes: [say("The list builds and its tests pass.")],
        no: [say("All right, I run nothing.")],
      }),
    ],
  },
  {
    name: "worker-failed",
    about: "Runs a worker whose build fails",
    steps: [
      use(
        card(failed, {
          outcome: "failed",
          report: `
            failed · build 2.3 s · command 1, exit 101
            error[E0432]: unresolved import \`scroll::Area\`
            command 1: 18,204 characters, the end shown
          `,
        }),
      ),
      say("The import is wrong."),
    ],
  },
  {
    name: "worker-parallel",
    about: "Runs a worker with three steps at the same time",
    steps: [use(card(parallel, { report: "ok · check 2.4 s" })), say("All three parts are fine.")],
  },
  {
    name: "worker-refused",
    about: "Runs a worker that is refused a command and stops there",
    steps: [
      use(card(refused, { outcome: "failed", report: `refused · ${PUSH}\n${REASON}` })),
      say("I may not push that way."),
    ],
  },
];
