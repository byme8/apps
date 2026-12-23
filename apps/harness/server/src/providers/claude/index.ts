import { RequestError } from "../../protocol";
import type { Provider } from "../provider";
import { MIN_VERSION, readiness } from "./find";
import { create, resume } from "./session/opening";

async function requireCli(): Promise<string> {
  const state = await readiness();

  if (state.kind !== "ready") {
    throw new RequestError("notReady", "Claude Code is not ready.");
  }

  return state.path;
}

export const claude: Provider = {
  definition: {
    id: "claude",
    name: "Claude Code",
    installCommand: "curl -fsSL https://claude.ai/install.sh | bash",
    signInCommand: "claude",
    minVersion: MIN_VERSION,
    steering: true,
    images: true,
  },
  readiness,
  async create(folder, sink) {
    return create({ cli: await requireCli(), folder, sink });
  },
  async resume(folder, known, sink) {
    return resume({ cli: await requireCli(), folder, sink }, known);
  },
};
