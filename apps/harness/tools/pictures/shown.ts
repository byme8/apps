import type { Page } from "../../web/node_modules/@playwright/test";
import type { Start } from "../checks/app";
import { SMALLEST } from "../checks/support/around";
import type { Scene } from "../snapshots";
import type { Subject } from "./subjects";

export type Play = (page: Page) => Promise<void>;

export type Shown = {
  subject: Subject;
  play: Play;
  start?: Start;
  height?: number;
  isWhole?: boolean;
  isSmallest?: boolean;
  isDarkToo?: boolean;
};

const CARD = { width: 1280, height: 800 };

function scene(name: string, shown: Shown, isDark: boolean): Scene {
  const { subject, play, start, height, isWhole, isSmallest } = shown;

  return {
    name: isDark ? `${name}-dark` : name,
    appearance: isDark ? "dark" : "light",
    subject: isWhole && !isDark ? "window" : subject,
    ...(start ? { start } : {}),
    look: isSmallest ? SMALLEST : { ...CARD, ...(height ? { height } : {}) },
    moves: true,
    play,
  };
}

export function scenesFrom(all: Record<string, Shown>): Scene[] {
  return Object.entries(all).flatMap(([name, shown]) => {
    const both = shown.isDarkToo ? [false, true] : [false];

    return both.map((isDark) => scene(name, shown, isDark));
  });
}
