import type { HarnessCall, ToolPatch } from "../../../protocol";
import { aboutPatch, callTitle } from "../../threads";
import { HARNESS_SERVER, KIND_OF, SHOW_PAGE, aboutIn } from "../../tools/harness";
import { LOOK_UP_SERVER, READ, SEARCH, readTitle, searchTitle } from "../../tools/lookup";
import { fieldsOf } from "./looks";
import { type SourceLook, sourceLook } from "./source-looks";
import type { McpItem } from "./types";

export type OwnServers = ReadonlyMap<string, string>;

type Place = { own: OwnServers; folder: string };
type OwnCall = Pick<McpItem, "id" | "server" | "tool" | "arguments">;
type Fields = Record<string, unknown>;

const LOOK_UPS: Record<string, (given: Fields) => string> = {
  [SEARCH]: searchTitle,
  [READ]: readTitle,
};

export function namesFor(servers: string[], taken: string[]): Map<string, string> {
  const names = new Map<string, string>();

  for (const server of servers) {
    let name = server;

    for (let count = 2; taken.includes(name) || names.has(name); count += 1) {
      name = `${server}_${count}`;
    }

    names.set(name, server);
  }

  return names;
}

export function isShowPage({ server, tool }: Fields, own: OwnServers): boolean {
  return own.get(String(server)) === HARNESS_SERVER && tool === SHOW_PAGE;
}

export function ownLook(call: OwnCall, { own, folder }: Place): SourceLook | undefined {
  const server = own.get(call.server);
  const given = (call.arguments ?? {}) as Fields;

  if (server === LOOK_UP_SERVER) {
    const title = LOOK_UPS[call.tool]?.(given);

    return title === undefined ? undefined : { title, kind: "lookUp", input: fieldsOf(given) };
  }

  const kind = server === HARNESS_SERVER ? KIND_OF[call.tool] : undefined;

  if (!kind) {
    return sourceLook({ id: call.id, server, tool: call.tool, given }, folder);
  }

  const title = callTitle({ ...given, kind } as HarnessCall);

  return { title, kind: "thread", input: fieldsOf(given) };
}

export function ownEnd(call: McpItem, own: OwnServers): Pick<ToolPatch, "title" | "thread"> {
  const kind = own.get(call.server) === HARNESS_SERVER ? KIND_OF[call.tool] : undefined;
  const first = call.result?.content[0] as { text?: unknown } | undefined;
  const about = typeof first?.text === "string" ? aboutIn(first.text) : undefined;

  return kind && about && call.status === "completed" ? aboutPatch(kind, about) : {};
}
