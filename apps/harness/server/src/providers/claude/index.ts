import { RequestError } from "../../protocol";
import type { Provider } from "../provider";
import { MIN_VERSION, readiness } from "./find";
import { knownModes } from "./options/modes";
import { create, fork, resume } from "./session/opening";
import { claudeSmall } from "./small";

async function requireCli(): Promise<string> {
  const state = await readiness();

  if (state.kind !== "ready") {
    throw new RequestError("notReady", "Claude Code is not ready.");
  }

  return state.path;
}

const small = claudeSmall(requireCli);

export const claude: Provider = {
  small,
  definition: {
    smallRoom: small.room,
    id: "claude",
    name: "Claude Code",
    installCommand: "curl -fsSL https://claude.ai/install.sh | bash",
    signInCommand: "claude",
    minVersion: MIN_VERSION,
    steering: true,
    images: true,
    askingMode: "default",
    modes: knownModes(),
  },
  readiness,
  async create(host) {
    return create({ cli: await requireCli(), ...host });
  },
  async resume(host, known) {
    return resume({ cli: await requireCli(), ...host }, known);
  },
  async fork(host, known) {
    return fork({ cli: await requireCli(), ...host }, known);
  },
};
