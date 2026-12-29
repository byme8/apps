import type { SDKRateLimitInfo } from "@anthropic-ai/claude-agent-sdk";

import type { LimitWindow, Sink } from "../provider";
import { type About, SESSION, WEEK, windowOf } from "./limits";

const SECOND = 1_000;
const OF_A_MODEL = "seven_day_overage_included";

function times(told: unknown, by: number): number | undefined {
  return typeof told === "number" && Number.isFinite(told) ? told * by : undefined;
}

export class LiveLimits {
  private readonly known = new Map<string, About>([
    [SESSION.id, SESSION],
    [WEEK.id, WEEK],
  ]);

  private lastOfModel: LimitWindow | undefined;

  knows(ofModel: LimitWindow | undefined): void {
    this.known.delete(OF_A_MODEL);

    if (ofModel) {
      const { used: _, resetsAt: __, ...about } = ofModel;

      this.known.set(OF_A_MODEL, about);
    }
  }

  tell(info: SDKRateLimitInfo, sink: Sink): void {
    const windows = this.windowsIn(info);

    if (windows.length > 0) {
      this.lastOfModel = windows.find(({ model }) => model !== undefined) ?? this.lastOfModel;
      sink({ event: "limits", data: { windows } });
    }
  }

  takeOver(scoped: LimitWindow[]): LimitWindow[] {
    const last = this.lastOfModel;

    this.lastOfModel = undefined;

    return scoped.map((window) => (window.id === last?.id ? { ...window, ...last } : window));
  }

  private windowsIn(info: SDKRateLimitInfo): LimitWindow[] {
    const { rateLimitType, utilization, resetsAt } = info;
    const about = rateLimitType && this.known.get(rateLimitType);

    if (!about) {
      return [];
    }

    return windowOf(about, times(utilization, 100), times(resetsAt, SECOND));
  }
}
