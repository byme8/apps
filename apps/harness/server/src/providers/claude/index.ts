import { RequestError } from "../../protocol";
import type { RunSettings } from "../../workers/types";
import type { Provider } from "../provider";
import { MIN_VERSION, readiness } from "./find";
import { icon } from "./icon";
import { claudeLimits } from "./limits";
import { LiveLimits } from "./live";
import { knownModes } from "./options/modes";
import { readOffer } from "./options/offer";
import { create, fork, resume } from "./session/opening";
import { claudeSmall } from "./small";

async function requireCli(): Promise<string> {
  const state = await readiness();

  if (state.kind !== "ready") {
    throw new RequestError("notReady", "Claude Agent is not ready.");
  }

  return state.path;
}

const small = claudeSmall(requireCli);
const live = new LiveLimits();

export const claudeProvider = (runs: RunSettings | undefined): Provider => ({
  small,
  definition: {
    smallRoom: small.room,
    id: "claude",
    name: "Claude Agent",
    colour: "#d97757",
    icon,
    installCommand: "curl -fsSL https://claude.ai/install.sh | bash",
    signInCommand: "claude",
    minVersion: MIN_VERSION,
    steering: true,
    images: true,
    harnessTools: true,
    forking: true,
    modes: knownModes(),
  },
  readiness,
  limits: claudeLimits(requireCli, live),
  offer: async (signal) => readOffer(await requireCli(), signal),
  async create(host) {
    return create({ cli: await requireCli(), live, runs, ...host });
  },
  async resume(host, known) {
    return resume({ cli: await requireCli(), live, runs, ...host }, known);
  },
  async fork(host, known) {
    return fork({ cli: await requireCli(), live, runs, ...host }, known);
  },
});
