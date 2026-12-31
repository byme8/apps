import type { FileDiff } from "../../../protocol";
import type { EditRules } from "./edit-rules";
import { isInside, isProtected } from "./places";

export type Decision = {
  answer: "allow" | "ask" | "deny" | "pass";
  reason?: string;
  offersAlways?: boolean;
};

type Wanted = { mode: string | undefined; named: string[]; files: FileDiff[]; rules: EditRules };

export const NOT_IN_PLAN =
  "Nothing was written: Plan mode changes no files. Finish the plan and let the user approve " +
  "it first.";

const NOT_ALLOWED = "Nothing was written: this mode refuses every edit that no rule allows.";
const NO_MODE = "Nothing was written: Harness does not know the permission mode of this session.";
const DENIED = "Nothing was written: the user's permission rules forbid changes to this file.";

const OUTSIDE =
  "Nothing was written: the user's settings forbid changes outside the working folders.";

const deny = (reason: string): Decision => ({ answer: "deny", reason });

function placesOf({ named, files, rules }: Wanted) {
  const full = files.map(({ path }) => path);
  const all = [...named, ...full];
  const inside = (path: string) => isInside(rules.folders, path);
  const isPlain = !all.some(isProtected);

  return {
    all,
    isPlain,
    isInside: all.every(inside),
    leadsOut: named.every(inside) && !full.every(inside),
    leadsToProtected: full.some(isProtected) && !named.some(isProtected),
  };
}

function allowedOrAsked(isAllowed: boolean, offersAlways: boolean): Decision {
  return isAllowed ? { answer: "allow" } : { answer: "ask", offersAlways };
}

export function decided(wanted: Wanted): Decision {
  const { mode, files, rules } = wanted;
  const places = placesOf(wanted);
  const edited = { paths: places.all, creates: files.some(({ old }) => old === undefined) };

  if (rules.denies(edited)) {
    return deny(DENIED);
  }

  if (rules.blocksOutside && !places.isInside) {
    return deny(OUTSIDE);
  }

  if (mode === "plan") {
    return deny(NOT_IN_PLAN);
  }

  const isRuled = rules.asks(edited) || rules.isPartial;
  const isAllowed = places.isPlain && rules.allows(edited);
  const isOrdinary = places.isPlain && places.isInside;

  switch (mode) {
    case "bypassPermissions":
      return { answer: isRuled ? "ask" : "pass" };
    case "auto":
      if (isRuled || places.leadsToProtected || (places.leadsOut && !isAllowed)) {
        return { answer: "ask" };
      }

      return { answer: isAllowed ? "allow" : "pass" };
    case "acceptEdits":
      return { answer: !isRuled && (isAllowed || isOrdinary) ? "allow" : "ask" };
    case "default":
      return allowedOrAsked(!isRuled && isAllowed, !isRuled && isOrdinary);
    case "dontAsk":
      return !isRuled && isAllowed ? { answer: "allow" } : deny(NOT_ALLOWED);
    default:
      return deny(NO_MODE);
  }
}
