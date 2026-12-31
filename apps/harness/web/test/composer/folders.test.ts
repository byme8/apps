import { matching } from "@nobs/ui-kit-web/filter-list";
import { expect, test } from "vitest";

import { offeredFor, startFrom } from "../../src/newThread/folders";

const OPEN = { path: "/work/site", folder: "site" };

function folders(names: string[], chosen: string[] = []) {
  return names.map((name) => {
    return {
      path: `/work/${name}`,
      name,
      isChosen: chosen.includes(name),
      isRemovable: true,
      symbolsFrom: null,
    };
  });
}

test("a new thread begins at once when there is only one folder for it", () => {
  expect(startFrom(folders(["nobs"]), null)).toEqual({ kind: "at", folder: "/work/nobs" });
  expect(startFrom(folders(["nobs", "site"], ["site"]), null)).toMatchObject({ kind: "at" });
  expect(startFrom(folders(["nobs", "site"]), OPEN)).toEqual({ kind: "ask" });
  expect(startFrom([], OPEN)).toEqual({ kind: "at", folder: "/work/site" });
  expect(startFrom([], null)).toEqual({ kind: "add" });
});

test("the folder of the open thread stands first, known or not", () => {
  const offered = offeredFor(folders(["nobs", "site"]), OPEN, true);
  const unknown = offeredFor(folders(["nobs"]), OPEN, false);

  expect(offered.map(({ name, isCurrent }) => [name, isCurrent])).toEqual([
    ["site", true],
    ["nobs", false],
  ]);

  expect(unknown.map(({ name }) => name)).toEqual(["site", "nobs"]);
});

test("a folder is found by any part of its path, the last row only without a search", () => {
  const items = ["/work/site", "/home/nobs", null].map((sought) => {
    return { value: String(sought), name: "", icon: null, sought, isChosen: false };
  });

  expect(matching(items, " WORK ").map(({ sought }) => sought)).toEqual(["/work/site"]);
  expect(matching(items, " ")).toHaveLength(items.length);
});
