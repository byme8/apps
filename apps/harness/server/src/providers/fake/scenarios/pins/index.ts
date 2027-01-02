import type { Scenario } from "../../script/step";
import { callHarness, say, write } from "../../script/steps";
import MAP from "./map.html" with { type: "text" };
import NEWER from "./newer.html" with { type: "text" };

const MAP_PATH = "pin-demo/map.html";

const first: Scenario = {
  name: "page-to-pin",
  about: "A page with a file, to pin by hand; it also offers text without a click",
  steps: [
    write(MAP_PATH, MAP),
    callHarness({ kind: "showPage", title: "Project map", path: MAP_PATH }),
    say(`
      The map is in \`${MAP_PATH}\`. Point at it and press **Pin** to keep it at hand. Write
      **newer-page-to-pin** for another page of the same title.
    `),
  ],
};

const newer: Scenario = {
  name: "newer-page-to-pin",
  about: "A newer page without a file, whose title differs from page-to-pin only in its case",
  steps: [
    callHarness({ kind: "showPage", title: "project MAP", html: NEWER }),
    say("This is the newer map. Pinned, it takes the place of the first one."),
  ],
};

export const pagesToPin: Scenario[] = [first, newer];
