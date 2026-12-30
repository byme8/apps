import type { Change } from "../../../web/src/link/types";
import { AROUND } from "../../../web/test/fixtures/around";
import { pictured } from "../../checks/support/pictured";
import type { Scene } from "../../snapshots";

const SMALLEST = { width: 480, height: 360 };
const WIDE = { width: 1280, height: 800 };
const SMALL = ["sub-agent", "citations", "context"];

function scenesOf(name: string, changes: Change[]): Scene[] {
  const scene = {
    name: `stub-around-${name}`,
    subject: "window" as const,
    moves: true,
    batch: pictured(...changes),
    look: name === "background" ? WIDE : undefined,
  };

  const both: Scene[] = [
    { ...scene, appearance: "light" },
    { ...scene, name: `${scene.name}-dark`, appearance: "dark" },
  ];

  if (SMALL.includes(name)) {
    both.push({ ...scene, name: `${scene.name}-small`, appearance: "light", look: SMALLEST });
  }

  return both;
}

export const scenes: Scene[] = Object.entries(AROUND).flatMap(([name, changes]) => {
  return scenesOf(name, changes);
});
