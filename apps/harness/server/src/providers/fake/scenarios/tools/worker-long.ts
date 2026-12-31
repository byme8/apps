import type { Happening } from "../../../../workers/types";
import type { FakeRun, RunGroup, Scenario } from "../../script/step";
import { ask, say } from "../../script/steps";
import { said } from "../../script/text";

const SUITES = Array.from({ length: 10 }, (_, at) => `suite ${at + 1}`);
const CASES = Array.from({ length: 29 }, (_, at) => at + 1);
const LONG_LINE = 400;
const FILES = Array.from({ length: 40 }, (_, at) => `src/list/part_${at}.rs`).join(" ");
const LONG = `await sh("rustfmt --check ${FILES}`.slice(0, LONG_LINE - 3).concat('");');

function suiteScript(name: string): string[] {
  return [
    `await step("${name}", async () => {`,
    `  const cases = Array.from({ length: ${CASES.length} }, (_, at) => at + 1);`,
    "",
    "  for (const one of cases) {",
    "    await step(`case ${one}`, async () => {",
    `      const { lines } = await sh(\`cargo test ${name.replace(" ", "_")}::case_\${one}\`);`,
    "",
    "      if (lines.length === 0) {",
    '        throw new Error("the case said nothing");',
    "      }",
    "    });",
    "",
    "    progress(one, cases.length);",
    "  }",
    "});",
  ];
}

const script = [LONG, ...SUITES.flatMap(suiteScript), 'return "all suites pass";'].join("\n");

function suiteRun(name: string, at: number): RunGroup[] {
  const suite = at * (CASES.length + 1) + 1;
  const started: Happening = { type: "step.start", step: suite, parent: 0, name };

  const cases = CASES.map((one): RunGroup => {
    const step = suite + one;
    const command = at * CASES.length + one;
    const text = `cargo test ${name.replace(" ", "_")}::case_${one}`;

    return {
      after: 100,
      events: [
        ...(one === 1 ? [started] : []),
        { type: "step.start", step, parent: suite, name: `case ${one}` },
        { type: "command.start", command, parent: step, text },
        { type: "command.line", command, line: `test case_${one} ... ok` },
        { type: "command.end", command, code: 0, ms: 90, characters: 40 },
        { type: "step.end", step, ok: true, ms: 95 },
        { type: "progress", step: suite, done: one, total: CASES.length },
      ],
    };
  });

  return [...cases, { after: 0, events: [{ type: "step.end", step: suite, ok: true, ms: 2_900 }] }];
}

const run: FakeRun = {
  id: "fake-long",
  name: "Test every suite of the list",
  script,
  groups: [
    ...SUITES.flatMap(suiteRun),
    { after: 0, events: [{ type: "end", state: "ok", ms: 29_100, result: "all suites pass" }] },
  ],
};

export const longWorker: Scenario = {
  name: "worker-long",
  about: "Asks to run a long script, which has 300 steps",
  steps: [
    ask(
      {
        title: run.name,
        kind: "execute",
        before: [],
        after: [said("ok · 10 suites 29.1 s\nall suites pass")],
        outcome: "completed",
        ms: 0,
        run,
      },
      { yes: [say("Every suite passes.")], no: [say("All right, I run nothing.")] },
    ),
  ],
};
