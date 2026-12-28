import type { Card, Scenario } from "../../script/step";
import { say, use } from "../../script/steps";
import { picture } from "./picture";

const PAPER: [number, number, number] = [244, 245, 248];
const SIDE: [number, number, number] = [226, 229, 236];
const BAR: [number, number, number] = [37, 84, 217];

function drawing(columns: number): (x: number, y: number) => [number, number, number] {
  return (x, y) => {
    if (x < 180) {
      return SIDE;
    }

    const column = Math.floor((x - 220) / 60);
    const isInside = column >= 0 && column < columns && (x - 220) % 60 < 40;

    return isInside && y > 420 - column * 45 && y < 460 ? BAR : PAPER;
  };
}

function seen(path: string, image: string): Card {
  return {
    title: `Read ${path}`,
    kind: "read",
    path,
    before: [],
    after: [{ kind: "other", value: "image" }],
    images: [image],
    outcome: "completed",
    ms: 400,
  };
}

export const look: Scenario = {
  name: "look",
  about: "Reads two pictures, which are shown under their rows",
  steps: [
    say("I look at the two screenshots."),
    use(seen("shots/before.png", picture(900, 520, drawing(5)))),
    use(seen("shots/after.png", picture(420, 520, drawing(3)))),
    say("The bars are cut off in the narrow window."),
  ],
};
