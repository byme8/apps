import type { ListItem } from "../../link/types";

const CHIP = [
  "flex w-max max-w-64 items-center gap-2 rounded-md border border-border bg-popover px-2 py-1",
  "text-popover-foreground text-small shadow-[0_16px_40px_-18px_rgb(0_0_0/55%)]",
].join(" ");

export function namesOf(item: ListItem): { name: string; more: string | null } {
  if (item.kind === "thread") {
    const { below } = item.placed;

    return { name: item.title, more: below > 0 ? `${below} below` : null };
  }

  if (item.kind === "run") {
    return { name: item.name, more: null };
  }

  const { name, count } = item;
  const threads = count === 1 ? "1 thread" : `${count} threads`;

  return { name, more: count > 0 ? threads : null };
}

export function Preview({ item }: { item: ListItem }) {
  const { name, more } = namesOf(item);

  return (
    <div className={CHIP} data-testid="dragged">
      <span className="truncate font-medium">{name}</span>
      {more !== null && <span className="shrink-0 text-muted-foreground">{more}</span>}
    </div>
  );
}
