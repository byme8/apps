import { tmpdir } from "node:os";

import { Link } from "./link/link";

type Silent = {
  cli: string;
  signal: AbortSignal;
  noticed?: (method: string, params: unknown) => void;
  complained?: (said: string) => void;
  ended?: (reason: string) => void;
};

const nothing = (): void => undefined;

export async function askSilently<T>(
  { cli, signal, noticed = nothing, complained = nothing, ended = nothing }: Silent,
  ask: (link: Link) => Promise<T>,
): Promise<T> {
  signal.throwIfAborted();

  const link = new Link({ cli, folder: tmpdir(), sink: nothing, complained, noticed, ended });
  const stop = (): void => void link.close();

  signal.addEventListener("abort", stop, { once: true });

  try {
    return await ask(link);
  } finally {
    signal.removeEventListener("abort", stop);
    await link.close();
  }
}
