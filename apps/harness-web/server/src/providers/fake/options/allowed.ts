import type { Choice, ToolKind } from "../../../protocol";
import type { Card } from "../script/step";
import type { Options } from "./options";

type Scope = "edit" | "command" | "plan";

const SILENT_MODES: Record<Scope, readonly string[]> = {
  edit: ["acceptEdits", "auto", "bypassPermissions"],
  command: ["auto", "bypassPermissions"],
  plan: [],
};

function scopeOf(kind: ToolKind): Scope {
  switch (kind) {
    case "edit":
    case "delete":
    case "move":
      return "edit";
    case "switchMode":
      return "plan";
    default:
      return "command";
  }
}

function ruleFor({ input = [] }: Card): string | undefined {
  const command = input.find(({ kind }) => kind === "command");

  if (!command) {
    return undefined;
  }

  return `Bash(${command.value.split(/\s+/).slice(0, 2).join(" ")}:*)`;
}

function alwaysName(card: Card): string | undefined {
  const rule = ruleFor(card);

  if (scopeOf(card.kind) === "edit") {
    return "Yes, and allow all edits during this session";
  }

  return rule ? `Yes, and allow ${rule} in this project` : undefined;
}

export function choicesFor(card: Card): Choice[] {
  const always = alwaysName(card);
  const yes = { id: "allow", name: "Yes", allows: true };
  const no = { id: "deny", name: "No", allows: false };

  return always ? [yes, { id: "always", name: always, allows: true }, no] : [yes, no];
}

export class Allowed {
  private readonly rules = new Set<string>();

  constructor(private readonly options: Options) {}

  covers(card: Card): boolean {
    const rule = ruleFor(card);
    const isKnown = rule !== undefined && this.rules.has(rule);

    return isKnown || SILENT_MODES[scopeOf(card.kind)].includes(this.options.mode);
  }

  add(card: Card): void {
    const rule = ruleFor(card);

    if (scopeOf(card.kind) === "edit") {
      this.options.setMode("acceptEdits");
    } else if (rule) {
      this.rules.add(rule);
    }
  }
}
