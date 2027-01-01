import type { ToolPatch } from "../../../protocol";
import type { FrameId } from "../link/types";
import { commandLook, fieldsOf, filesLook, hostLook } from "../tools/looks";
import { said } from "../tools/results";
import type { Rows } from "../tools/rows";
import { accessFields, accessLook } from "./access";
import { type Ask, FOR_FILES, FOR_SESSION, NO, STOP, YES, decisionOffers } from "./choices";
import { accessAsked, changeAsked, commandAsked, grantAsked } from "./types";

export type Asking = { frame: FrameId; params: unknown; rows: Rows };

export function commandAsk({ frame, params, rows }: Asking): Ask {
  const asked = commandAsked.parse(params);
  const { itemId, networkApprovalContext: network, command, cwd } = asked;
  const offers = decisionOffers(asked.availableDecisions);
  const content = said(asked.reason);

  if (network) {
    return { tool: { id: `network-${frame}`, ...hostLook(network), content }, offers, stop: STOP };
  }

  const more = asked.additionalPermissions ? accessFields(asked.additionalPermissions) : {};
  const isInput = asked.kind === "writeStdin";
  const look = command ? commandLook({ command, cwd }, rows.folder, more) : {};
  const input = { title: "Write to a running command" };

  const tool: ToolPatch = {
    id: isInput ? `input-${frame}` : itemId,
    ...look,
    ...(isInput ? input : {}),
    content,
  };

  return { tool, offers, stop: STOP };
}

export function changeAsk({ params, rows }: Asking): Ask {
  const { itemId, reason, grantRoot } = changeAsked.parse(params);
  const row = rows.find(itemId) ?? { id: itemId, ...filesLook([], rows.folder) };
  const root = grantRoot ? { input: fieldsOf({ "write in": grantRoot }) } : {};
  const content = [...said(reason), ...(row.content ?? [])];

  return { tool: { ...row, ...root, content }, offers: decisionOffers(FOR_FILES), stop: STOP };
}

export function accessAsk({ frame, params }: Asking): Ask {
  const { reason, permissions } = accessAsked.parse(params);
  const { permissions: wanted } = grantAsked.parse(params);
  const refusal = { permissions: {}, scope: "turn" };

  return {
    tool: { id: `access-${frame}`, ...accessLook(permissions), content: said(reason) },
    offers: [
      { ...YES, reply: { permissions: wanted, scope: "turn" } },
      { ...FOR_SESSION, reply: { permissions: wanted, scope: "session" } },
      { ...NO, reply: refusal },
    ],
    stop: refusal,
  };
}
