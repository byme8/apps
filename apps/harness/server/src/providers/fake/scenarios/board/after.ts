import type { Called, HarnessCall } from "../../../../protocol";
import type { Scenario, Step } from "../../script/step";
import { callHarness, say } from "../../script/steps";

type Given = Omit<Extract<HarnessCall, { kind: "giveTask" }>, "kind">;
type Use = (thread: number) => Step[];

const FOLDER = "harness-demo";
const UNKNOWN = 99;
const EXPORTER = /^(\d+) \u201CExporter/m;
const ICONS = /^(\d+) \u201CIcons/m;
const NO_TASK = /^(\d+) \u201CPlain thread/m;
const LATER = /^(\d+) \u201CRelease notes.*/m;

function give(given: Given, use: Use = () => []): Step {
  return callHarness({ kind: "giveTask", ...given }, ({ about, text, failed }) => [
    say(`${failed ? "Refused" : "Done"}: ${text}`),
    ...use(about?.thread ?? UNKNOWN),
  ]);
}

function first(title: string, use: Use): Step {
  return give({ prompt: `${title}\nboard-report-check`, how: "do", folder: FOLDER, title }, use);
}

function later(title: string, after: number[], more: Partial<Given> = {}): Step {
  return give({
    prompt: `${title}\nboard-report-decide`,
    how: "do",
    folder: FOLDER,
    title,
    after,
    ...more,
  });
}

function numberIn({ text }: Called, sought: RegExp): number {
  return Number(sought.exec(text)?.[1] ?? UNKNOWN);
}

function listed(steps: (answer: Called) => Step[]): Step[] {
  return [callHarness({ kind: "listThreads" }, steps)];
}

export const waiting: Scenario[] = [
  {
    name: "board-after-two",
    about: "Release notes start after Exporter and Icons, one named twice",
    steps: [
      first("Exporter", (exporter) => [
        first("Icons", (icons) => [later("Release notes", [exporter, icons, exporter])]),
      ]),
    ],
  },
  {
    name: "board-after-done",
    about: "Changelog comes after Exporter and Icons, which are there already",
    steps: listed((answer) => [
      later("Changelog", [numberIn(answer, EXPORTER), numberIn(answer, ICONS)]),
    ]),
  },
  {
    name: "board-after-refused",
    about: "The main agent names tasks in every wrong way; settle \u201CIcons\u201D before",
    steps: listed((answer) => [
      later("Unknown", [UNKNOWN]),
      later("No task", [numberIn(answer, NO_TASK)]),
      later("Settled", [numberIn(answer, ICONS)]),
      give({
        prompt: "Go on\nreply",
        how: "do",
        thread: numberIn(answer, EXPORTER),
        after: [numberIn(answer, EXPORTER)],
      }),
    ]),
  },
  {
    name: "board-after-told",
    about: "A thread writes to \u201CRelease notes\u201D, which waits",
    steps: listed((answer) => [
      say(`Listed: ${LATER.exec(answer.text)?.[0] ?? "nothing"}`),
      callHarness(
        { kind: "sendMessage", thread: numberIn(answer, LATER), text: "Name the icons too\nreply" },
        ({ text }) => [say(text)],
      ),
    ]),
  },
];
