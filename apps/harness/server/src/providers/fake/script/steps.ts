import type {
  AgentCommand,
  Called,
  HarnessCall,
  LookUp,
  PlanStep,
  Question,
  SessionFailure,
  StopReason,
} from "../../../protocol";
import type { SubAgentList } from "../../sub-agents";
import type { SmallWay } from "../environment";
import type { Shells } from "../shells/shells";
import { edit as editCard, read as readCard } from "./cards";
import type { Card, Step } from "./step";
import { dedent } from "./text";

type AfterAsking = { yes?: Step[]; no?: Step[]; withdrawnAfter?: number };

type AfterQuestions = {
  answered: (answers: string[]) => Step[];
  declined?: Step[];
  withdrawnAfter?: number;
};

export function say(text: string): Step {
  return { do: "say", text: dedent(text) };
}

export function think(text: string): Step {
  return { do: "think", text: dedent(text) };
}

export function wait(ms: number): Step {
  return { do: "wait", ms };
}

export function use(card: Card): Step {
  return { do: "use", card };
}

export function ask(card: Card, { yes = [], no, withdrawnAfter }: AfterAsking = {}): Step {
  const refused = no ?? [say("All right, I left it as it was.")];

  return { do: "ask", card, yes, no: refused, withdrawnAfter };
}

export function askQuestions(questions: Question[], after: AfterQuestions): Step {
  const { answered, declined, withdrawnAfter } = after;
  const unanswered = declined ?? [say("All right, I decide myself and go on.")];

  return { do: "question", questions, answered, declined: unanswered, withdrawnAfter };
}

function progress(at: number, current: number): PlanStep["progress"] {
  if (at < current) {
    return "completed";
  }

  return at === current ? "inProgress" : "pending";
}

export function plan(texts: string[], current: number): Step {
  const steps = texts.map((text, at) => ({ text, progress: progress(at, current) }));

  return { do: "plan", steps };
}

export function write(path: string, content: string): Step {
  return { do: "write", path, content };
}

export function readFile(path: string): Step {
  return { do: "use", card: async (disk) => readCard(path, await disk.read(path)) };
}

export function editFile(path: string, change: (text: string) => string): Step {
  return {
    do: "use",
    card: async (disk) => {
      const text = await disk.read(path);
      const changed = change(text);

      await disk.write(path, changed);

      return editCard(path, text, changed);
    },
  };
}

export function lookUp(what: LookUp, found: (answer: string) => Step[] = () => []): Step {
  return { do: "lookUp", what, found };
}

export function callHarness(
  what: HarnessCall,
  called: (answer: Called) => Step[] = () => [],
): Step {
  return { do: "call", what, called };
}

export function answerSender(text: string): Step {
  return { do: "answerSender", text };
}

export function background(working: boolean): Step {
  return { do: "background", working };
}

export function subAgents(change: (list: SubAgentList) => void): Step {
  return { do: "behind", change: (behind) => change(behind.subAgents) };
}

export function shells(change: (shells: Shells) => Promise<void> | void): Step {
  return { do: "behind", change: (behind) => change(behind.shells) };
}

export function together(...steps: Step[]): Step {
  return { do: "together", steps };
}

export function inSubAgent(id: string, ...steps: Step[]): Step {
  return { do: "inSubAgent", id, steps };
}

export function afterTheTurn(...steps: Step[]): Step {
  return { do: "later", steps };
}

export const leavePlanMode: Step = { do: "leavePlanMode" };

export function compact(before: number, summary: string): Step {
  return { do: "compact", before, summary: dedent(summary) };
}

export const forget: Step = { do: "forget" };

export const continueElsewhere: Step = { do: "elsewhere" };

export function useSession(used: number): Step {
  return { do: "limits", used };
}

export function setSmall(way: SmallWay): Step {
  return { do: "small", way };
}

export function addCommand(command: AgentCommand): Step {
  return { do: "command", command };
}

export function writeHistory(messages: number): Step {
  return { do: "history", messages };
}

export const writeMixedHistory: Step = { do: "mixedHistory" };

export function endWith(reason: StopReason): Step {
  return { do: "end", ending: { event: "turnEnded", data: { reason } } };
}

export function fail(failure: SessionFailure): Step {
  return { do: "end", ending: { event: "failed", data: failure } };
}

export function exitServer(said: string): Step {
  return { do: "exit", said };
}
