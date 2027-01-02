import type { HarnessCall, ReportLabel, Update } from "../../../../protocol";
import type { Scenario, Step } from "../../script/step";
import { callHarness, say, shells, wait } from "../../script/steps";
import { waiting } from "./after";
import { wakes } from "./waking";

type Given = Omit<Extract<HarnessCall, { kind: "giveTask" }>, "kind">;
type Reported = Omit<Extract<HarnessCall, { kind: "report" }>, "kind">;

const UNKNOWN = 99;
const FOLDERS = "start in:";
const OLD_THREAD = /^(\d+) \u201CSlow start/m;
const TURN_ENDED: Update = { event: "turnEnded", data: { reason: "endTurn" } };

function report(label: ReportLabel, line: string, more: Partial<Reported> = {}): Step {
  return callHarness({ kind: "report", label, line, ...more });
}

function give(given: Given): Step {
  return callHarness({ kind: "giveTask", ...given });
}

function build(id: string): Step {
  const command = "sleep 6";

  return shells((all) => all.begin({ id, kind: "command", name: "Build", command }));
}

function firstFolder(answer: string): string {
  const lines = answer.slice(answer.indexOf(FOLDERS) + FOLDERS.length).split("\n");

  return lines.map((line) => line.replace(/^-? */, "").trim()).find(Boolean) ?? "";
}

const reports: Record<string, Step[]> = {
  ready: [
    report("ready", "Read the list once instead of twice, then measure again", {
      progress: "1 of 3 steps",
    }),
    say("The cause is found: the list is read twice."),
  ],
  risky: [
    report("ready", "Push the branch to main", { isRisky: true }),
    say("All tests pass. Shall I push?"),
  ],
  decide: [
    report("decide", "Keep files of version 3 readable?"),
    say("Large files fail because of the old format."),
  ],
  check: [report("check", "Large files export; version 3 stays readable"), say("It is done.")],
  parked: [report("parked", "Waits for the new paint flow"), say("I stopped here.")],
  working: [report("working", "The build runs"), say("But no build runs, in fact.")],
  silent: [report("check", "The icons are sharp now")],
  changes: [
    report("working", "Reads the exporter"),
    wait(2_500),
    report("decide", `One file\nor ${"many ".repeat(40)}?`, { progress: "p".repeat(60) }),
    say("Two reports in one turn."),
  ],
  behind: [
    build("task-behind"),
    report("working", "The build runs", { progress: "0 of 1 builds" }),
    say("I wait for the build."),
  ],
  wakes: [
    build("task-wakes"),
    report("working", "The build runs"),
    say("I go on when the build is done."),
    wakes(6_500, [report("check", "The build is done"), say("It is built.")], TURN_ENDED),
  ],
};

const route: Scenario = {
  name: "board-route",
  about: "The main agent gives one task to a new thread and one to the thread “Slow start”",
  steps: [
    callHarness({ kind: "listAgents" }, ({ text }) => [
      give({
        prompt: "Large files do not export. Find out why.\nboard-report-decide",
        how: "investigate",
        folder: firstFolder(text),
        title: "Exporter",
      }),
    ]),
    callHarness({ kind: "listThreads" }, ({ text }) => {
      const thread = Number(OLD_THREAD.exec(text)?.[1] ?? UNKNOWN);

      return [
        give({
          prompt: "The start is slow again.\nboard-report-ready",
          how: "investigate",
          thread,
        }),
      ];
    }),
    say("The export goes to a new thread, the start to the one that fits."),
  ],
};

const after: Scenario = {
  name: "board-after",
  about: "The main agent gives “Exporter”, and “Release notes” that starts after it",
  steps: [
    callHarness({ kind: "listAgents" }, ({ text }) => {
      const folder = firstFolder(text);

      const exporter: Given = {
        prompt: "Large files do not export. Repair it.\nboard-report-check",
        how: "do",
        folder,
        title: "Exporter",
      };

      return [
        callHarness({ kind: "giveTask", ...exporter }, ({ about }) => [
          give({
            prompt: "Write the release notes.\nboard-report-decide",
            how: "do",
            folder,
            title: "Release notes",
            after: [about?.thread ?? UNKNOWN],
          }),
        ]),
      ];
    }),
    say("The release notes start when the exporter is done."),
  ],
};

const grouped: Scenario = {
  name: "board-grouped",
  about: "The main agent gives a task to a new thread in a group that exists",
  steps: [
    callHarness({ kind: "createGroup", name: "Exports" }),
    callHarness({ kind: "listAgents" }, ({ text }) => [
      give({
        prompt: "Write the notes\nboard-report-check",
        how: "do",
        folder: firstFolder(text),
        group: "Exports",
      }),
    ]),
  ],
};

const other: Scenario = {
  name: "board-other",
  about: "The main agent gives a task to a new thread of the other agent",
  steps: [
    callHarness({ kind: "listAgents" }, ({ text }) => [
      give({
        prompt: "Look at the widths\nboard-report-check",
        how: "do",
        folder: firstFolder(text),
        title: "Widths",
        agent: "second-fake",
      }),
    ]),
  ],
};

const goal: Scenario = {
  name: "board-goal",
  about: "The main agent gives “Exporter”, “Slow start” and “Release notes” after the first",
  steps: [
    callHarness({ kind: "listThreads" }, ({ text: threads }) => [
      callHarness({ kind: "listAgents" }, ({ text }) => {
        const folder = firstFolder(text);
        const old = OLD_THREAD.exec(threads)?.[1];

        const exporter: Given = {
          prompt: "Large files do not export. Find out why.\nboard-report-decide",
          how: "investigate",
          folder,
          title: "Exporter",
        };

        return [
          callHarness({ kind: "giveTask", ...exporter }, ({ about }) => [
            give({
              prompt: "Write the release notes.\nboard-report-check",
              how: "do",
              folder,
              title: "Release notes",
              after: [about?.thread ?? UNKNOWN],
            }),
          ]),
          give({
            prompt: "The start is slow again.\nboard-report-ready",
            how: "investigate",
            ...(old ? { thread: Number(old) } : { folder, title: "Slow start" }),
          }),
        ];
      }),
    ]),
    say("Three tasks are given. The release notes start when the exporter is done."),
  ],
};

const fork: Scenario = {
  name: "board-fork",
  about: "A thread that was forked from a card works in its new direction and reports",
  steps: [
    report("working", "Looks for a way without a new format"),
    wait(6_000),
    report("check", "It works without a new format"),
    say("The copy went its own way."),
  ],
};

export const tasks: Scenario[] = [
  route,
  after,
  ...waiting,
  grouped,
  other,
  goal,
  fork,
  ...Object.entries(reports).map(([name, steps]) => ({
    name: `board-report-${name}`,
    about: `A task reports: ${name}`,
    steps,
  })),
];
