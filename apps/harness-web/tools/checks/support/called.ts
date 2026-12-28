import { readFileSync } from "node:fs";
import { join } from "node:path";

import type { Called, HarnessCall } from "../../../server/src/protocol";
import type { Scenario, Step } from "../../../server/src/providers/fake/script/step";
import { choosing } from "../../../server/src/providers/fake/scenarios/threads/choosing";
import { messaging } from "../../../server/src/providers/fake/scenarios/threads/messages";
import { noting } from "../../../server/src/providers/fake/scenarios/threads/notes";
import { organising } from "../../../server/src/providers/fake/scenarios/threads/organising";
import { settlingThreads } from "../../../server/src/providers/fake/scenarios/threads/settling";
import { startingThreads } from "../../../server/src/providers/fake/scenarios/threads/start";
import { config } from "../../cargo-args";

export type Played = { name: string; store: string; calls: HarnessCall[]; answers: Called[] };

type Kept = {
  rows: {
    name: string;
    store: string;
    steps: { call?: HarnessCall }[];
    answers: Called[];
  }[];
};

const KEPT = join(config.root, "src", "desk", "tests", "agents", "scenarios.json");
const ALL = [startingThreads, messaging, choosing, organising, noting, settlingThreads];
const SENDER = 2;
const MANY = /^\{(\d+) times n\}$/;

const { rows } = JSON.parse(readFileSync(KEPT, "utf8")) as Kept;

function whole(call: HarnessCall): HarnessCall {
  const text = JSON.stringify(call, (_, value: unknown) => {
    const [, count] = typeof value === "string" ? (MANY.exec(value) ?? []) : [];

    return count === undefined ? value : "n".repeat(Number(count));
  });

  return JSON.parse(text) as HarnessCall;
}

export function played(name: string): Played | undefined {
  const row = rows.find((one) => one.name === name);

  return row && { ...row, calls: row.steps.flatMap(({ call }) => (call ? [whole(call)] : [])) };
}

function callsIn(steps: Step[], answers: Called[]): HarnessCall[] {
  return steps.flatMap((step) => {
    if (step.do === "answerSender") {
      answers.shift();

      return [{ kind: "sendMessage", thread: SENDER, text: step.text }];
    }

    if (step.do !== "call") {
      return [];
    }

    const answer = answers.shift() ?? { text: "", failed: true };

    return [step.what, ...callsIn(step.called(answer), answers)];
  });
}

export function scenarios(): { name: string; calls: HarnessCall[] }[] {
  return ALL.flat().map(({ name, steps }: Scenario) => ({
    name,
    calls: callsIn(steps, [...(played(name)?.answers ?? [])]),
  }));
}
