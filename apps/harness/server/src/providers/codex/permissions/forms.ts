import type { ToolPatch } from "../../../protocol";
import type { Level } from "../../../protocol/agents";
import { ASKING_TOOLS } from "../symbols/asking";
import { fieldsOf, mcpLook } from "../tools/looks";
import { ownLook } from "../tools/own";
import { said } from "../tools/results";
import type { Rows } from "../tools/rows";
import type { Asking } from "./asks";
import { type Ask, FOR_SESSION, NO, YES } from "./choices";
import { type FormAsked, formAsked } from "./types";

export type Refusal = { tool: ToolPatch; reply: object };

const TOOL_CALL = "mcp_tool_call";
const ACCEPT = { action: "accept", content: {}, _meta: null };
const DECLINE = { action: "decline", content: null, _meta: null };
const CANCEL = { action: "cancel", content: null, _meta: null };

function isPlain({ mode, requestedSchema, _meta: meta }: FormAsked): boolean {
  const hasFields = Object.keys(requestedSchema?.properties ?? { unknown: true }).length > 0;

  return (
    mode === "form" &&
    !hasFields &&
    !meta?.codex_approval_kind &&
    meta?.codex_requires_user_input !== true
  );
}

function toolOf({ frame, rows }: Asking, form: FormAsked): ToolPatch {
  const { serverName, message, _meta: meta } = form;
  const name = meta?.tool_name;
  const content = said(message);

  if (meta?.codex_approval_kind !== TOOL_CALL || !name) {
    const input = fieldsOf({ server: serverName });

    return { id: `form-${frame}`, title: `Answer ${serverName}`, kind: "other", input, content };
  }

  const id = rows.ofCall(serverName, name)?.id ?? `form-${frame}`;
  const call = { id, server: serverName, tool: name, arguments: meta.tool_params };

  return {
    id,
    ...(ownLook(call, rows) ?? mcpLook(serverName, name, meta.tool_params)),
    content,
  };
}

function isOwnCall({ serverName, _meta: meta }: FormAsked, { own }: Rows): boolean {
  const asking = ASKING_TOOLS[own.get(serverName) ?? ""];

  return (
    asking !== undefined &&
    meta?.codex_approval_kind === TOOL_CALL &&
    (meta.tool_name === undefined || meta.tool_name === asking)
  );
}

export function acceptedAtOnce(
  params: unknown,
  { rows, level }: { rows: Rows; level: () => Level },
): object | undefined {
  const isAsked = isOwnCall(formAsked.parse(params), rows) && level() !== "reviewed";

  return isAsked ? ACCEPT : undefined;
}

export function formAsk(asking: Asking): Ask | Refusal {
  const form = formAsked.parse(asking.params);
  const { serverName, _meta: meta } = form;
  const isCall = meta?.codex_approval_kind === TOOL_CALL;

  if (!isCall && !isPlain(form)) {
    const note = `${serverName} asked for a form that Harness cannot show, so it was declined.`;

    const tool: ToolPatch = {
      id: `form-${asking.frame}`,
      title: `Answer ${serverName}`,
      kind: "other",
      status: "declined",
      content: [...said(form.message ?? form.title), ...said(note)],
    };

    return { tool, reply: DECLINE };
  }

  const session = { ...FOR_SESSION, reply: { ...ACCEPT, _meta: { persist: "session" } } };
  const isOwn = isOwnCall(form, asking.rows);
  const isForSession = isCall && !isOwn && [meta.persist].flat().includes("session");

  return {
    tool: toolOf(asking, form),
    offers: [
      { ...YES, reply: ACCEPT },
      ...(isForSession ? [session] : []),
      { ...NO, reply: DECLINE },
    ],
    stop: CANCEL,
  };
}
