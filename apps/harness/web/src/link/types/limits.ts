export type WindowKind = "session" | "weekly" | "monthly" | "other";

export type LimitWindow = {
  id: string;
  kind: WindowKind;
  label: string;
  used: number;
  resetsAt: number | null;
  minutes: number | null;
  model: string | null;
};

export type LimitsProblem = "signIn" | "failed";

export type LimitsReading = { at: number; plan: string | null; windows: Array<LimitWindow> | null };

export type Icon = { viewBox: string; path: string };

export type AgentLimits = {
  id: string;
  name: string;
  colour: string;
  icon: Icon | null;
  isChecking: boolean;
  problem: LimitsProblem | null;
  reading: LimitsReading | null;
};

export type ServerNow = "starting" | "stopped" | "running";

export type AllLimits = { server: ServerNow; agents: Array<AgentLimits> };
