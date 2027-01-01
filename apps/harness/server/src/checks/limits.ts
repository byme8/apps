import { Checks } from "./checks";
import type { Limits, Provider } from "../providers/provider";

const TOO_LATE = "The agent did not tell its limits in time.";

export class LimitChecks extends Checks<{ limits: Limits }> {
  constructor(providers: readonly Provider[]) {
    super(providers, {
      tooLate: TOO_LATE,
      ask: async (provider, signal) => ({ limits: await provider.limits(signal) }),
    });
  }
}
