import { ENTRIES } from "../pictures/subjects";
import type { Scene } from "../snapshots";

const PAGE = ["one slow build does not move a bar"];
const BLOCKED = ["The line under the page says", "This page tried to load from"];

export const scenes: Scene[] = [
  { name: "page", prompt: "page", appearance: "light", subject: [ENTRIES], shows: PAGE },
  { name: "page-dark", prompt: "page", appearance: "dark", subject: [ENTRIES], shows: PAGE },
  {
    name: "page-blocked",
    prompt: "page-blocked",
    appearance: "light",
    subject: [ENTRIES],
    shows: BLOCKED,
  },
];
