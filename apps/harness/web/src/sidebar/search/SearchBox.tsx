import { Button } from "@nobs/ui-kit-web/button";
import { isOfInputMethod } from "@nobs/ui-kit-web/input-method";
import { SearchIcon, XIcon } from "lucide-react";
import { type KeyboardEvent, useRef } from "react";

import { useSeen } from "../../link/store";
import { currentOf, isThread, setSpot, stepped, useCursor } from "../cursor";
import { SEARCH_FIELD } from "./escape";
import { clearSearch, enterFound, isSearching, search, useSearch } from "./typed";

const BOX = [
  "flex h-8 min-w-0 flex-1 cursor-text items-center gap-2 rounded-md border border-transparent",
  "px-[calc(--spacing(2)-1px)] text-sm hover:bg-[var(--control-hover)]",
  "focus-within:border-ring focus-within:bg-[var(--control-hover)]",
].join(" ");

const FIELD = [
  "h-full w-full min-w-0 bg-transparent outline-none placeholder:text-muted-foreground",
  "[&::-webkit-search-cancel-button]:appearance-none",
].join(" ");

function step(by: number): void {
  const seen = useSeen.getState();
  const threads = seen.listOrder.filter(isThread);
  const next = stepped(threads, currentOf(seen, useCursor.getState().spot), by);

  if (next !== null) {
    setSpot(next);
  }
}

const KEYS: Record<string, () => void> = {
  ArrowUp: () => step(-1),
  ArrowDown: () => step(1),
  Enter: enterFound,
};

function press(event: KeyboardEvent): void {
  const { key, altKey, ctrlKey, metaKey, shiftKey, nativeEvent } = event;
  const act = altKey || ctrlKey || metaKey || shiftKey ? undefined : KEYS[key];

  if (act && !isOfInputMethod(nativeEvent)) {
    event.preventDefault();
    act();
  }
}

function useFound(): string | undefined {
  const spot = useCursor((cursor) => cursor.spot);

  return useSeen((seen) => {
    const current = isSearching(seen) ? currentOf(seen, spot) : null;

    return current !== null && isThread(current) ? current : undefined;
  });
}

export function SearchBox() {
  const text = useSearch((typed) => typed.text);
  const found = useFound();
  const field = useRef<HTMLInputElement>(null);

  return (
    <label className={BOX}>
      <SearchIcon aria-hidden className="size-4 shrink-0 text-muted-foreground" />
      <input
        aria-activedescendant={found}
        aria-label="Search threads"
        autoComplete="off"
        className={FIELD}
        id={SEARCH_FIELD}
        onChange={({ target }) => search(target.value)}
        onKeyDown={press}
        placeholder="Search"
        ref={field}
        spellCheck={false}
        type="search"
        value={text}
      />
      {text !== "" && (
        <Button
          aria-label="Clear thread search"
          onClick={() => {
            clearSearch();
            field.current?.focus();
          }}
          size="icon-xs"
          variant="ghost-muted"
        >
          <XIcon className="size-3" />
        </Button>
      )}
    </label>
  );
}
