import { tmpdir } from "node:os";
import { join } from "node:path";
import { setTimeout as sleep } from "node:timers/promises";

import type { Definition } from "../../protocol";
import { type Compared, missing } from "../compare";
import type { Known, Provider, Sink } from "../provider";
import { openDelayMs } from "./environment";
import { WHY_MISSING, compare } from "./keeping/history";
import { Library } from "./library";
import { FakeSession } from "./session/session";
import { type Line, Store, newSessionId } from "./store";

const VERSION = "1.0.0";
const PROGRAM = "fake-agent";
const SESSIONS_FOLDER = "harness-fake-sessions";

export type FakeSettings = {
  scenarios: string | undefined;
  sessions: string | undefined;
  hasConsole: boolean;
};

const DEFINITION: Definition = {
  id: "fake",
  name: "Fake agent",
  installCommand: `${PROGRAM} install`,
  signInCommand: `${PROGRAM} login`,
  minVersion: VERSION,
  steering: true,
  images: true,
};

function keptBy(store: Store, known: Known): { lines: Line[]; found: Compared } {
  if (!store.has(known.session)) {
    throw missing(WHY_MISSING);
  }

  const lines = store.read(known.session);

  return { lines, found: compare(lines, known) };
}

export function fakeProvider({ scenarios, sessions, hasConsole }: FakeSettings): Provider {
  const library = new Library(scenarios);
  const store = new Store(sessions ?? join(tmpdir(), SESSIONS_FOLDER));

  function sessionOf(id: string, folder: string, sink: Sink): FakeSession {
    const prefix = `${id}-${Date.now().toString(36)}`;

    return new FakeSession({ id, prefix, folder, sink, store }, library, hasConsole);
  }

  return {
    definition: DEFINITION,
    async readiness() {
      return { kind: "ready", path: PROGRAM, version: VERSION };
    },
    async create(folder, sink) {
      await sleep(openDelayMs());

      const session = sessionOf(newSessionId(), folder, sink);

      session.start();

      return session;
    },
    async resume(folder, known, sink) {
      await sleep(openDelayMs());

      const { lines, found } = keptBy(store, known);
      const session = sessionOf(known.session, folder, sink);

      session.start(lines, found);

      return session;
    },
    ...(hasConsole ? { scenarios: () => library.list() } : {}),
  };
}
