import type { HarnessCall, Place } from "../../../../protocol";
import type { Scenario } from "../../script/step";
import { callHarness, say } from "../../script/steps";

const FIRST = 1;
const SECOND = 2;
const THIRD = 3;
const FOURTH = 4;
const UNKNOWN = 98;
const ALSO_UNKNOWN = 99;
const PROMPT = "Fix the exporter\nreply";

function calling(name: string, about: string, call: HarnessCall): Scenario {
  return { name, about, steps: [callHarness(call)] };
}

function renaming(name: string, about: string, what: { group: string; name: string }): Scenario {
  return calling(name, about, { kind: "editGroup", ...what });
}

function arranging(
  name: string,
  about: string,
  what: { threads: number[]; place: Place },
): Scenario {
  return calling(name, about, { kind: "organiseThreads", ...what });
}

function starting(name: string, about: string, place: Place): Scenario {
  return calling(name, about, { kind: "createThread", prompt: PROMPT, title: "Exporter", place });
}

const groupNew: Scenario = {
  name: "group-new",
  about: "Makes the group Checkout",
  steps: [
    callHarness({ kind: "createGroup", name: "Checkout" }),
    say("Now there is a group for it."),
  ],
};

const organise: Scenario = {
  name: "organise",
  about: "Makes the group Checkout and moves three threads into it",
  steps: [
    callHarness({ kind: "createGroup", name: "Checkout" }),
    callHarness({
      kind: "organiseThreads",
      threads: [SECOND, THIRD, FOURTH],
      place: { group: "checkout" },
    }),
  ],
};

export const organising: Scenario[] = [
  groupNew,
  calling("group-again", "Makes a group that is there already", {
    kind: "createGroup",
    name: " release ",
  }),
  renaming("group-rename", "Renames the group Release", { group: "Release", name: "Release 2.0" }),
  renaming("group-taken", "Renames a group to a taken name, which is refused", {
    group: "Release",
    name: "Later",
  }),
  renaming("group-unknown", "Renames an unknown group, which is refused", {
    group: "Nothing",
    name: "Something",
  }),
  organise,
  arranging("organise-under", "Moves two threads under another one", {
    threads: [SECOND, FOURTH],
    place: { under: FIRST },
  }),
  arranging("organise-top", "Moves two threads to the top level", {
    threads: [SECOND, THIRD],
    place: { top: true },
  }),
  arranging("organise-wrong", "Moves threads that do not exist, which is refused", {
    threads: [SECOND, UNKNOWN, ALSO_UNKNOWN],
    place: { group: "Release" },
  }),
  arranging("organise-circle", "Moves a thread under one below it, which is refused", {
    threads: [FIRST, SECOND],
    place: { under: THIRD },
  }),
  arranging("organise-two", "Gives two places, which is refused", {
    threads: [SECOND],
    place: { group: "Release", top: true },
  }),
  starting("start-in-group", "Starts a thread in the group Release", { group: "Release" }),
  starting("start-under", `Starts a thread under thread ${SECOND}`, { under: SECOND }),
  starting("start-top", "Starts a thread on the top level of its folder", { top: true }),
  starting("start-wrong-group", "Asks for an unknown group, which is refused", {
    group: "Chekout",
  }),
];
