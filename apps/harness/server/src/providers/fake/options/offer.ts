import { RequestError, type SessionOption } from "../../../protocol";
import { offerWay } from "../environment";
import { forEver } from "../limits";
import type { Persona } from "../persona";
import { Options } from "./options";

export function fakeOffer(persona: Persona): (signal: AbortSignal) => Promise<SessionOption[]> {
  return async (signal) => {
    switch (offerWay()) {
      case "never":
        return forEver(signal);
      case "fail":
        throw new RequestError("agent", "The fake models failed, as they were asked to.");
      case "told":
        return new Options(persona).list();
    }
  };
}
