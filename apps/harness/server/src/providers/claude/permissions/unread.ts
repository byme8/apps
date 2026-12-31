import type { Ask, Called } from "../../../protocol";
import type { LookCall, SymbolChange } from "../../../symbols";
import { rulesFor } from "./file-rules";
import { spelled } from "./places";

const DENIED =
  "Nothing was read: the user's permission rules forbid reading this file. Do not try another way.";

function refused(text: string): Called {
  return { text, failed: true };
}

function cuts(address: string): string[] {
  const whole = address.trim();
  const ends = [...whole.matchAll(/#/g)].map(({ index }) => whole.slice(0, index));

  return [...ends, whole].filter(Boolean);
}

export function pathsIn(changes: SymbolChange[]): string[] {
  return changes.flatMap((change) =>
    change.kind === "create" ? [change.path] : cuts(change.address),
  );
}

function namedIn(call: LookCall): string[] {
  switch (call.kind) {
    case "outline":
      return call.paths ?? [];
    case "readSymbol":
      return cuts(call.address);
    default:
      return [];
  }
}

function withLeftOut(called: Called, count: number): Called {
  const files = count === 1 ? "1 file" : `${count} files`;
  const said = `Left out by permission rules: ${files}`;

  return count === 0 ? called : { ...called, text: `${called.text}\n\n${said}` };
}

export async function askSymbols(ask: Ask, session: string, call: LookCall): Promise<Called> {
  const { folder } = call;
  const { rules, problem } = await rulesFor(session, folder);

  if (!rules) {
    return refused(`Nothing was read: ${problem}`);
  }

  const isUnread = rules.readDenials();

  if (!isUnread) {
    return ask.call(call);
  }

  if (
    namedIn(call)
      .flatMap((path) => spelled(folder, path))
      .some(isUnread)
  ) {
    return refused(DENIED);
  }

  const listed = await ask.call({ kind: "sourceFiles", folder });

  if (listed.failed) {
    return listed;
  }

  const without = (JSON.parse(listed.text) as string[]).filter(isUnread);
  const answer = await ask.call({ ...call, without });

  return call.kind === "readSymbol" ? answer : withLeftOut(answer, without.length);
}
