import { tmpdir } from "node:os";
import { join } from "node:path";
import { setTimeout as sleep } from "node:timers/promises";

import type { HarnessState } from "../../protocol";
import { type Compared, missing } from "../compare";
import type { Host, Known, Provider } from "../provider";
import { type AgentWay, firstWay, openDelayMs, secondWay, smallRoom } from "./environment";
import { WHY_MISSING, compare, compareForFork, upTo } from "./keeping/history";
import type { Library } from "./library";
import { fakeLimits } from "./limits";
import { fakeOffer } from "./options/offer";
import { removePagesOfDead } from "./script/pages";
import { type Persona, SECOND, inName, programOf } from "./persona";
import { FakeSession } from "./session/session";
import { fakeSmall } from "./small";
import { type Line, Store, newSessionId } from "./store";

const OLD_VERSION = "0.1.0";
const UNUSABLE = "It did not answer, as it was asked to.";
const SESSIONS_FOLDER = "harness-fake-sessions";

export type FakeSettings = {
  sessions: string | undefined;
  hasConsole: boolean;
};

type Kept = { lines: Line[]; found: Compared };

function stateOf(way: AgentWay, { definition }: Persona): HarnessState {
  const path = programOf(definition.id);

  switch (way) {
    case "missing":
    case "none":
      return { kind: "missing" };
    case "old":
      return { kind: "tooOld", path, version: OLD_VERSION };
    case "unusable":
      return { kind: "unusable", path, reason: UNUSABLE };
    case "ready":
      return { kind: "ready", path, version: definition.minVersion };
  }
}

function linesOf(store: Store, { session }: Known, why: string): Line[] {
  if (!store.has(session)) {
    throw missing(why);
  }

  return store.read(session);
}

function keptBy(store: Store, known: Known, why: string): Kept {
  const lines = linesOf(store, known, why);

  return { lines, found: compare(lines, known, why) };
}

function forkedBy(store: Store, known: Known, why: string): Kept & { id: string } {
  const all = linesOf(store, known, why);
  const found = compareForFork(all, known, why);
  const lines = upTo(all, found.mark);
  const id = newSessionId();

  for (const line of lines) {
    store.append(id, line);
  }

  return { id, lines, found };
}

function opener(
  sessionOf: (host: Host, id: string) => FakeSession,
  keptOf: (known: Known) => Kept,
  forkOf: (known: Known) => Kept & { id: string },
): Pick<Provider, "create" | "resume" | "fork"> {
  return {
    async create(host) {
      await sleep(openDelayMs());

      const session = sessionOf(host, newSessionId());

      session.start();

      return session;
    },
    async resume(host, known) {
      await sleep(openDelayMs());

      const { lines, found } = keptOf(known);
      const session = sessionOf(host, known.session);

      session.start(lines, found);

      return session;
    },
    async fork(host, known) {
      await sleep(openDelayMs());

      const { id, lines, found } = forkOf(known);
      const session = sessionOf(host, id);

      session.start(lines, found);

      return session;
    },
  };
}

export function fakeProvider(
  { sessions, hasConsole }: FakeSettings,
  persona: Persona,
  library: Library,
): Provider {
  const base = sessions ?? join(tmpdir(), SESSIONS_FOLDER);
  const kept = persona.folder === undefined ? base : join(base, persona.folder);
  const store = new Store(kept);
  const way = persona === SECOND ? secondWay : firstWay;
  const why = inName(WHY_MISSING, persona);
  const hasScenarios = hasConsole && persona !== SECOND;

  if (hasScenarios) {
    removePagesOfDead();
  }

  const sessionOf = (host: Host, id: string) => {
    const prefix = `${id}-${Date.now().toString(36)}`;

    return new FakeSession({ ...host, id, prefix, store, persona }, library, hasConsole);
  };

  return {
    definition: { ...persona.definition, smallRoom: smallRoom() },
    small: fakeSmall(kept),
    readiness: () => Promise.resolve(stateOf(way(), persona)),
    limits: fakeLimits(persona === SECOND),
    offer: fakeOffer(persona),
    ...opener(
      sessionOf,
      (known) => keptBy(store, known, why),
      (known) => forkedBy(store, known, why),
    ),
    ...(hasScenarios ? { scenarios: () => library.list() } : {}),
  };
}
