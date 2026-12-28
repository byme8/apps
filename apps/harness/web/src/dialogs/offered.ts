import type { Parent } from "../link/types";

export function offeredFor(offered: readonly Parent[], query: string): Parent[] {
  const words = query.toLowerCase().split(/\s+/).filter(Boolean);

  return offered.filter(({ title, section }) => {
    const text = `${title} ${section}`.toLowerCase();

    return words.every((word) => text.includes(word));
  });
}
