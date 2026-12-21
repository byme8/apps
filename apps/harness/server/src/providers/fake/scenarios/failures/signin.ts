import type { Scenario } from "../../script/step";
import { fail } from "../../script/steps";

export const signin: Scenario = {
  name: "signin",
  about: "The agent is signed out; the message comes back into the message box",
  steps: [
    fail({
      kind: "signIn",
      message: "The login has expired. The fake agent only pretends this; Retry is enough.",
      detail: "",
      sessionEnded: false,
    }),
  ],
};
