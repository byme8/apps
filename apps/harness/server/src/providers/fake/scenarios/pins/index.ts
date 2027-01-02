import type { Scenario } from "../../script/step";
import { callHarness, say, write } from "../../script/steps";
import MAP from "./map.html" with { type: "text" };
import NEWER from "./newer.html" with { type: "text" };

const MAP_PATH = "pin-demo/map.html";
const STEPS_PATH = "pin-demo/changes.md";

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

const pinned: Scenario = {
  name: "pin-page",
  about: "A page with a file, pinned by the agent, which says what it was told",
  steps: [
    write(MAP_PATH, MAP),
    callHarness(
      { kind: "showPage", title: "Project map", path: MAP_PATH, pin: true },
      ({ text }) => [say(`${text} Write **pin-page-again** for a newer one.`)],
    ),
  ],
};

const again: Scenario = {
  name: "pin-page-again",
  about: "A newer page that takes the pin of pin-page without asking for it",
  steps: [
    callHarness({ kind: "showPage", title: "project map", html: NEWER }, ({ text }) => [say(text)]),
  ],
};

const steps: Scenario = {
  name: "note-to-pin",
  about: "A reply to pin by hand as a note, with a list, code and the path of a file",
  steps: [
    write(STEPS_PATH, "# Changes\n\n- Pins keep pages and notes at hand.\n"),
    say(`
      ## Release steps

      1. Write what is new into [the list of changes](${STEPS_PATH}).
      2. Raise the version in \`Cargo.toml\`.
      3. Build and sign:

      \`\`\`
      bun tools/dev.ts release
      \`\`\`

      > The signing key has to be in the keychain **before** the build starts.

      Press the pin below to keep these steps at hand.
    `),
  ],
};

export const toPin: Scenario[] = [first, newer, pinned, again, steps];
