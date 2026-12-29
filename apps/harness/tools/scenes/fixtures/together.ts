import { TOGETHER } from "../../../web/test/fixtures/together";
import { pictured } from "../../checks/support/pictured";
import type { Scene } from "../../snapshots";

const SMALLEST = { width: 480, height: 360 };
const SMALL = ["settle", "theirs", "leaving", "parents", "messages"];

function scenesOf(name: string): Scene[] {
  const batch = pictured(...(TOGETHER[name] ?? []));

  const small = {
    subject: "window" as const,
    moves: true,
    batch,
    look: SMALLEST,
    name: `stub-together-${name}-small`,
  };

  return [
    { name: `stub-together-${name}`, appearance: "light", subject: "window", moves: true, batch },
    {
      name: `stub-together-${name}-dark`,
      appearance: "dark",
      subject: "window",
      moves: true,
      batch,
    },
    ...(SMALL.includes(name) ? [{ ...small, appearance: "light" } as const] : []),
  ];
}

export const scenes: Scene[] = Object.keys(TOGETHER).flatMap(scenesOf);
