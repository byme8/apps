import type { PlanStep, Question, SessionFailure, StopReason } from "../../../protocol";
import type { Card } from "./step";

export type Outcome = Card["outcome"];
export type Finish = Outcome | "later";
export type HandTool = Omit<Card, "outcome" | "ms">;

export type Act =
  | { do: "say" | "think"; text: string }
  | { do: "tool" | "ask"; id?: string; tool: HandTool; finish: Finish }
  | { do: "toolDone"; id: string; outcome: Outcome; output: string }
  | { do: "question"; id?: string; questions: Question[] }
  | { do: "plan"; steps: PlanStep[] }
  | { do: "withdraw" | "await"; id: string }
  | { do: "end"; reason: StopReason }
  | { do: "fail"; failure: SessionFailure }
  | { do: "exit" }
  | { do: "page"; title: string; html: string; file?: string }
  | { do: "changeFile"; file: string; html: string };
