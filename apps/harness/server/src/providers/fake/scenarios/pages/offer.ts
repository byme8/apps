import type { Scenario } from "../../script/step";
import { callHarness, say } from "../../script/steps";
import CHART from "./offer.html" with { type: "text" };

export const pageOffer: Scenario = {
  name: "page-offer",
  about: "A chart whose bars put a question into the message box",
  steps: [
    callHarness({ kind: "showPage", title: "Build time in December", html: CHART }),
    say("Click a day, and a question about it stands in the message box."),
  ],
};
