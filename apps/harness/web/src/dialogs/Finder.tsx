import { cn } from "@nobs/ui-kit-web/cn";
import { isOfInputMethod } from "@nobs/ui-kit-web/input-method";
import { SearchIcon } from "lucide-react";
import { type KeyboardEvent, useEffect, useId, useRef, useState } from "react";

import { intend } from "../link/store";
import type { Parent } from "../link/types";
import { offeredFor } from "./offered";

export const NAME = "Move under…";

const FIELD = [
  "h-11 w-full min-w-0 bg-transparent text-sm outline-none placeholder:text-muted-foreground",
].join(" ");

const ROW = [
  "flex cursor-pointer flex-col rounded-lg px-2.5 py-1.5 text-sm [content-visibility:auto]",
  "[contain-intrinsic-size:auto_--spacing(12)]",
].join(" ");

type ListProps = {
  id: string;
  parents: readonly Parent[];
  at: number;
  onPoint: (at: number) => void;
  onChoose: (parent: Parent) => void;
};

function Offered({ id, parents, at, onPoint, onChoose }: ListProps) {
  const list = useRef<HTMLUListElement>(null);

  useEffect(() => {
    list.current?.children[at]?.scrollIntoView({ block: "nearest" });
  }, [at, parents]);

  return (
    <ul
      aria-label={NAME}
      className="min-h-0 scroll-py-2 overflow-y-auto border-border border-t p-2"
      id={id}
      onMouseDown={(event) => event.preventDefault()}
      ref={list}
      role="listbox"
    >
      {parents.map((parent, own) => (
        <li
          aria-selected={own === at}
          className={cn(ROW, own === at && "bg-accent text-accent-foreground")}
          id={`${id}-${own}`}
          key={parent.thread}
          onClick={() => onChoose(parent)}
          onMouseMove={() => own !== at && onPoint(own)}
          role="option"
        >
          <span className="truncate">{parent.title}</span>
          <span className="truncate text-muted-foreground text-small">{parent.section}</span>
        </li>
      ))}
    </ul>
  );
}

function moved({ key }: KeyboardEvent, at: number, count: number): number | null {
  switch (key) {
    case "ArrowDown":
      return Math.min(at + 1, count - 1);
    case "ArrowUp":
      return Math.max(at - 1, 0);
    case "PageDown":
      return Math.min(at + 6, count - 1);
    case "PageUp":
      return Math.max(at - 6, 0);
    default:
      return null;
  }
}

type FinderProps = { number: number; offered: Parent[] };

function useFinder({ number, offered }: FinderProps) {
  const [query, setQuery] = useState("");
  const [at, setAt] = useState(0);
  const parents = offeredFor(offered, query);
  const shown = Math.min(at, parents.length - 1);

  const choose = (parent: Parent | undefined): void => {
    if (parent) {
      intend({ kind: "choose", dialog: number, parent: parent.thread });
    }
  };

  const press = (event: KeyboardEvent): void => {
    const next = moved(event, shown, parents.length);

    if (isOfInputMethod(event.nativeEvent) || (next === null && event.key !== "Enter")) {
      return;
    }

    event.preventDefault();

    if (next === null) {
      choose(parents[shown]);
    } else {
      setAt(Math.max(next, 0));
    }
  };

  const type = (text: string): void => {
    setQuery(text);
    setAt(0);
  };

  return { choose, parents, press, query, setAt, shown, type };
}

export function Finder(props: FinderProps) {
  const { choose, parents, press, query, setAt, shown, type } = useFinder(props);
  const id = useId();

  return (
    <>
      <label className="flex shrink-0 cursor-text items-center gap-2 px-4">
        <SearchIcon aria-hidden className="size-4 shrink-0 text-muted-foreground" />
        <input
          aria-activedescendant={shown < 0 ? undefined : `${id}-${shown}`}
          aria-controls={id}
          aria-expanded
          aria-label={NAME}
          autoComplete="off"
          autoFocus
          className={FIELD}
          onChange={({ target }) => type(target.value)}
          onKeyDown={press}
          placeholder={NAME}
          role="combobox"
          spellCheck={false}
          value={query}
        />
      </label>
      {parents.length === 0 ? (
        <p className="border-border border-t px-4 py-3 text-muted-foreground">No threads found</p>
      ) : (
        <Offered at={shown} id={id} onChoose={choose} onPoint={setAt} parents={parents} />
      )}
    </>
  );
}
