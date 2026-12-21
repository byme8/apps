import { RequestError } from "../../protocol";
import type { Provider } from "../provider";
import { MIN_VERSION, readiness } from "./find";
import { ClaudeSession } from "./session/session";

export const claude: Provider = {
  definition: {
    id: "claude",
    name: "Claude Code",
    installCommand: "curl -fsSL https://claude.ai/install.sh | bash",
    signInCommand: "claude",
    minVersion: MIN_VERSION,
  },
  readiness,
  async create(folder, sink) {
    const state = await readiness();

    if (state.kind !== "ready") {
      throw new RequestError("notReady", "Claude Code is not ready.");
    }

    return ClaudeSession.start(state.path, folder, sink);
  },
};
