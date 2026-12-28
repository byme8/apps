import { MIXED_ENTRIES } from "../../keeping/mixed";
import type { Scenario } from "../../script/step";
import { say, writeMixedHistory } from "../../script/steps";

export const historyTools: Scenario = {
  name: "history-tools",
  about: `Shows ${MIXED_ENTRIES} entries, 600 of them tool calls and 150 of those with a diff`,
  steps: [writeMixedHistory, say("That was the whole history with its tools.")],
};
