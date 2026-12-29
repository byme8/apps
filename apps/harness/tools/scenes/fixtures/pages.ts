import { PAGES } from "../../../web/test/fixtures/pages";
import { pictured } from "../../checks/support/pictured";
import type { Scene } from "../../snapshots";

const { waiting: _, ...atRest } = PAGES;

export const scenes: Scene[] = Object.entries(atRest).flatMap(([name, changes]) => {
  const batch = pictured(...changes);

  return [
    { name: `stub-pages-${name}`, appearance: "light", subject: "window", batch },
    { name: `stub-pages-${name}-dark`, appearance: "dark", subject: "window", batch },
  ];
});
