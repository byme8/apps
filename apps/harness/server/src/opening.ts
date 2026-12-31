import { stat } from "node:fs/promises";

import { type Ask, RequestError, type SessionOption } from "./protocol";
import type { Known, Provider, Session, Sink } from "./providers/provider";

export type Opened = {
  session: string;
  options: SessionOption[];
  mark?: string | undefined;
  read: string[];
};

export type Start = (provider: Provider, sink: Sink, ask: Ask) => Promise<Session>;
export type Opening = { thread: number; harness: string; folder: string; start: Start };

export type Creating = {
  thread: number;
  harness: string;
  folder: string;
  symbols?: boolean | undefined;
};

export type Resuming = Known & Creating & { fork?: boolean | undefined };

export type Sending = {
  thread: number;
  message: number;
  uuid: string;
  text: string;
  images?: string[] | undefined;
  context?: string | undefined;
};

export async function requireFolder(path: string): Promise<void> {
  const found = await stat(path).catch(() => undefined);

  if (!found?.isDirectory()) {
    throw new RequestError("folder", `${path} is not a folder.`);
  }
}
