import { create } from "zustand";

import type { Seen } from "../../link/apply";
import { intend, useSeen } from "../../link/store";
import { openThread } from "../acts";
import { currentOf, useCursor } from "../cursor";

type Search = { text: string; asked: string | null; isEntering: boolean };

export const useSearch = create<Search>()(() => ({ text: "", asked: null, isEntering: false }));

export function isSearching({ finding }: Pick<Seen, "finding">): boolean {
  return finding.search.trim() !== "";
}

export function search(text: string): void {
  useSearch.setState({ text, asked: text, isEntering: false });
  intend({ kind: "search", text });
}

export function clearSearch(): void {
  if (useSearch.getState().text !== "") {
    search("");
  }
}

function openFound(): void {
  const seen = useSeen.getState();
  const key = currentOf(seen, useCursor.getState().spot);
  const item = key === null ? undefined : seen.listItems.get(key);

  if (item?.kind === "thread" && isSearching(seen)) {
    openThread(item, "enter");
    clearSearch();
  }
}

export function enterFound(): void {
  const { asked } = useSearch.getState();

  if (asked === null || asked === useSeen.getState().finding.search) {
    openFound();
  } else {
    useSearch.setState({ isEntering: true });
  }
}

export function heedSearch({ finding }: Seen, before: Seen): void {
  if (finding === before.finding) {
    return;
  }

  const { asked, isEntering } = useSearch.getState();

  if (asked === null || finding.isSettled !== before.finding.isSettled) {
    useSearch.setState({ text: finding.search, asked: null, isEntering: false });
  } else if (finding.search === asked) {
    useSearch.setState({ asked: null, isEntering: false });

    if (isEntering) {
      openFound();
    }
  }
}
