import type {
  CanUseTool,
  PermissionResult,
  PermissionUpdate,
} from "@anthropic-ai/claude-agent-sdk";

import type { Choice, ToolPatch } from "../../../protocol";
import { requireChoice } from "../../checks";
import type { ToolUse } from "../fields";
import { REJECTED } from "../tools/result";
import { type Desk, OpenRequests, refusedAsTooLarge, tooLarge } from "./open";
import { alwaysName } from "./scope";

type Asked = Parameters<CanUseTool>[2];
type Always = { name: string; updates: PermissionUpdate[] };
type Offered = { choices: Choice[]; always: Always | undefined };

function offeredAlways({ suppressAlwaysAllowRule, suggestions }: Asked): Always | undefined {
  if (suppressAlwaysAllowRule || !suggestions) {
    return undefined;
  }

  const name = alwaysName(suggestions);

  return name ? { name, updates: suggestions } : undefined;
}

function choicesWith(always: Always | undefined): Choice[] {
  const yes = { id: "allow", name: "Yes", allows: true };
  const no = { id: "deny", name: "No", allows: false };

  return always ? [yes, { id: "always", name: always.name, allows: true }, no] : [yes, no];
}

function withPath(patch: ToolPatch, path: string | undefined): ToolPatch {
  const known = patch.paths ?? [];

  if (!path || known.includes(path)) {
    return patch;
  }

  return { ...patch, paths: [...known, path] };
}

function resultOf({ choices, always }: Offered, choice: string): PermissionResult {
  requireChoice(choices, choice);

  if (choice === "allow") {
    return { behavior: "allow" };
  }

  if (choice === "always" && always) {
    return { behavior: "allow", updatedPermissions: always.updates };
  }

  return { behavior: "deny", message: REJECTED };
}

export class Permissions {
  private readonly requests: OpenRequests<Offered>;

  constructor(private readonly desk: Desk) {
    this.requests = new OpenRequests("permissionClosed", desk);
  }

  async ask(use: ToolUse, asked: Asked): Promise<PermissionResult> {
    const always = offeredAlways(asked);
    const tool = withPath(this.desk.calls.describe(use), asked.blockedPath);
    const choices = choicesWith(always);

    if (refusedAsTooLarge(this.desk, tool, choices)) {
      return tooLarge();
    }

    const { request, answered } = this.requests.open(use.id, asked.signal, { choices, always });

    this.desk.sink({ event: "permission", data: { request, tool, choices } });

    return answered;
  }

  answer(request: number, choice: string): void {
    this.requests.settle(request, (offered) => resultOf(offered, choice));
  }

  stop(): void {
    this.requests.stop();
  }
}
