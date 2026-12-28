import type { Scenario } from "../../script/step";
import { callHarness, say } from "../../script/steps";
import BLOCKED from "./blocked.html" with { type: "text" };
import CHART from "./chart.html" with { type: "text" };
import { pageFile } from "./file";
import { pageOffer } from "./offer";
import { site } from "./site";

const page: Scenario = {
  name: "page",
  about: "A reply with a live chart in the middle",
  steps: [
    say(`
      I took the times of all builds of this month from the log. Until the 11th a build took
      **about 28 seconds**, and then it doubled.
    `),
    callHarness({ kind: "showPage", title: "Build time in December", html: CHART }),
    say(`
      The jump came with the change of 12 December:

      - \`tauri\` joined the workspace, with 167 crates of its own.
      - The first build after it is slow, and later ones build only what changed.

      The numbers are the median of each day, so one slow build does not move a bar.
    `),
  ],
};

const blocked: Scenario = {
  name: "page-blocked",
  about: "A page that asks for hosts that are not allowed",
  steps: [
    callHarness({ kind: "showPage", title: "Too much", html: BLOCKED }),
    say("The line under the page says what was not loaded."),
  ],
};

const broken: Scenario = {
  name: "page-broken",
  about: "A page whose file does not exist, which shows nothing",
  steps: [
    callHarness({ kind: "showPage", title: "Gone", path: "no-such-page.html" }, ({ text }) => [
      say(`Harness answered: ${text}`),
    ]),
  ],
};

export const pages: Scenario[] = [page, blocked, broken, ...pageFile, pageOffer, site];
