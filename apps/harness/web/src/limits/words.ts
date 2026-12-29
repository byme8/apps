import type { AgentLimits, AllLimits, LimitWindow } from "../link/types";
import { evenOf } from "./pace";
import { momentOf, resetOf, resetsIn } from "./time";

const NOTHING = "No agent reports subscription limits.";
const NONE_READY = "No agent is ready.";
const NO_SERVER = "The agent server is not running.";

export const CHECKING = "Checking limits…";

export const PROBLEMS = { signIn: "Not signed in.", failed: "Could not read limits." } as const;

export type Told = { sections: AgentLimits[]; notices: string[]; only: string | null };

export function leftOf({ used }: LimitWindow): number {
  return 100 - used;
}

export function spokenOf(window: LimitWindow, now: number): string {
  const even = evenOf(window, now);
  const reset = resetsIn(window, now);

  return [
    `${window.label}: ${leftOf(window)}% left`,
    ...(even === null ? [] : [`${even}% of the window left`]),
    ...(reset === null ? [] : [reset]),
  ].join(", ");
}

export function linesOf(window: LimitWindow, now: number): [name: string, value: string][] {
  const even = evenOf(window, now);
  const reset = resetOf(window, now);

  return [
    ["Left", `${leftOf(window)}%`],
    ...(reset === null ? [] : [["Resets", reset] satisfies [string, string]]),
    ...(even === null ? [] : [["Even pace", `${even}% left by now`] satisfies [string, string]]),
  ];
}

function noticeOf({ name, problem, reading }: AgentLimits, now: number): string[] {
  if (problem) {
    const isShown = reading !== null && reading.windows !== null && reading.windows.length > 0;
    const asOf = isShown ? ` Shown as of ${momentOf(reading.at, now)}.` : "";

    return [`${name}: ${PROBLEMS[problem]}${asOf}`];
  }

  return reading?.windows?.length === 0 ? [`${name}: No limits reported.`] : [];
}

function hasSection({ problem, reading }: AgentLimits, isRunning: boolean): boolean {
  if (!reading) {
    return isRunning && problem === null;
  }

  return reading.windows !== null && reading.windows.length > 0;
}

function onlyOf({ server, agents }: AllLimits): string {
  if (server === "starting") {
    return CHECKING;
  }

  if (server === "stopped") {
    return NO_SERVER;
  }

  return agents.length === 0 ? NONE_READY : NOTHING;
}

export function toldOf(limits: AllLimits, now: number): Told {
  const { server, agents } = limits;
  const sections = agents.filter((agent) => hasSection(agent, server === "running"));
  const notices = agents.flatMap((agent) => noticeOf(agent, now));

  if (sections.length === 0 && notices.length === 0) {
    return { sections, notices, only: onlyOf(limits) };
  }

  const further = server === "stopped" ? [NO_SERVER] : [];

  return { sections, notices: [...notices, ...further], only: null };
}
