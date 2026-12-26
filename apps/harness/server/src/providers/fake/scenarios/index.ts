import type { ScenarioGroup } from "../../../protocol";
import type { Scenario } from "../script/step";
import { crash } from "./failures/crash";
import { error } from "./failures/error";
import { exit } from "./failures/exit";
import { limit } from "./failures/limit";
import { refusal } from "./failures/refusal";
import { signin } from "./failures/signin";
import { turns } from "./failures/turns";
import { background } from "./replies/background";
import { long } from "./replies/long";
import { reply } from "./replies/reply";
import { thinking } from "./replies/think";
import { permissions } from "./requests/permissions";
import { planMode } from "./requests/plan-mode";
import { question } from "./requests/question";
import { questions } from "./requests/questions";
import { withdrawn } from "./requests/withdrawn";
import { runCommand } from "./tools/command";
import { createFile } from "./tools/create";
import { editFile } from "./tools/edit";
import { failure } from "./tools/failure";
import { choosing } from "./threads/choosing";
import { commands } from "./threads/commands";
import { elsewhere } from "./threads/elsewhere";
import { gone } from "./threads/gone";
import { history } from "./threads/history";
import { lookingUp } from "./threads/look-up";
import { messaging } from "./threads/messages";
import { noting } from "./threads/notes";
import { organising } from "./threads/organising";
import { settlingThreads } from "./threads/settling";
import { smallWays } from "./threads/small";
import { startingThreads } from "./threads/start";
import { steps } from "./threads/steps";
import { withSubAgents } from "./threads/sub-agents";
import { planned } from "./tools/plan";
import { tools } from "./tools/tools";

export type Grouped = Scenario & { group: ScenarioGroup };

function grouped(group: ScenarioGroup, scenarios: Scenario[]): Grouped[] {
  return scenarios.map((scenario) => ({ ...scenario, group }));
}

const played: Grouped[] = [
  ...grouped("replies", [reply, thinking, long, background]),
  ...grouped("tools", [editFile, createFile, runCommand, failure, planned, tools]),
  ...grouped("requests", [permissions, question, questions, withdrawn, planMode]),
];

const ending = grouped("failures", [limit, turns, refusal, error, signin, crash, exit]);

const all: Grouped = {
  name: "all",
  about: "Every scenario that lets the turn go on, one after the other",
  group: "replies",
  steps: played.flatMap(({ steps }) => steps),
};

const threads = grouped("threads", [
  steps,
  commands,
  history,
  gone,
  elsewhere,
  lookingUp,
  ...smallWays,
  ...startingThreads,
  ...messaging,
  ...choosing,
  ...organising,
  ...noting,
  ...settlingThreads,
  ...withSubAgents,
]);

export const scenarios: Grouped[] = [...played, all, ...ending, ...threads];
