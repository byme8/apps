import { fakeSite } from "../../environment";
import type { Scenario } from "../../script/step";
import { say } from "../../script/steps";

const ADDRESS = fakeSite();

export const site: Scenario = {
  name: "site",
  about: "Names a local site as a link and as code",
  steps: [
    say(`
      The server runs. Open [the site](${ADDRESS}), or go to \`${ADDRESS}\` yourself.
    `),
  ],
};
