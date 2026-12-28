import type { PermissionUpdate } from "@anthropic-ai/claude-agent-sdk";

type RulesUpdate = Extract<PermissionUpdate, { type: "addRules" }>;

const PLACES: Record<PermissionUpdate["destination"], string | undefined> = {
  session: "during this session",
  localSettings: "in this project",
  projectSettings: "in this project, for everyone who shares its settings",
  userSettings: "in every project",
  cliArg: undefined,
};

function allowedRules({ behavior, rules }: RulesUpdate): string | undefined {
  if (behavior !== "allow") {
    return undefined;
  }

  const names = rules.map(({ toolName, ruleContent }) => {
    return ruleContent === undefined ? `every use of ${toolName}` : `${toolName}(${ruleContent})`;
  });

  return `allow ${names.join(", ")}`;
}

function chosenMode(mode: string): string {
  return mode === "acceptEdits" ? "allow all edits" : `switch to the mode ${mode}`;
}

function change(update: PermissionUpdate): string | undefined {
  switch (update.type) {
    case "setMode":
      return chosenMode(update.mode);
    case "addDirectories":
      return `allow access to ${update.directories.join(", ")}`;
    case "addRules":
      return allowedRules(update);
    default:
      return undefined;
  }
}

function scope(update: PermissionUpdate): string | undefined {
  const place = PLACES[update.destination];
  const changed = change(update);

  return place && changed ? `${changed} ${place}` : undefined;
}

export function alwaysName(updates: PermissionUpdate[]): string | undefined {
  const scopes = updates.map(scope);

  if (scopes.length === 0 || scopes.includes(undefined)) {
    return undefined;
  }

  return `Yes, and ${scopes.join(" and ")}`;
}
