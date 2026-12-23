const MINUTE = 60_000;
const HOUR = 60 * MINUTE;
const DAY = 24 * HOUR;
const MIDDLE = 0.5;

export type Age = { days?: number; hours?: number; minutes?: number };

export function usedBefore({ days, hours, minutes = 0 }: Age): number {
  if (days !== undefined) {
    return Date.now() - Math.round((days + MIDDLE) * DAY);
  }

  if (hours !== undefined) {
    return Date.now() - Math.round((hours + MIDDLE) * HOUR);
  }

  return Date.now() - Math.round((minutes + MIDDLE) * MINUTE);
}
