import { partsOf, pickedOf } from "../../composer/options/lines";
import type { AllLimits, LimitWindow, Options } from "../../link/types";
import { evenOf, type Pace, paceOf } from "../../limits/pace";
import { resetTold } from "../../limits/time";
import { leftOf, PROBLEMS } from "../../limits/words";
import type { Tone } from "../amounts";

const LOW = 20;
const NEARLY_OUT = 10;

const PACES: Record<Pace, string> = {
  ahead: "Ahead of pace",
  on: "On pace",
  under: "Under pace",
};

export type LimitRow = {
  id: string;
  label: string;
  value: string;
  tip: string;
  bar: { left: number; even: number | null; tone: Tone } | null;
};

export function modelOf(options: Options | null, agent: string): string | null {
  const model = options?.agent === agent ? partsOf(options.own).model : undefined;

  return model ? pickedOf(model) : null;
}

function isOf({ model }: LimitWindow, of: string | null): boolean {
  if (model === null) {
    return true;
  }

  const word = (text: string): string => text.toLowerCase().replaceAll(/[^a-z0-9]+/g, "_");

  return of !== null && word(of).includes(word(model));
}

function toneOf(left: number, even: number | null): Tone {
  if (even === null || left > LOW) {
    return "usual";
  }

  return left > NEARLY_OUT ? "nearly" : "full";
}

function rowOf(window: LimitWindow, now: number): LimitRow {
  const { id, label } = window;
  const left = leftOf(window);
  const even = evenOf(window, now);
  const pace = paceOf(window, now);
  const lines = [`${label}: ${left}% left`, resetTold(window, now), pace && PACES[pace]];

  return {
    id,
    label,
    value: `${left}%`,
    tip: lines.filter((line) => line !== null).join("\n"),
    bar: { left, even, tone: toneOf(left, even) },
  };
}

export function rowsOf(
  { agents }: AllLimits,
  { agent, model }: { agent: string; model: string | null },
  now: number,
): LimitRow[] {
  const own = agents.find(({ id }) => id === agent);

  if (own?.reading) {
    const windows = own.reading.windows ?? [];

    return windows.filter((window) => isOf(window, model)).map((window) => rowOf(window, now));
  }

  if (!own?.problem) {
    return [];
  }

  const tip = `Limits: ${PROBLEMS[own.problem]}`;

  return [{ id: "limits", label: "Limits", value: "Unavailable", tip, bar: null }];
}
