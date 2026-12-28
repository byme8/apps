export const SECTION = "flex flex-col px-2 pt-2 pb-2.5 not-first:border-border not-first:border-t";

export const ROW = [
  "flex h-8 w-full min-w-0 shrink-0 items-center gap-2.5 rounded-lg px-2.5 text-left font-medium",
  "text-[13px] text-foreground/80 [&>svg]:size-4 [&>svg]:shrink-0 [&>svg]:text-muted-foreground",
].join(" ");

export const PRESSED = [
  "cursor-pointer outline-none hover:bg-accent focus-visible:ring-2 focus-visible:ring-inset",
  "focus-visible:ring-ring",
].join(" ");

export const NAME = "min-w-0 flex-1 truncate";
export const ASIDE = "shrink-0 font-normal text-muted-foreground text-small";
export const LINE = "flex h-6 shrink-0 items-center gap-2.5 px-2.5 text-small";
