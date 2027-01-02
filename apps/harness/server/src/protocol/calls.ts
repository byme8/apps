import type { FileDiff } from "../protocol";
import type { IndexCall } from "../symbols";

export const HOWS = ["investigate", "do"] as const;
export const REPORT_LABELS = ["ready", "decide", "check", "parked", "working"] as const;

export type How = (typeof HOWS)[number];
export type ReportLabel = (typeof REPORT_LABELS)[number];
export type Place = { under?: number; group?: string; top?: boolean };

export type HarnessCall =
  | {
      kind: "createThread";
      prompt: string;
      title?: string;
      folder?: string;
      agent?: string;
      model?: string;
      effort?: string;
      mode?: string;
      place?: Place;
    }
  | { kind: "showPage"; title: string; html?: string; path?: string; pin?: true }
  | { kind: "listAgents" }
  | { kind: "stopThread"; thread: number }
  | { kind: "settleThread"; thread?: number; below?: boolean }
  | { kind: "listThreads"; from?: number }
  | { kind: "readThread"; thread: number; position?: number; count?: number; from?: number }
  | { kind: "sendMessage"; thread: number; text: string }
  | { kind: "runEnded"; run?: string; name: string; report: string }
  | { kind: "organiseThreads"; threads: number[]; place: Place }
  | { kind: "createGroup"; name: string }
  | { kind: "editGroup"; group: string; name?: string; notes?: string; revision?: number }
  | {
      kind: "giveTask";
      prompt: string;
      how: How;
      thread?: number;
      after?: number[];
      folder?: string;
      group?: string;
      title?: string;
      agent?: string;
      model?: string;
      effort?: string;
    }
  | {
      kind: "report";
      label: ReportLabel;
      line: string;
      progress?: string;
      isRisky?: boolean;
    }
  | IndexCall;

export type About = { thread: number; title: string };
export type Called = { text: string; failed: boolean; about?: About; files?: FileDiff[] };
