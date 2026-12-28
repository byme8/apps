import { expect, test } from "vitest";

import type { ListItem, Reach } from "../../src/link/types";
import { landingOf, lookOfLanding } from "../../src/sidebar/drag/landing";

const thread = (id: number) => ({ key: `t:${id}`, item: { kind: "thread", id } as ListItem });
const group = (id: number) => ({ key: `g:${id}`, item: { kind: "group", group: id } as ListItem });

const folder = (path: string) => {
  return { key: `f:${path}`, item: { kind: "section", folder: path } as ListItem };
};

const REACH: Reach = {
  thread: 1,
  under: [2],
  groups: [
    { group: 1, name: "Release", takes: false },
    { group: 2, name: "Checkout", takes: true },
  ],
  folder: "/list",
};

const order = ["g:1", "g:2", "g:3"];
const around = { reach: REACH, order };

test("a thread goes where the core says that it can go", () => {
  const over = [thread(2), group(2), folder("/list")];
  const landings = over.map((one) => landingOf(thread(1), one, around));

  expect(landings).toEqual([
    { kind: "takes", place: { kind: "under", thread: 2 } },
    { kind: "takes", place: { kind: "group", group: 2 } },
    { kind: "takes", place: { kind: "folder" } },
  ]);
});

test("everything else refuses a thread, itself too", () => {
  for (const over of [thread(1), thread(3), group(1), group(9), folder("/other")]) {
    expect(landingOf(thread(1), over, around)).toEqual({ kind: "refuses" });
  }
});

test("nothing takes and nothing refuses before the core has answered", () => {
  expect(landingOf(thread(1), thread(2), { reach: null, order })).toEqual({ kind: "rest" });
  expect(landingOf(thread(3), thread(2), around)).toEqual({ kind: "rest" });
});

test("a group lands above or below another one and nowhere else", () => {
  expect(landingOf(group(2), group(1), around)).toEqual({ kind: "reorders", isAbove: true });
  expect(landingOf(group(2), group(3), around)).toEqual({ kind: "reorders", isAbove: false });
  expect(landingOf(group(2), group(2), around)).toEqual({ kind: "rest" });
  expect(landingOf(group(2), folder("/list"), around)).toEqual({ kind: "refuses" });
  expect(landingOf(group(2), thread(1), around)).toEqual({ kind: "refuses" });
});

test("what refuses is dimmed for the whole drag, what takes is framed under the pointer", () => {
  const takes = landingOf(thread(1), thread(2), around);

  expect(lookOfLanding({ kind: "refuses" }, false)).toBe("opacity-40");
  expect(lookOfLanding(takes, false)).toBe("");
  expect(lookOfLanding(takes, true)).toContain("ring-primary");
});
