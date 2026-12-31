import { Refused } from "./laws/shell";

const INSTEAD: Record<string, string> = {
  fetch: "sh() with curl",
  Bun: "sh(), read() and write()",
  process: "sh(); only process.env, cwd() and platform can be read",
  Function: "ordinary functions",
  eval: "ordinary functions",
  Worker: "Promise.all over sh()",
};

function refuse(name: string): never {
  throw new Refused(
    `[RULE-worker-sdk] ${name} is not available in a worker; ` +
      `use ${INSTEAD[name] ?? "the functions of a worker"}`,
  );
}

export function closed(name: string, readable: Record<string, unknown> = {}): unknown {
  const fail = () => refuse(name);

  return new Proxy(function () {}, {
    get: (_, key) =>
      typeof key === "string" && Object.hasOwn(readable, key) ? readable[key] : fail(),
    set: fail,
    apply: fail,
    construct: fail,
  });
}

export function closeCodeFromText(): void {
  const kinds = [function () {}, async function () {}, function* () {}, async function* () {}];

  for (const kind of kinds) {
    Object.defineProperty(Object.getPrototypeOf(kind), "constructor", {
      value: () => refuse("Function"),
    });
  }

  globalThis.eval = () => refuse("eval");
}
