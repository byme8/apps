import { expect, test } from "vitest";

import { pickerKey } from "../../src/composer/options/keys";
import {
  currentName,
  litIn,
  modelLines,
  partsOf,
  pickable,
  stepped,
} from "../../src/composer/options/lines";
import type { Options } from "../../src/link/types";
import { ONE, OTHERS, OWN } from "../fixtures/message-box";

const BOTH: Options = { ...ONE, others: OTHERS };
const ORDER = ["fake", "other"];
const NONE = { altKey: false, ctrlKey: false, metaKey: false, shiftKey: false };
const pressed = { ...NONE, key: "2", code: "Digit2", isComposing: false, keyCode: 50 };

function shown(options: Options, query = "", order = ORDER): string[] {
  const ownName = options.agent === "fake" ? "Fake agent" : "Other agent";
  const lines = modelLines(options, { ownName, order, query });

  return lines.map((line) => (line.kind === "value" ? line.name : `${line.kind}: ${line.text}`));
}

test("one agent has no heading, several stand under their names", () => {
  expect(shown(ONE)).toEqual(["Large", "Small", "group: Older", "Tiny"]);

  expect(shown(BOTH)).toEqual([
    "agent: Fake agent",
    "Large",
    "Small",
    "group: Older",
    "Tiny",
    "agent: Other agent",
    "Second",
    "Third",
  ]);
});

test("the order stays when another agent becomes the thread's", () => {
  const moved = {
    ...BOTH,
    agent: "other",
    others: [{ id: "fake", name: "Fake agent", models: [] }],
  };

  expect(shown(moved)[0]).toBe("agent: Fake agent");
  expect(shown(moved, "", ["other", "fake"])[0]).toBe("agent: Other agent");
});

test("a search finds models by name, group and agent", () => {
  expect(shown(BOTH, "old ti")).toEqual(["agent: Fake agent", "group: Older", "Tiny"]);
  expect(shown(BOTH, "other sec")).toEqual(["agent: Other agent", "Second"]);
  expect(shown(BOTH, "none")).toEqual([]);
});

test("an agent that cannot be picked says why and has no numbers", () => {
  const options = { ...BOTH, blocked: "Not now." };
  const lines = modelLines(options, { ownName: "Fake agent", order: ORDER, query: "" });

  expect(shown(options)).toContain("blocked: Not now.");
  expect(pickable(lines).map(({ name }) => name)).toEqual(["Large", "Small", "Tiny"]);
  expect(pickable(lines).map(({ number }) => number)).toEqual([1, 2, 3]);
});

test("the own agent is listed before it has told its models, unless it is not ready", () => {
  const untold = { ...BOTH, own: [] };

  expect(shown(untold).slice(0, 2)).toEqual(["agent: Fake agent", "Default model"]);
  expect(shown({ ...untold, showsOwn: false })[0]).toBe("agent: Other agent");
});

test("an agent without known models offers its default one", () => {
  const options = { ...ONE, others: [{ id: "other", name: "Other agent", models: [] }] };

  expect(shown(options).slice(-2)).toEqual(["agent: Other agent", "Default model"]);
});

test("the cursor begins at the current model, or at the first one found", () => {
  const all = modelLines(ONE, { ownName: "", order: ORDER, query: "" });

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
