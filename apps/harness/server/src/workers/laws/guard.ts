import { existsSync, readFileSync } from "node:fs";
import { resolve } from "node:path";
import { checkForbiddenIn } from "./forbidden";
import { checkClosed, checkLaws } from "./laws";
import { checkNamed } from "./named";
import { inside, realTarget, same, TEMP_ROOTS } from "./paths";
import { checkReplaced } from "./replaced";
import { type Command, commandsIn, literal, Refused, scriptOf, textOf } from "./shell";
import type { Piece } from "./text/piece";
import { piecesIn } from "./text/pieces";
import { workedOut } from "./unknown";
import type { Policy } from "../types";
import type { Where } from "./removal";

const ASSIGNMENTS = /^(?:[A-Za-z_]\w*=(?:"(?:\\.|[^"\\])*"|'[^']*'|\\.|[^\s"'\\])*\s+)+/;

const folded = (text: string) => text.trim().replace(/\s+/g, " ");

function textsOf(source: string, commands: Command[]): string[] {
  const ofPiece = ({ text }: Piece) => [folded(text), folded(text.trim().replace(ASSIGNMENTS, ""))];

  const ofCommand = (command: Command) => {
    const { name, args, text } = command;

    return [textOf([literal(name), ...args]), text, scriptOf(command) ?? ""];
  };

  return [
    source.trim(),
    ...piecesIn(source).flatMap(ofPiece),
    ...commands.flatMap(ofCommand),
  ].filter(Boolean);
}

function bashPatterns(file: string): string[] {
  if (!existsSync(file)) {
    return [];
  }

  let settings: { permissions?: { deny?: string[]; ask?: string[] } };

  try {
    settings = JSON.parse(readFileSync(file, "utf8"));
  } catch (e) {
    throw new Refused(
      `[RULE-guard-fail-closed] ${file} is not valid JSON, so its deny rules cannot be read: ${e}`,
    );
  }

  const rules: string[] = [
    ...(settings.permissions?.deny ?? []),
    ...(settings.permissions?.ask ?? []),
  ];

  return rules.flatMap((rule) =>
    rule === "Bash" ? ["*"] : (/^Bash\(([\s\S]*)\)$/.exec(rule)?.[1] ?? []),
  );
}

function toRegex(pattern: string): RegExp {
  const normal = pattern.endsWith(":*") ? pattern.slice(0, -2) + " *" : pattern;
  const optionalTail = normal.endsWith(" *");

  const body = (optionalTail ? normal.slice(0, -2) : normal)
    .split("*")
    .map((part) => part.replace(/[.+?^${}()|[\]\\]/g, "\\$&"))
    .join("[\\s\\S]*");

  return new RegExp(`^${body}${optionalTail ? "(?:\\s[\\s\\S]*)?" : ""}$`);
}

function checkRules(command: string, { policy }: Where): void {
  const patterns = policy.ruleFiles.flatMap(bashPatterns);
  const commands = commandsIn(command);
  const candidates = textsOf(command, commands);

  for (const pattern of patterns) {
    const regex = toRegex(pattern);

    if (candidates.some((candidate) => regex.test(candidate))) {
      throw new Refused(`[permissions.deny] Bash(${pattern}) refuses: ${command}`);
    }
  }

  const [unknown] = patterns.length ? commands.flatMap((one) => workedOut(one) ?? []) : [];

  if (unknown !== undefined) {
    throw new Refused(
      `[permissions.deny] ${unknown} is worked out as the command runs, so Harness cannot say ` +
        `whether the user's Bash rules forbid it. Write it literally.`,
    );
  }
}

export async function checkCommand(command: string, where: Where): Promise<void> {
  checkRules(command, where);
  await checkForbiddenIn(command, where);
  await checkNamed(command, where);
  await checkLaws(command, where);
  checkReplaced(command);
}

export function checkWrite(path: string, roots: string[], policy: Policy): string {
  const target = realTarget(resolve(path));
  const allowed = [...roots.map((root) => realTarget(resolve(root))), ...TEMP_ROOTS];

  checkClosed(target, policy);

  if (!allowed.some((root) => same(target, root) || inside(target, root))) {
    throw new Refused(
      `[RULE-worker-write] ${target} is outside the project, the run folder and the temp folder`,
    );
  }

  return target;
}
