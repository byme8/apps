import { createHash } from "node:crypto";

import { z } from "zod";

import { RequestError } from "../../../protocol";
import type { Link } from "../link/link";
import { CHECK_PATCH, CHECK_PROGRAM } from "./guard";
import { CLOSED_PROGRAMS } from "./programs";

const LONGEST_S = 100;
const LAYER = "/<session-flags>/config.toml";

const TOOL = "${tool_name}";
const PATCH = { patch: "${tool_input.command}", folder: "${cwd}", tool: TOOL };
const PROGRAM = { tool: TOOL, folder: "${cwd}", given: "${tool_input}" };

const NOT_CLOSED =
  "Symbol tools are on for this folder, but Codex does not run the check with which Harness " +
  "keeps its other tools away from source files. Hooks are switched off in Codex's settings, " +
  "or a requirement allows only managed ones. Allow hooks in Codex, or switch Symbol tools " +
  "off for this folder, then press Retry.";

const hooksListed = z.object({
  data: z.array(
    z.object({
      hooks: z.array(
        z.object({
          key: z.string(),
          source: z.string(),
          enabled: z.boolean(),
          currentHash: z.string(),
          trustStatus: z.string(),
        }),
      ),
    }),
  ),
});

function sorted(value: unknown): unknown {
  if (Array.isArray(value)) {
    return value.map(sorted);
  }

  if (typeof value !== "object" || value === null) {
    return value;
  }

  const fields = Object.entries(value).sort(([one], [other]) => (one < other ? -1 : 1));

  return Object.fromEntries(fields.map(([name, field]) => [name, sorted(field)]));
}

function hashOf(group: { matcher: string; hooks: object[] }): string {
  const identity = JSON.stringify(sorted({ event_name: "pre_tool_use", ...group }));

  return `sha256:${createHash("sha256").update(identity).digest("hex")}`;
}

export class OwnHooks {
  private readonly groups: { matcher: string; hooks: object[] }[];
  private readonly hashes: Map<string, string>;

  constructor(server: string) {
    const group = (matcher: string, tool: string, input: object) => ({
      matcher,
      hooks: [{ type: "mcp_tool", server, tool, input, timeout: LONGEST_S, onFailure: "block" }],
    });

    this.groups = [group("^(apply_patch|Bash)$", CHECK_PATCH, PATCH)];

    if (CLOSED_PROGRAMS.length > 0) {
      const matcher = `^mcp__(${CLOSED_PROGRAMS.join("|")})__.*$`;

      this.groups.push(group(matcher, CHECK_PROGRAM, PROGRAM));
    }

    this.hashes = new Map(
      this.groups.map((one, at) => [`${LAYER}:pre_tool_use:${at}:0`, hashOf(one)]),
    );
  }

  get settings(): object {
    const trusted = [...this.hashes].map(([key, hash]) => [key, { trusted_hash: hash }]);

    return { PreToolUse: this.groups, state: Object.fromEntries(trusted) };
  }

  async require(link: Link, threadId: string): Promise<void> {
    const { data } = await link.request("hooks/list", { threadId }, hooksListed);
    const listed = data.flatMap(({ hooks }) => hooks);

    const runs = [...this.hashes].every(([key, hash]) =>
      listed.some(
        (hook) =>
          hook.key === key &&
          hook.source === "sessionFlags" &&
          hook.currentHash === hash &&
          hook.trustStatus === "trusted" &&
          hook.enabled,
      ),
    );

    if (!runs) {
      throw new RequestError("agent", NOT_CLOSED);
    }
  }
}
