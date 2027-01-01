import { z } from "zod";

const texts = z.array(z.string()).nullish();

const place = z.discriminatedUnion("type", [
  z.object({ type: z.literal("path"), path: z.string() }),
  z.object({ type: z.literal("glob_pattern"), pattern: z.string() }),
  z.object({
    type: z.literal("special"),
    value: z.looseObject({ kind: z.string(), subpath: z.string().nullish() }),
  }),
]);

const access = z.object({
  network: z.object({ enabled: z.boolean().nullish() }).nullish(),
  fileSystem: z
    .object({
      read: texts,
      write: texts,
      entries: z.array(z.object({ path: place, access: z.string() })).nullish(),
    })
    .nullish(),
});

export const commandAsked = z.object({
  kind: z.string().optional(),
  itemId: z.string(),
  reason: z.string().nullish(),
  networkApprovalContext: z.object({ host: z.string(), protocol: z.string() }).nullish(),
  command: z.string().nullish(),
  cwd: z.string().nullish(),
  additionalPermissions: access.nullish(),
  availableDecisions: z.array(z.unknown()).nullish(),
});

export const changeAsked = z.object({
  itemId: z.string(),
  reason: z.string().nullish(),
  grantRoot: z.string().nullish(),
});

export const accessAsked = z.object({
  itemId: z.string(),
  reason: z.string().nullish(),
  permissions: access,
});

export const grantAsked = z.object({ permissions: z.unknown() });

export const formAsked = z.object({
  serverName: z.string(),
  mode: z.string(),
  message: z.string().optional(),
  title: z.string().optional(),
  requestedSchema: z.looseObject({ properties: z.record(z.string(), z.unknown()) }).optional(),
  _meta: z
    .looseObject({
      codex_approval_kind: z.string().optional(),
      codex_requires_user_input: z.unknown().optional(),
      persist: z.union([z.string(), z.array(z.string())]).nullish(),
      tool_name: z.string().optional(),
      tool_params: z.unknown().optional(),
    })
    .nullish(),
});

export const inputAsked = z.object({
  itemId: z.string(),
  questions: z.array(
    z.object({
      id: z.string(),
      header: z.string(),
      question: z.string(),
      isSecret: z.boolean().nullish(),
      options: z.array(z.object({ label: z.string(), description: z.string() })).nullish(),
    }),
  ),
});

export const asideAsked = z.object({
  id: z.string(),
  questions: z
    .array(z.object({ title: z.string(), options: z.array(z.string()).nullish() }))
    .nonempty(),
});

export const resolved = z.object({ requestId: z.union([z.number(), z.string()]) });

const action = z.discriminatedUnion("type", [
  z.object({ type: z.literal("command"), command: z.string(), cwd: z.string() }),
  z.object({ type: z.literal("execve"), argv: z.array(z.string()), cwd: z.string() }),
  z.object({ type: z.literal("writeStdin"), stdin: z.string() }),
  z.object({ type: z.literal("applyPatch"), files: z.array(z.string()) }),
  z.object({
    type: z.literal("networkAccess"),
    host: z.string(),
    protocol: z.string(),
    port: z.number(),
  }),
  z.object({ type: z.literal("mcpToolCall"), server: z.string(), toolName: z.string() }),
  z.object({ type: z.literal("requestPermissions"), permissions: access }),
]);

export const reviewTold = z.object({
  reviewId: z.string(),
  targetItemId: z.string().nullish(),
  review: z.object({
    status: z.enum(["inProgress", "approved", "denied", "timedOut", "aborted"]),
    riskLevel: z.string().nullish(),
    rationale: z.string().nullish(),
  }),
  action: action.nullish().catch(null),
});

export type Access = z.infer<typeof access>;
export type ReviewedAction = z.infer<typeof action>;
export type Review = z.infer<typeof reviewTold>["review"];
export type FormAsked = z.infer<typeof formAsked>;
