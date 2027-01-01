import type { ZoomStep } from "@nobs/ui-kit-web/zoom-gestures";

export type Position = { x: number; y: number };

export type PressedKey = {
  key: string;
  code: string;
  ctrl: boolean;
  meta: boolean;
  shift: boolean;
  alt: boolean;
};

export type Said =
  | { kind: "height"; height: number }
  | { kind: "blocked"; hosts: string[] }
  | { kind: "offer"; text: string }
  | { kind: "link"; url: string }
  | ({ kind: "key" } & PressedKey)
  | ({ kind: "scrolled" } & Position)
  | { kind: "placed" }
  | { kind: "pressed" }
  | ({ kind: "pinched"; factor: number } & Position)
  | { kind: "sideways"; distance: number }
  | { kind: "zoomed"; step: ZoomStep };

type Heard = (said: Said) => void;
type Raw = Record<string, unknown>;

export const LOWEST = 80;
export const HIGHEST = 20_000;

const MOST_HOSTS = 5;
const HOST = /^[a-z0-9.-]{1,80}(:\d{1,5})?$/i;
const LONGEST_KEY = 20;
const LONGEST_ADDRESS = 8_000;
const LONGEST_OFFER = 40_000;
const FARTHEST = 10_000_000;
const MOST_AT_ONCE = 2;
const ZOOM_STEPS: ZoomStep[] = ["in", "out", "whole"];

const pages = new Map<MessageEventSource, Heard>();

function isRecord(value: unknown): value is Raw {
  return typeof value === "object" && value !== null;
}

function isText(value: unknown, longest: number): value is string {
  return typeof value === "string" && value !== "" && value.length <= longest;
}

function isNumber(value: unknown): value is number {
  return typeof value === "number" && Number.isFinite(value);
}

function within(value: number, least: number, most: number): number {
  return Math.min(most, Math.max(least, Math.round(value)));
}

function heightIn({ height }: Raw): Said | undefined {
  return isNumber(height) ? { kind: "height", height: within(height, LOWEST, HIGHEST) } : undefined;
}

function hostsIn({ hosts }: Raw): Said | undefined {
  if (!Array.isArray(hosts)) {
    return undefined;
  }

  const named: unknown[] = hosts;
  const known = named.filter((host): host is string => typeof host === "string" && HOST.test(host));

  return { kind: "blocked", hosts: known.slice(0, MOST_HOSTS) };
}

function offerIn({ text }: Raw): Said | undefined {
  if (typeof text !== "string") {
    return undefined;
  }

  return { kind: "offer", text: text.slice(0, LONGEST_OFFER) };
}

function linkIn({ url }: Raw): Said | undefined {
  return isText(url, LONGEST_ADDRESS) ? { kind: "link", url } : undefined;
}

function keyIn({ key, code, ctrl, meta, shift, alt }: Raw): Said | undefined {
  if (!isText(key, LONGEST_KEY) || typeof code !== "string" || code.length > LONGEST_KEY) {
    return undefined;
  }

  const held = { ctrl: ctrl === true, meta: meta === true, shift: shift === true };

  return { kind: "key", key, code, ...held, alt: alt === true };
}

function placeIn({ x, y }: Raw): Said | undefined {
  if (!isNumber(x) || !isNumber(y)) {
    return undefined;
  }

  return { kind: "scrolled", x: within(x, -FARTHEST, FARTHEST), y: within(y, 0, FARTHEST) };
}

function pinchIn({ factor, x, y }: Raw): Said | undefined {
  if (!isNumber(factor) || !isNumber(x) || !isNumber(y)) {
    return undefined;
  }

  return {
    kind: "pinched",
    factor: Math.min(MOST_AT_ONCE, Math.max(1 / MOST_AT_ONCE, factor)),
    x: within(x, 0, FARTHEST),
    y: within(y, 0, FARTHEST),
  };
}

function sidewaysIn({ distance }: Raw): Said | undefined {
  if (!isNumber(distance)) {
    return undefined;
  }

  return { kind: "sideways", distance: within(distance, -FARTHEST, FARTHEST) };
}

function zoomIn({ step }: Raw): Said | undefined {
  const known = ZOOM_STEPS.find((one) => one === step);

  return known && { kind: "zoomed", step: known };
}

const READERS = new Map<unknown, (said: Raw) => Said | undefined>([
  ["height", heightIn],
  ["blocked", hostsIn],
  ["offer", offerIn],
  ["link", linkIn],
  ["key", keyIn],
  ["scrolled", placeIn],
  ["placed", () => ({ kind: "placed" })],
  ["pressed", () => ({ kind: "pressed" })],
  ["pinched", pinchIn],
  ["sideways", sidewaysIn],
  ["zoomed", zoomIn],
]);

export function understood(data: unknown): Said | undefined {
  const said = isRecord(data) ? data.harness : undefined;

  return isRecord(said) ? READERS.get(said.kind)?.(said) : undefined;
}

window.addEventListener("message", ({ source, data }) => {
  const heard = source ? pages.get(source) : undefined;
  const said = heard ? understood(data) : undefined;

  if (heard && said) {
    heard(said);
  }
});

export function hearPage(page: Window, heard: Heard): () => void {
  pages.set(page, heard);

  return () => {
    pages.delete(page);
  };
}
