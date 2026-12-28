import type { Scenario } from "../../script/step";
import { say, writeHistory } from "../../script/steps";

const MESSAGES = 5000;

export const history: Scenario = {
  name: "history",
  about: `Shows ${MESSAGES} messages and as many tool calls, to time loading this conversation`,
  steps: [writeHistory(MESSAGES), say(`That were ${MESSAGES} messages and tool calls.`)],
};
