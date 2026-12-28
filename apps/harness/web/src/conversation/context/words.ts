import type { Got, Topic } from "../../link/types";

export const WRITER = "The compacted texts were written by a small model.";

const GOT: Record<Got, string> = {
  whole: "Word for word",
  text: "Compacted",
  mention: "A short mention",
  counted: "Only counted",
};

export function aboutOf({ entries, isOne, got }: Topic): string {
  return `${isOne ? "Entry" : "Entries"} ${entries} · ${GOT[got]}`;
}
