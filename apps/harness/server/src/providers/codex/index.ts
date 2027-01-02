import { RequestError } from "../../protocol";
import type { RunSettings } from "../../workers/types";
import type { Provider } from "../provider";
import { MIN_VERSION, readiness } from "./find";
import { icon } from "./icon";
import { CodexLimits } from "./limits";
import { MODES } from "./options/modes";
import { readOffer } from "./options/offer";
import { create, fork, resume } from "./session/opening";
import { codexSmall } from "./small";

async function requireCli(): Promise<string> {
  const state = await readiness();

  if (state.kind !== "ready") {
    throw new RequestError("notReady", "Codex is not ready.");
  }

  return state.path;
}

const small = codexSmall(requireCli);
const limits = new CodexLimits();

export const codexProvider = (runs: RunSettings | undefined): Provider => ({
  small,
  definition: {
    smallRoom: small.room,
    id: "codex",
    name: "Codex",
    colour: "#10a37f",
    icon,
    installCommand: "curl -fsSL https://chatgpt.com/codex/install.sh | sh",
    signInCommand: "codex login",
    minVersion: MIN_VERSION,
    steering: true,
    images: true,
    harnessTools: true,
    forking: true,
    modes: MODES,
  },
  readiness,
  limits: async (signal) => limits.read(await requireCli(), signal),
  offer: async (signal) => readOffer(await requireCli(), signal),
  async create(host) {
    return create({ cli: await requireCli(), limits, runs, ...host });
  },
  async resume(host, known) {
    return resume({ cli: await requireCli(), limits, runs, ...host }, known);
  },
  async fork(host, known) {
    return fork({ cli: await requireCli(), limits, runs, ...host }, known);
  },
});
