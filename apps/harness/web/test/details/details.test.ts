import { expect, test } from "vitest";

import { contextTold, countsOf, lasted, partOf, short, spoken } from "../../src/details/amounts";
import { fits, placeOf } from "../../src/details/place";
import { DETAILS, MANY } from "../fixtures/around";

test("the card stands beside from 984 on", () => {
  expect(fits(983)).toBe(false);
  expect(fits(984)).toBe(true);
  expect(placeOf(984, false, false)).toBe("beside");
  expect(placeOf(984, true, true)).toBe("hidden");
});

test("in a narrower place only the overlay shows it", () => {
  expect(placeOf(600, false, false)).toBe("hidden");
  expect(placeOf(600, true, true)).toBe("over");
});

test("counts are cut, not rounded", () => {
  expect([0, 999, 1_000, 16_902, 999_999, 1_990_000].map(short)).toEqual([
    "0",
    "999",
    "1k",
    "16k",
    "999k",
    "1.9M",
  ]);

  expect(contextTold(1_234_567)).toBe("Context: 1,234,567 tokens");
});

test("times are short to see and whole to hear", () => {
  const times = [0, 42, 60, 192, 4_320, 7_500];

  expect(times.map(lasted)).toEqual(["0s", "42s", "1m 00s", "3m 12s", "1h 12m", "2h 05m"]);
  expect([1, 61, 3_720].map(spoken)).toEqual(["1 second", "1 minute 1 second", "1 hour 2 minutes"]);
});

test("working ones are counted before ended ones", () => {
  const ended = DETAILS.subAgents.filter(({ state }) => state !== "working");

  expect(countsOf(DETAILS.subAgents)).toBe("2 working");
  expect(countsOf(ended)).toBe("1 done, 1 failed, 1 stopped");
  expect(countsOf(MANY)).toBe("9 done");
});

test("the context has a tone from 80 and from 90 percent", () => {
  expect(partOf(159, 200).tone).toBe("usual");
  expect(partOf(160, 200).tone).toBe("nearly");
  expect(partOf(180, 200).tone).toBe("full");
  expect(partOf(300, 200).part).toBe(1);
  expect(partOf(5, 0).part).toBe(1);
});
