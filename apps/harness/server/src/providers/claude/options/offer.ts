import type { SessionOption } from "../../../protocol";
import { requireAccount } from "../session/query";
import { askSilently } from "../silent";
import { Options } from "./options";

export function readOffer(cli: string, signal: AbortSignal): Promise<SessionOption[]> {
  return askSilently(cli, signal, async (running) => {
    const started = await running.initializationResult();

    requireAccount(started.account);

    const options = await Options.read(running, started);

    return options.list();
  });
}
