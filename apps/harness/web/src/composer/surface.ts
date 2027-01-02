const EDGE = [
  "border-[color-mix(in_srgb,var(--border)_75%,var(--background))]",
  "dark:border-[color-mix(in_srgb,var(--border)_72%,var(--background))]",
].join(" ");

const FILL = "bg-popover dark:bg-[color-mix(in_srgb,var(--popover)_82%,var(--background))]";

export const BOX = [
  "relative z-10 shrink-0 rounded-composer border shadow-[0_1px_2px_rgb(0_0_0/5%)]",
  "dark:shadow-none",
  EDGE,
  FILL,
].join(" ");

export const PANEL = [
  "mx-[22px] -mb-4 flex min-h-0 flex-col rounded-t-composer border border-b-0 pb-4",
  EDGE,
  FILL,
].join(" ");

export const PICKER_PANEL = [
  "absolute inset-x-[21px] bottom-full mb-px rounded-t-composer border border-b-0 p-2",
  EDGE,
  FILL,
].join(" ");

export const PICKER_BELOW = [
  "absolute inset-x-[21px] top-full mt-px rounded-b-composer border border-t-0 p-2",
  EDGE,
  FILL,
].join(" ");

export const FOOT = "flex items-end justify-end gap-2 px-2 pb-2";

const FIELD = [
  "field-sizing-content block w-full resize-none bg-transparent text-reading",
  "outline-none placeholder:text-muted-foreground",
].join(" ");

export function fieldClass(isShort: boolean): string {
  return `${FIELD} ${isShort ? "min-h-[1lh] max-h-[3lh]" : "min-h-[2lh] max-h-[8lh]"}`;
}
