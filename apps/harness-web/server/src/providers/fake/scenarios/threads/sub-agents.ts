import type { End } from "../../../sub-agents";
import { plain, read } from "../../script/cards";
import type { Scenario, Step } from "../../script/step";
import {
  afterTheTurn,
  background,
  inSubAgent,
  say,
  subAgents,
  together,
  use,
} from "../../script/steps";
import {
  COUNTS_PROMPT,
  COUNTS_WORK,
  EXPORTER_ASKS,
  EXPORTER_PROMPT,
  EXPORTER_READS_ON,
  EXPORTER_REPORTS,
  EXPORTER_UNFINISHED,
  EXPORTER_WORK,
  NOTES_PROMPT,
  NOTES_WORK,
  TESTS_PROMPT,
  TESTS_WORK,
} from "./sub-agents-work";

type Agent = { id: string; name: string; kind?: string; ago?: number; prompt: string };
type Seen = { doing: string; context: number };

const SECOND = 1_000;
const MINUTE = 60 * SECOND;
const HALF_A_MINUTE = 30 * SECOND;
const MANY = 20;
const MANY_WORKING = 8;
const EVERY_FIFTH = 5;

const SEARCH = plain(
  { kind: "think", title: "Look for the exporter", fields: { description: "Find the exporter" } },
  "The sub-agent works in the background.",
);

function begin({ id, name, kind = "general-purpose", ago = 0, prompt }: Agent): Step {
  return subAgents((list) => list.begun({ id, name, kind, prompt, at: Date.now() - ago }));
}

function see(id: string, seen: Seen): Step {
  return subAgents((list) => list.progressed(id, seen));
}

function end({ id }: Agent, how: End, lasted: number): Step {
  return subAgents((list) => list.ended(id, how, (list.startOf(id) ?? Date.now()) + lasted));
}

const COUNTS: Agent = {
  id: "sub-1",
  name: "Count the columns of the table",
  ago: MINUTE,
  prompt: COUNTS_PROMPT,
};

const TESTS: Agent = {
  id: "sub-2",
  name: "Run the tests of the exporter",
  kind: "test-runner",
  ago: 5 * MINUTE,
  prompt: TESTS_PROMPT,
};

const EXPORTER: Agent = {
  id: "sub-3",
  name: "Find the exporter",
  kind: "Explore",
  ago: 125 * MINUTE + HALF_A_MINUTE,
  prompt: EXPORTER_PROMPT,
};

const NOTES: Agent = {
  id: "sub-4",
  name: "Write the notes of the release",
  ago: 10 * MINUTE,
  prompt: NOTES_PROMPT,
};

const LONG: Agent = {
  id: "sub-5",
  name: "Compare the totals of every table with the ones of the last release",
  ago: 72 * MINUTE + HALF_A_MINUTE,
  prompt: "Compare the totals of every table with the ones of the last release.",
};

const oneGoesOn: Scenario = {
  name: "sub-agents",
  about: "Three sub-agents: one ends, one fails, and one goes on after the turn has ended",
  steps: [
    background(true),
    use(SEARCH),
    begin(COUNTS),
    begin(TESTS),
    begin(EXPORTER),
    see(COUNTS.id, { doing: "Reading src/table.rs", context: 12_480 }),
    see(TESTS.id, { doing: "Running cargo test", context: 18_034 }),
    see(EXPORTER.id, { doing: "Searching for “export”", context: 23_578 }),
    together(
      inSubAgent(COUNTS.id, ...COUNTS_WORK),
      inSubAgent(TESTS.id, ...TESTS_WORK),
      inSubAgent(EXPORTER.id, ...EXPORTER_WORK),
    ),
    see(COUNTS.id, { doing: "Reading src/columns.rs", context: 16_902 }),
    end(COUNTS, "done", 42 * SECOND),
    end(TESTS, "failed", 3 * MINUTE + 12 * SECOND),
    say("A sub-agent looks for the exporter. I tell you what it finds."),
    afterTheTurn(
      see(EXPORTER.id, { doing: "Reading src/exporter.rs", context: 31_207 }),
      inSubAgent(EXPORTER.id, ...EXPORTER_READS_ON),
      see(EXPORTER.id, { doing: "Reading src/exporter/rows.rs", context: 39_040 }),
      inSubAgent(EXPORTER.id, ...EXPORTER_REPORTS),
      say("The sub-agent found the exporter."),
      subAgents((list) => list.ended(EXPORTER.id, "done")),
      background(false),
    ),
  ],
};

const everyState: Scenario = {
  name: "sub-agents-states",
  about: "Sub-agents in every state; two of them work until Stop",
  steps: [
    background(true),
    begin(COUNTS),
    begin(TESTS),
    begin(NOTES),
    begin(EXPORTER),
    begin(LONG),
    see(COUNTS.id, { doing: "Reading src/table.rs", context: 16_902 }),
    see(TESTS.id, { doing: "Running cargo test", context: 18_034 }),
    see(NOTES.id, { doing: "Reading CHANGELOG.md", context: 9_310 }),
    see(EXPORTER.id, { doing: "Reading src/exporter.rs", context: 31_207 }),
    see(LONG.id, { doing: "Reading totals.csv", context: 148_250 }),
    together(
      inSubAgent(COUNTS.id, ...COUNTS_WORK),
      inSubAgent(TESTS.id, ...TESTS_WORK),
      inSubAgent(NOTES.id, ...NOTES_WORK),
      inSubAgent(EXPORTER.id, ...EXPORTER_WORK, EXPORTER_UNFINISHED),
    ),
    end(COUNTS, "done", 42 * SECOND),
    end(TESTS, "failed", 3 * MINUTE + 12 * SECOND),
    end(NOTES, "stopped", 8 * SECOND),
    say("Two sub-agents work until you press Stop."),
  ],
};

const crowd: Agent[] = Array.from({ length: MANY }, (_, at) => ({
  id: `sub-${at + 1}`,
  name: `Check part ${at + 1} of the table`,
  ago: (90 + at) * MINUTE + HALF_A_MINUTE,
  prompt: `Check part ${at + 1} of the table.`,
}));

const many: Scenario = {
  name: "sub-agents-many",
  about: `${MANY} sub-agents, of which ${MANY_WORKING} work until Stop`,
  steps: [
    background(true),
    ...crowd.map(begin),
    together(
      ...crowd.map(({ id }, at) =>
        inSubAgent(id, use(read(`src/part-${at + 1}.rs`, `pub const PART: u32 = ${at + 1};\n`))),
      ),
    ),
    ...crowd.map(({ id }, at) =>
      see(id, { doing: `Reading src/part-${at + 1}.rs`, context: 8_000 + at * 1_730 }),
    ),
    ...crowd
      .slice(MANY_WORKING)
      .map((agent, at) =>
        end(agent, at % EVERY_FIFTH === 1 ? "failed" : "done", (20 + at * 11) * SECOND),
      ),
    say(`${MANY_WORKING} sub-agents work until you press Stop.`),
  ],
};

const oneAsks: Scenario = {
  name: "sub-agents-asks",
  about: "A sub-agent asks for your permission before it runs the tests",
  steps: [
    begin(EXPORTER),
    see(EXPORTER.id, { doing: "Running cargo test", context: 23_578 }),
    inSubAgent(EXPORTER.id, ...EXPORTER_ASKS),
    subAgents((list) => list.ended(EXPORTER.id, "done")),
    say("The sub-agent is done with the exporter."),
  ],
};

export const withSubAgents: Scenario[] = [oneGoesOn, everyState, many, oneAsks];
