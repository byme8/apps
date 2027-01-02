import type { ListItem } from "../../link/types";
import { Chip } from "./Floating";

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
  return <Chip {...namesOf(item)} />;
}
