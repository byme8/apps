import type { Provider } from "../provider";
import { Library } from "./library";
import { FakeSession } from "./session/session";

const VERSION = "1.0.0";
const PROGRAM = "fake-agent";

let sessionsStarted = 0;

export function fakeProvider(savedIn: string | undefined, hasConsole: boolean): Provider {
  const library = new Library(savedIn);

  return {
    definition: {
      id: "fake",
      name: "Fake agent",
      installCommand: `${PROGRAM} install`,
      signInCommand: `${PROGRAM} login`,
      minVersion: VERSION,
    },
    async readiness() {
      return { kind: "ready", path: PROGRAM, version: VERSION };
    },
    async create(folder, sink) {
      sessionsStarted += 1;

      const id = `${PROGRAM}-${process.pid}-${sessionsStarted}`;

      return new FakeSession({ id, folder, sink }, library, hasConsole);
    },
    ...(hasConsole ? { scenarios: () => library.list() } : {}),
  };
}
