import type { SmallWay } from "../../environment";
import type { Scenario } from "../../script/step";
import { say, setSmall } from "../../script/steps";

const WAYS: Record<SmallWay, string> = {
  answer: "answers at once",
  slow: "takes three seconds for each part",
  fail: "fails",
  refuse: "refuses",
  limit: "reports a usage limit",
  wrong: "answers in a wrong form",
  never: "never answers",
};

export const smallWays: Scenario[] = Object.entries(WAYS).map(([way, does]) => ({
  name: `small-${way}`,
  about: `From now on the small model ${does}`,
  steps: [setSmall(way as SmallWay), say(`From now on the small model ${does}.`)],
}));
