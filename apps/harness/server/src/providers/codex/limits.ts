import type { Limits, LimitWindow, Sink } from "../provider";
import {
  type RateLimits,
  type RateWindow,
  type SpendLimit,
  limitsRead,
  limitsUpdated,
} from "./link/types";
import { greet } from "./session/beginning";
import { askSilently } from "./silent";

type Length = Pick<LimitWindow, "kind" | "label"> & { minutes: number };

const SUBSCRIPTION = "chatgpt";
const USUAL_LIMIT = "codex";
const NO_LIMIT = "unlimited";

const SECOND = 1_000;
const DAY = 24 * 60;
const NEAR = 0.05;

const LENGTHS: Length[] = [
  { minutes: 5 * 60, kind: "session", label: "Session" },
  { minutes: DAY, kind: "other", label: "Daily" },
  { minutes: 7 * DAY, kind: "weekly", label: "Weekly" },
  { minutes: 30 * DAY, kind: "monthly", label: "Monthly" },
  { minutes: 365 * DAY, kind: "other", label: "Yearly" },
];

const SLOTS = [
  { slot: "primary", unnamed: "Usage" },
  { slot: "secondary", unnamed: "Secondary usage" },
] as const;

function idOf({ limitId }: RateLimits): string {
  return limitId ?? USUAL_LIMIT;
}

function lengthOf(minutes: number | null | undefined): Length | undefined {
  return LENGTHS.find((length) => {
    return minutes && Math.abs(minutes - length.minutes) <= NEAR * length.minutes;
  });
}

function whole(used: number): number {
  return Math.round(Math.min(Math.max(used, 0), 100));
}

function resetOf(seconds: number | null | undefined): Pick<LimitWindow, "resetsAt"> {
  return seconds ? { resetsAt: seconds * SECOND } : {};
}

function windowOf(id: string, unnamed: string, told: RateWindow): LimitWindow {
  const { usedPercent, windowDurationMins: minutes, resetsAt } = told;
  const { kind, label } = lengthOf(minutes) ?? { kind: "other", label: unnamed };

  return {
    id,
    kind,
    label,
    used: whole(usedPercent),
    ...resetOf(resetsAt),
    ...(minutes ? { minutes } : {}),
  };
}

function spendingOf(id: string, told: SpendLimit): LimitWindow {
  return {
    id,
    kind: "monthly",
    label: told.unit === "usd" ? "Monthly spend" : "Monthly credits",
    used: whole(100 - told.remainingPercent),
    ...resetOf(told.resetsAt),
  };
}

function windowsOf(limits: RateLimits): LimitWindow[] {
  const id = idOf(limits);
  const spending = limits.individualLimit;

  const windows = SLOTS.flatMap(({ slot, unnamed }) => {
    const told = limits[slot];

    return told ? [windowOf(`${id}:${slot}`, unnamed, told)] : [];
  });

  if (spending && spending.limit !== NO_LIMIT) {
    windows.push(spendingOf(`${id}:spending`, spending));
  }

  if (id === USUAL_LIMIT) {
    return windows;
  }

  const model = limits.normalModelSlug ?? limits.limitName;
  const name = limits.limitName ?? id;

  return windows.map((window) => {
    return { ...window, label: `${window.label} · ${name}`, ...(model ? { model } : {}) };
  });
}

function filledWindow(
  now: RateWindow | null | undefined,
  before: RateWindow | null | undefined,
): RateWindow | null | undefined {
  if (!now) {
    return before;
  }

  const windowDurationMins = now.windowDurationMins ?? before?.windowDurationMins;

  return { ...now, windowDurationMins, resetsAt: now.resetsAt ?? before?.resetsAt };
}

function filled(now: RateLimits, before: RateLimits | undefined): RateLimits {
  return {
    limitId: now.limitId,
    limitName: now.limitName ?? before?.limitName,
    normalModelSlug: now.normalModelSlug ?? before?.normalModelSlug,
    primary: filledWindow(now.primary, before?.primary),
    secondary: filledWindow(now.secondary, before?.secondary),
    individualLimit: now.individualLimit ?? before?.individualLimit,
  };
}

export class CodexLimits {
  private known = new Map<string, RateLimits>();

  read(cli: string, signal: AbortSignal): Promise<Limits> {
    return askSilently({ cli, signal }, async (link) => {
      const account = await greet(link);

      if (account?.type !== SUBSCRIPTION) {
        this.known.clear();

        return { kind: "none" };
      }

      const asked = { excludeResetCreditDetails: true };
      const told = await link.request("account/rateLimits/read", asked, limitsRead);
      const { rateLimits, rateLimitsByLimitId } = told;
      const all = Object.values(rateLimitsByLimitId ?? { [idOf(rateLimits)]: rateLimits });
      const plan = rateLimits.planType;

      this.known = new Map(all.map((limits) => [idOf(limits), limits]));

      return { kind: "windows", ...(plan ? { plan } : {}), windows: all.flatMap(windowsOf) };
    });
  }

  updated(params: unknown, sink: Sink): void {
    const { rateLimits } = limitsUpdated.parse(params);
    const id = idOf(rateLimits);
    const limits = filled(rateLimits, this.known.get(id));
    const windows = windowsOf(limits);

    this.known.set(id, limits);

    if (windows.length > 0) {
      sink({ event: "limits", data: { windows } });
    }
  }
}
