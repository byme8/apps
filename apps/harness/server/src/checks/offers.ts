import { Checks } from "./checks";
import { log } from "../log";
import { RequestError, type SessionOption } from "../protocol";
import type { Provider } from "../providers/provider";

const TOO_LATE = "The agent did not tell its models in time.";

type Told = { options: SessionOption[] };

function noted(harness: string, error: unknown): void {
  if (error instanceof RequestError && error.code === "signIn") {
    return;
  }

  const why = error instanceof Error ? error.message : typeof error;

  log(`the models of ${harness} could not be read: ${why}`);
}

export class OfferChecks extends Checks<Told> {
  constructor(providers: readonly Provider[]) {
    super(providers, {
      tooLate: TOO_LATE,
      ask: async (provider, signal) => ({ options: await provider.offer(signal) }),
    });
  }

  override async check(harness: string): Promise<Told> {
    try {
      return await super.check(harness);
    } catch (error) {
      noted(harness, error);

      throw error;
    }
  }
}
