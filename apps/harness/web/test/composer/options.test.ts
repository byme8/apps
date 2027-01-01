import { expect, test } from "vitest";

import { pickerKey } from "../../src/composer/options/keys";
import {
  agentsOf,
  currentName,
  type Line,
  litIn,
  modelLines,
  partsOf,
  pickable,
  stepped,
} from "../../src/composer/options/lines";
import type { Options } from "../../src/link/types";
import { look, ONE, OTHERS, OWN } from "../fixtures/message-box";

const BOTH: Options = { ...ONE, others: OTHERS };
const NONE = { altKey: false, ctrlKey: false, metaKey: false, shiftKey: false };
const pressed = { ...NONE, key: "2", code: "Digit2", isComposing: false, keyCode: 50 };

function linesOf(options: Options, agent: string, query = ""): Line[] {
  const found = agentsOf(options).find(({ id }) => id === agent);

  return found ? modelLines(found, query) : [];
}

function shown(options: Options, agent = "fake", query = ""): string[] {
  return linesOf(options, agent, query).map((line) => {
    return line.kind === "value" ? line.name : `${line.kind}: ${line.text}`;
  });
}

function agents(options: Options): string[] {
  return agentsOf(options).map(({ look: { name } }) => name);
}

test("each agent has its own models", () => {
  expect(agents(ONE)).toEqual(["Fake agent"]);
  expect(agents(BOTH)).toEqual(["Fake agent", "Other agent"]);
  expect(shown(BOTH)).toEqual(["Large", "Small", "group: Older", "Tiny"]);
  expect(shown(BOTH, "other")).toEqual(["Second", "Third"]);
});

test("the order stays when another agent becomes the thread's", () => {
  const others = [{ id: "fake", look: look("Fake agent"), models: [] }];
  const moved = { ...BOTH, agent: "other", look: look("Other agent"), others };

  expect(agents(moved)).toEqual(["Fake agent", "Other agent"]);
});

test("a search finds models of the shown agent by name and group", () => {
  expect(shown(BOTH, "fake", "old ti")).toEqual(["group: Older", "Tiny"]);
  expect(shown(BOTH, "other", "sec")).toEqual(["Second"]);
  expect(shown(BOTH, "fake", "sec")).toEqual([]);
});

test("an agent that cannot be picked says why and has no numbers", () => {
  const options = { ...BOTH, blocked: "Not now." };

  expect(shown(options, "other")).toEqual(["blocked: Not now.", "Second", "Third"]);
  expect(pickable(linesOf(options, "other"))).toEqual([]);
  expect(pickable(linesOf(options, "fake")).map(({ number }) => number)).toEqual([1, 2, 3]);
});

test("the own agent is listed before it has told its models, unless it is not ready", () => {
  const untold = { ...BOTH, own: [] };

  expect(shown(untold)).toEqual(["Default model"]);
  expect(agents({ ...untold, showsOwn: false })).toEqual(["Other agent"]);
});

test("an agent without known models offers its default one", () => {
  const options = { ...ONE, others: [{ id: "other", look: look("Other agent"), models: [] }] };

  expect(shown(options, "other")).toEqual(["Default model"]);
});

test("the cursor begins at the current model, or at the first one found", () => {
  const all = linesOf(ONE, "fake");

  expect(litIn(all, null, false)?.name).toBe("Large");
  expect(litIn(all, null, true)?.name).toBe("Large");
  expect(stepped(all, { cursor: null, isSearched: false, by: 1 })).toBe("fake:small");
  expect(stepped(all, { cursor: "fake:tiny", isSearched: false, by: 1 })).toBe("fake:tiny");
  expect(stepped(all, { cursor: "fake:large", isSearched: false, by: -1 })).toBe("fake:large");
});

test("options go to the columns and to the foot", () => {
  const { model, effort, switches, choices } = partsOf(OWN);

  expect([model?.id, effort?.id]).toEqual(["model", "effort"]);
  expect(switches.map(({ id }) => id)).toEqual(["fast"]);
  expect(choices.map(({ id }) => id)).toEqual(["mode"]);
  expect(OWN.map((option) => currentName({ ...option, worth: null }))).toContain("Default");
});

test("the keys of the picker", () => {
  expect(pickerKey({ ...pressed, metaKey: true }, true)).toEqual({ kind: "number", number: 2 });
  expect(pickerKey({ ...pressed, ctrlKey: true }, false)).toEqual({ kind: "number", number: 2 });
  expect(pickerKey(pressed, true)).toBeNull();
  expect(pickerKey({ ...pressed, metaKey: true, code: "Digit0" }, true)).toBeNull();
  expect(pickerKey({ ...pressed, key: "ArrowUp", code: "ArrowUp" }, true)?.kind).toBe("step");
  expect(pickerKey({ ...pressed, key: "Enter", keyCode: 229 }, true)).toBeNull();
});
