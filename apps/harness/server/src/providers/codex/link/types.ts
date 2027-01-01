import { z } from "zod";

const id = z.union([z.number(), z.string()]);

export const frame = z.object({
  id: id.optional(),
  method: z.string().optional(),
  params: z.unknown().optional(),
  result: z.unknown().optional(),
  error: z.object({ code: z.number(), message: z.string() }).optional(),
});

export const anything = z.unknown();

export const accountRead = z.object({
  account: z.object({ type: z.string() }).nullable(),
  requiresOpenaiAuth: z.boolean(),
});

export const configRead = z.object({
  config: z.object({
    model: z.string().nullish(),
    developer_instructions: z.string().nullish(),
    project_doc_fallback_filenames: z.array(z.string()).nullish(),
    project_doc_max_bytes: z.number().nullish(),
    project_root_markers: z.array(z.string()).nullish(),
    mcp_servers: z.record(z.string(), z.unknown()).nullish(),
  }),
});

const sandbox = z.object({
  type: z.string(),
  networkAccess: z.unknown().optional(),
  writableRoots: z.array(z.unknown()).nullish(),
});

export const threadOpened = z.object({
  thread: z.object({ id: z.string() }),
  model: z.string(),
  reasoningEffort: z.string().nullish(),
  serviceTier: z.string().nullish(),
  approvalPolicy: z.unknown().optional(),
  approvalsReviewer: z.string().nullish(),
  sandbox: sandbox.nullish(),
  activePermissionProfile: z.object({ id: z.string(), extends: z.string().nullish() }).nullish(),
  collaborationMode: z.object({ mode: z.string() }).nullish(),
});

export const requirementsRead = z.object({
  requirements: z
    .object({
      allowedApprovalPolicies: z.array(z.unknown()).nullish(),
      allowedApprovalsReviewers: z.array(z.string()).nullish(),
      allowedSandboxModes: z.array(z.string()).nullish(),
      allowedPermissionProfiles: z.record(z.string(), z.boolean()).nullish(),
    })
    .nullish(),
});

const model = z.object({
  model: z.string(),
  displayName: z.string(),
  description: z.string(),
  supportedReasoningEfforts: z.array(z.object({ reasoningEffort: z.string() })),
  defaultReasoningEffort: z.string(),
  serviceTiers: z.array(z.object({ id: z.string() })),
  isDefault: z.boolean().optional(),
});

const pastTurn = z.object({
  id: z.string(),
  items: z.array(z.object({ type: z.string(), id: z.string(), clientId: z.string().nullish() })),
});

export const modelPage = z.object({ data: z.array(model), nextCursor: z.string().nullish() });
export const turnPage = z.object({ data: z.array(pastTurn), nextCursor: z.string().nullish() });
export const turnStarted = z.object({ turn: z.object({ id: z.string() }) });
export const settingsApplied = z.object({ status: z.literal("applied") });
export const ofThread = z.object({ threadId: z.string() });

const turnError = z.object({
  message: z.string(),
  codexErrorInfo: z.unknown(),
  additionalDetails: z.string().nullish(),
});

export const turnCompleted = z.object({
  turn: z.object({
    id: z.string(),
    status: z.enum(["completed", "interrupted", "failed", "inProgress"]),
    error: turnError.nullish(),
  }),
});

const skill = z.object({
  name: z.string(),
  description: z.string(),
  shortDescription: z.string().nullish(),
  interface: z.object({ shortDescription: z.string().nullish() }).nullish(),
  path: z.string(),
  enabled: z.boolean(),
});

export const skillsRead = z.object({
  data: z.array(
    z.object({
      skills: z.array(skill),
      errors: z.array(z.object({ path: z.string(), message: z.string() })),
    }),
  ),
});

const rateWindow = z.object({
  usedPercent: z.number(),
  windowDurationMins: z.number().nullish(),
  resetsAt: z.number().nullish(),
});

const spendLimit = z.object({
  unit: z.string().nullish(),
  limit: z.string(),
  remainingPercent: z.number(),
  resetsAt: z.number().nullish(),
});

const rateLimits = z.object({
  limitId: z.string().nullish(),
  limitName: z.string().nullish(),
  normalModelSlug: z.string().nullish(),
  primary: rateWindow.nullish(),
  secondary: rateWindow.nullish(),
  individualLimit: spendLimit.nullish(),
});

export const limitsUpdated = z.object({ rateLimits });

export const limitsRead = z.object({
  rateLimits: rateLimits.extend({ planType: z.string().nullish() }),
  rateLimitsByLimitId: z.record(z.string(), rateLimits).nullish(),
});

export const terminalStopped = z.object({ terminated: z.boolean() });

export const terminalsListed = z.object({
  data: z.array(z.object({ itemId: z.string() })),
  nextCursor: z.string().nullish(),
});

export const nameTold = z.object({ threadName: z.string().nullish() });
export const messageRead = z.object({ clientId: z.string().nullish() });

const userMessage = z.object({
  content: z.array(z.looseObject({ text: z.string().optional() })),
});

export const errorTold = z.object({ willRetry: z.boolean() });
export const messageDelta = z.object({ itemId: z.string(), delta: z.string() });
export const itemTold = z.object({ item: z.looseObject({ type: z.string() }) });

export const thoughtDelta = z.object({
  itemId: z.string(),
  delta: z.string(),
  summaryIndex: z.number(),
});

export const planTold = z.object({
  plan: z.array(
    z.object({ step: z.string(), status: z.enum(["pending", "inProgress", "completed"]) }),
  ),
});

export const usageTold = z.object({
  tokenUsage: z.object({
    last: z.object({ totalTokens: z.number() }),
    modelContextWindow: z.number().nullable(),
  }),
});

export function saidBy(item: unknown): string {
  const { content } = userMessage.parse(item);

  return content.flatMap(({ text }) => text ?? []).join("\n");
}

export type Frame = z.infer<typeof frame>;
export type FrameId = z.infer<typeof id>;
export type CodexConfig = z.infer<typeof configRead>["config"];
export type Account = z.infer<typeof accountRead>["account"];
export type RateLimits = z.infer<typeof rateLimits>;
export type RateWindow = z.infer<typeof rateWindow>;
export type SpendLimit = z.infer<typeof spendLimit>;
export type EndedTurn = z.infer<typeof turnCompleted>["turn"];
export type Requirements = z.infer<typeof requirementsRead>["requirements"];
export type OpenedThread = z.infer<typeof threadOpened>;
export type Model = z.infer<typeof model>;
export type PastTurn = z.infer<typeof pastTurn>;
export type Skill = z.infer<typeof skill>;
export type ItemTold = z.infer<typeof itemTold>["item"];
