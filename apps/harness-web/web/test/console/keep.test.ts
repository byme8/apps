import { beforeEach, expect, test, vi } from "vitest";

import type { ConsoleChange, Intent } from "../../src/link/types";
import { CONSOLE_BATCHES, consoleBatch } from "../fixtures/console";
import { KINDS } from "../fixtures/console/kinds";
import { ACTED, CLOSED, CRASH, SEARCHING, TURN } from "../fixtures/console/states";

const { sent } = vi.hoisted(() => ({ sent: [] as Intent[] }));

vi.mock("../../src/link/carrier", () => ({
  carrier: { subscribe: () => undefined, intend: (intent: Intent) => sent.push(intent) },
}));

vi.stubGlobal("navigator", { platform: "MacIntel" });
vi.stubGlobal("document", { querySelector: () => null });

const { useFurther, furtherApplied, NOTHING_FURTHER } = await import("../../src/link/further");
const acts = await import("../../src/console/acts");
const { followAnswers, keepHere, keptOf, useKept } = await import("../../src/console/keep");

followAnswers();

function hear(...changes: ConsoleChange[]): void {
  const seen = useFurther.getState();

  useFurther.setState(furtherApplied(seen, consoleBatch(seen.number + 1, ...changes)));
}

function open(kind: string): number {
  const form = KINDS.find((one) => one.kind === kind);

  if (form) {
    acts.toggleForm(form);
  }

  return keptOf(1).form?.number ?? 0;
}

beforeEach(() => {
  const { usual } = CONSOLE_BATCHES;

  if (usual) {
    useFurther.setState(furtherApplied(NOTHING_FURTHER, usual));
  }

  useKept.setState({ desks: {}, speed: "real", hold: 0, open: [] });
  sent.length = 0;
});

test("a form is sent once and shut by its answer alone", () => {
  const form = open("read");

  acts.sendForm();
  acts.sendForm();
  hear({ kind: "used", form: form + 7, problem: null });

  expect(sent).toHaveLength(1);
  expect(keptOf(1).form?.number).toBe(form);

  hear({ kind: "used", form, problem: null });

  expect(keptOf(1).form).toBeNull();
});

test("a form with a problem stays and can be sent again", () => {
  const form = open("read");

  acts.sendForm();
  hear({ kind: "used", form, problem: "Fill in it first." });
  acts.sendForm();

  expect(keptOf(1).form?.problem).toBe("Fill in it first.");
  expect(sent).toHaveLength(2);
});

test("an answer finds its form when another thread is shown", () => {
  const form = open("read");

  acts.sendForm();
  hear({ kind: "state", state: CLOSED });
  hear({ kind: "used", form, problem: null });

  expect(keptOf(1).form).toBeNull();
});

test("a scenario that was saved unfolds its group", () => {
  acts.openSave();
  acts.fillSave({ name: "my-turn", about: "Says it" });
  acts.sendSave();

  const form = keptOf(1).save?.number ?? 0;

  expect(sent).toEqual([
    { kind: "console", act: { kind: "save", thread: 1, form, name: "my-turn", about: "Says it" } },
  ]);

  hear({ kind: "used", form, problem: null });

  expect(useKept.getState().open).toEqual(["saved"]);
});

test("a save whose server has gone can be sent again", () => {
  acts.openSave();
  acts.sendSave();
  hear({ kind: "state", state: CRASH });
  hear({ kind: "state", state: ACTED });
  acts.sendSave();

  expect(sent).toHaveLength(2);
});

test("a tool ends with what was written, else with what it said", () => {
  const [tool] = SEARCHING.tools;

  hear({ kind: "state", state: SEARCHING });

  if (tool) {
    acts.finish(tool, false);
    keepHere(() => ({ outputs: { [tool.id]: "nothing" } }));
    acts.finish(tool, true);
  }

  const outputs = sent.map((one) => {
    return one.kind === "console" && one.act.kind === "finish" ? one.act.output : null;
  });

  expect(outputs).toEqual([tool?.output, "nothing"]);

  hear({ kind: "state", state: TURN });

  expect(keptOf(1).outputs).toEqual({});
});

test("nothing is said while the agent may not act, and the text stays", () => {
  hear({ kind: "state", state: CRASH });
  keepHere(() => ({ reply: "Hello" }));
  acts.say();

  expect(sent).toEqual([]);
  expect(keptOf(1).reply).toBe("Hello");

  hear({ kind: "state", state: TURN });
  acts.say();

  expect(sent).toHaveLength(1);
  expect(keptOf(1).reply).toBe("");
});

test("a scenario is played with the speed and the pause that are set", () => {
  acts.play("edit");
  useKept.setState({ speed: "fast", hold: 2 });
  acts.play("edit");

  expect(sent.map((one) => one.kind === "console" && one.act)).toEqual([
    { kind: "play", thread: 1, speed: "real", scenario: "edit", hold: null },
    { kind: "play", thread: 1, speed: "fast", scenario: "edit", hold: 2 },
  ]);
});
