import { Button } from "@nobs/ui-kit-web/button";
import { cn } from "@nobs/ui-kit-web/cn";
import { Maximize2Icon } from "lucide-react";
import { useRef, useState } from "react";

import { leavePage } from "../board/escape";
import { keyOf } from "../link/scope";
import { intend, intendHere, useScope } from "../link/store";
import type { Row, Scope } from "../link/types";
import { Frame } from "./Frame";
import type { Shown } from "./hear";
import { Missing } from "./Missing";
import { PinButton } from "./PinButton";

const OPEN = "rounded-full before:rounded-full dark:bg-popover";

const OVER_PAGE = "absolute end-2 top-2 z-10 flex gap-1";

const ON_HOVER = [
  "opacity-0 transition-opacity duration-150",
  "focus-visible:opacity-100 group-hover/page:opacity-100",
].join(" ");

type PageRow = Extract<Row, { kind: "page" }>;
type Told = { height: number; hosts: string[] };

const heights = new Map<string, number>();

function useTold(entry: number, first: number): [Told, (said: Shown) => void] {
  const now = useScope();
  const [scope] = useState<Scope | null>(now);
  const place = scope ? keyOf(scope, entry) : "";

  const [told, setTold] = useState<Told>(() => ({
    height: heights.get(place) ?? first,
    hosts: [],
  }));

  const hear = (said: Shown): void => {
    if (said.kind === "blocked") {
      setTold((now) => ({ ...now, hosts: said.hosts }));
    } else if (said.kind === "height") {
      if (scope && heights.get(place) !== said.height) {
        heights.set(place, said.height);
        intend({ kind: "pageMeasured", thread: scope.thread, entry, height: said.height });
      }

      setTold((now) => (now.height === said.height ? now : { ...now, height: said.height }));
    }
  };

  return [told, hear];
}

function OpenLarge({ entry, className }: { entry: number; className?: string }) {
  return (
    <Button
      aria-label="Open large"
      className={cn(OPEN, className)}
      data-tip="Open large"
      onClick={() => intendHere((thread) => ({ kind: "openPage", thread, entry }))}
      size="icon-sm"
    >
      <Maximize2Icon className="size-3.5" />
    </Button>
  );
}

export function PageFrame({ entry, page }: { entry: number; page: PageRow }) {
  const [{ height, hosts }, hear] = useTold(entry, page.height);
  const frame = useRef<HTMLIFrameElement>(null);

  if (page.address === null) {
    return (
      <div className="flex items-center gap-2">
        <Missing>The page “{page.title}” is no longer on disk.</Missing>
        {page.source !== null && (
          <>
            <PinButton entry={entry} />
            <OpenLarge entry={entry} />
          </>
        )}
      </div>
    );
  }

  return (
    <figure className="group/page relative">
      <div className={OVER_PAGE}>
        <PinButton className={ON_HOVER} entry={entry} />
        <OpenLarge className={ON_HOVER} entry={entry} />
      </div>
      <Frame
        address={page.address}
        frame={frame}
        height={height}
        onLeave={leavePage}
        onSaid={hear}
        title={page.title}
      />
      {hosts.length > 0 && (
        <figcaption className="readable mt-1 text-muted-foreground text-small">
          This page tried to load from {hosts.join(", ")}, which is not allowed.
        </figcaption>
      )}
    </figure>
  );
}
