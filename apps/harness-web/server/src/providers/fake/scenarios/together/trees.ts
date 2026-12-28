import type { HarnessCall, Place } from "../../../../protocol";
import type { Scenario, Step } from "../../script/step";
import { callHarness } from "../../script/steps";

type Branch = { title: string; below?: Branch[] };

const FIRST = 1;
const GROUP = "Release";

const TREE: Branch[] = [
  { title: "Exporter", below: [{ title: "Columns" }, { title: "Widths" }] },
  { title: "Release notes", below: [{ title: "Round the prices" }] },
];

const DEEP = [
  "Exporter for the monthly tables",
  "Columns of the exported tables",
  "Widths of the narrow columns",
  "Rounding of the shown prices",
  "Edge cases of the rounding",
].reduceRight<Branch[]>((below, title) => [{ title, below }], []);

function starting(title: string, place: Place): HarnessCall {
  return { kind: "createThread", title, prompt: `${title}\nunknown`, place };
}

function growing([first, ...others]: Branch[], under: number): Step[] {
  if (!first) {
    return [];
  }

  const next = callHarness(starting(first.title, { under }), ({ about }) => {
    return about ? growing(first.below ?? [], about.thread) : [];
  });

  return [next, ...growing(others, under)];
}

function grouping(name: string, threads: number[]): Step[] {
  const place = { group: name };

  return [
    callHarness({ kind: "createGroup", name }),
    callHarness({ kind: "organiseThreads", threads, place }),
  ];
}

const row = (at: number): string => `Row ${String(at).padStart(2, "0")}`;

export const trees: Scenario[] = [
  {
    name: "tree-build",
    about: `Puts thread ${FIRST} into the group ${GROUP}, starts a tree below it, adds a group`,
    steps: [
      ...growing(TREE, FIRST),
      callHarness({ kind: "createGroup", name: "Checkout" }),
      ...grouping(GROUP, [FIRST]),
    ],
  },
  {
    name: "tree-deep",
    about: `Starts five threads, each under the one before, below thread ${FIRST}`,
    steps: growing(DEEP, FIRST),
  },
  {
    name: "tree-wide",
    about: `Starts forty threads under thread ${FIRST}`,
    steps: growing(
      Array.from({ length: 40 }, (_, at) => ({ title: row(at + 1) })),
      FIRST,
    ),
  },
];
