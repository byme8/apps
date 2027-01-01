import { type Mode, SHARED_OPTIONS, type SessionOption } from "../../../protocol";
import type { OpenedThread, Requirements } from "../link/types";

type Reviewer = "user" | "auto_review";
type SandboxMode = "read-only" | "workspace-write" | "danger-full-access";

type Settings = {
  sandbox: SandboxMode;
  approvalPolicy: "on-request" | "never";
  approvalsReviewer: Reviewer;
  isPlan?: boolean;
};

type CodexMode = Mode & { settings: Settings };
type OwnMode = Omit<Mode, "level">;
type Thinking = { model: string; effort: string | undefined };
type Found = Partial<OpenedThread>;

export const READ_ONLY = "read-only";
export const PLAN = "plan";
export const OWN_SETTINGS = "codex-settings";

const ON_REQUEST = { approvalPolicy: "on-request", approvalsReviewer: "user" } as const;

const CODEX_MODES: CodexMode[] = [
  {
    value: PLAN,
    name: "Plan",
    level: "plan",
    description: "Reads and runs commands in a sandbox, makes a plan and changes nothing",
    settings: { sandbox: "read-only", ...ON_REQUEST, isPlan: true },
  },
  {
    value: READ_ONLY,
    name: "Read only",
    level: "asks",
    description: "Runs commands in a sandbox that cannot write, and asks before it changes a file",
    settings: { sandbox: "read-only", ...ON_REQUEST },
  },
  {
    value: "ask-for-approval",
    name: "Ask for approval",
    level: "edits",
    description:
      "Edits files and runs commands in the folder, and asks for the network and other folders",
    settings: { sandbox: "workspace-write", ...ON_REQUEST },
  },
  {
    value: "approve-for-me",
    name: "Approve for me",
    level: "reviewed",
    description: "As Ask for approval, but a model of Codex decides on the requests",
    settings: {
      sandbox: "workspace-write",
      approvalPolicy: "on-request",
      approvalsReviewer: "auto_review",
    },
  },
  {
    value: "full-access",
    name: "Full access",
    level: "free",
    description: "Runs everything without a sandbox and never asks",
    neverAsks: true,
    settings: {
      sandbox: "danger-full-access",
      approvalPolicy: "never",
      approvalsReviewer: "user",
    },
  },
];

const OWN: OwnMode = {
  value: OWN_SETTINGS,
  name: "Codex settings",
  description: "What Codex\u2019s own settings allow",
};

const POLICIES = {
  "read-only": "readOnly",
  "workspace-write": "workspaceWrite",
  "danger-full-access": "dangerFullAccess",
} as const;

const PROFILES = {
  "read-only": ":read-only",
  "workspace-write": ":workspace",
  "danger-full-access": ":danger-full-access",
} as const;

function known({ settings: _, ...mode }: CodexMode): Mode {
  return mode;
}

function shown({ settings: _, level: __, ...mode }: CodexMode): OwnMode {
  return mode;
}

export const MODES: Mode[] = CODEX_MODES.map(known);

function isAllowed({ settings }: CodexMode, requirements: Requirements): boolean {
  const { sandbox, approvalPolicy, approvalsReviewer } = settings;
  const profiles = requirements?.allowedPermissionProfiles;

  return (
    (requirements?.allowedSandboxModes?.includes(sandbox) ?? true) &&
    (requirements?.allowedApprovalPolicies?.includes(approvalPolicy) ?? true) &&
    (requirements?.allowedApprovalsReviewers?.includes(approvalsReviewer) ?? true) &&
    (!profiles || profiles[PROFILES[sandbox]] === true)
  );
}

function isPlain({ sandbox, activePermissionProfile: profile }: Found): boolean {
  const isNamed = profile ? !profile.id.startsWith(":") || Boolean(profile.extends) : false;

  return !isNamed && !sandbox?.networkAccess && !sandbox?.writableRoots?.length;
}

function equals({ settings }: CodexMode, found: Found): boolean {
  const { sandbox, approvalPolicy, approvalsReviewer, isPlan = false } = settings;
  const neverAsks = approvalPolicy === "never";

  return (
    found.sandbox?.type === POLICIES[sandbox] &&
    found.approvalPolicy === approvalPolicy &&
    (neverAsks || found.approvalsReviewer === approvalsReviewer) &&
    (found.collaborationMode?.mode === "plan") === isPlan
  );
}

export function modeOf(found: Found): string {
  const equal = isPlain(found) && CODEX_MODES.find((mode) => equals(mode, found));

  return equal ? equal.value : OWN_SETTINGS;
}

export function reviewerNow(running: string, wanted: string): Reviewer | undefined {
  const [from, to] = [running, wanted].map((value) => {
    return CODEX_MODES.find((mode) => mode.value === value)?.settings;
  });

  const isSame = from?.sandbox === to?.sandbox && from?.approvalPolicy === to?.approvalPolicy;
  const isPlan = Boolean(from?.isPlan) || Boolean(to?.isPlan);

  return isSame && !isPlan ? to?.approvalsReviewer : undefined;
}

export function modeOption(
  value: string,
  requirements: Requirements,
  running = value,
): SessionOption {
  const used = [value, running];

  const offered = CODEX_MODES.filter(
    (mode) => used.includes(mode.value) || isAllowed(mode, requirements),
  ).map(shown);

  return {
    id: SHARED_OPTIONS.mode,
    name: "Mode",
    description: "What it may do without asking",
    value,
    ...(running === value ? {} : { running }),
    groups: [{ values: used.includes(OWN_SETTINGS) ? [OWN, ...offered] : offered }],
  };
}

export function modeSettings(value: string, { model, effort }: Thinking) {
  const mode = CODEX_MODES.find((known) => known.value === value);

  if (!mode) {
    return {};
  }

  const { sandbox, approvalPolicy, approvalsReviewer, isPlan } = mode.settings;

  return {
    sandboxPolicy: { type: POLICIES[sandbox] },
    approvalPolicy,
    approvalsReviewer,
    collaborationMode: {
      mode: isPlan ? "plan" : "default",
      settings: { model, reasoning_effort: effort ?? null, developer_instructions: null },
    },
  };
}
