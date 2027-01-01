import type { ZoomStep } from "./gestures";

const LEVELS = [1, 1.25, 1.5, 2, 3, 4, 6, 8];
const CLOSE = 0.01;

export const LEAST_ZOOM = 1;
export const MOST_ZOOM = 8;

export function withinZoom(level: number): number {
  return Math.min(MOST_ZOOM, Math.max(LEAST_ZOOM, level));
}

export function stepFrom(level: number, step: ZoomStep): number {
  switch (step) {
    case "in":
      return LEVELS.find((one) => one > level + CLOSE) ?? MOST_ZOOM;
    case "out":
      return LEVELS.findLast((one) => one < level - CLOSE) ?? LEAST_ZOOM;
    case "whole":
      return LEAST_ZOOM;
  }
}
