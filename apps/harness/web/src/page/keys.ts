import { type Act, actOf } from "../shell/keys";
import type { PressedKey } from "./messages";

const FROM_A_PAGE = [
  "earlier",
  "next",
  "previous",
  "threads",
  "details",
  "terminal",
  "settings",
  "usage",
] as const;

type FromPage = (typeof FROM_A_PAGE)[number] & Act;

export function nameOf(pressed: PressedKey): FromPage | "leave" | undefined {
  const { key, code, ctrl, meta, shift, alt } = pressed;

  if (key === "Escape") {
    return ctrl || meta || shift || alt ? undefined : "leave";
  }

  const held = { ctrlKey: ctrl, metaKey: meta, shiftKey: shift, altKey: alt };
  const act = actOf({ key, code, ...held });

  return FROM_A_PAGE.find((name) => name === act);
}
