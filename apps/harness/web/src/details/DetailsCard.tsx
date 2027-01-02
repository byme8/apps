import { cn } from "@nobs/ui-kit-web/cn";
import { focusOn } from "@nobs/ui-kit-web/place";
import { type RefObject, useEffect, useLayoutEffect, useRef } from "react";

import { intend, useSeen } from "../link/store";
import type { Details } from "../link/types";
import { closeOverByClick } from "../shell/over";
import { focusMessage } from "../shell/places";
import { About } from "./About";
import { Background } from "./background/Background";
import { placeBefore, useCardPlace } from "./card";
import { Context } from "./Context";
import { Limits } from "./limits/Limits";
import { Pinned } from "./pins/Pinned";
import { GAP, WIDTH } from "./place";
import { Repository } from "./Repository";
import { SubAgents } from "./SubAgents";

const CARD = [
  "absolute z-20 flex flex-col overflow-y-auto overscroll-contain rounded-composer border",
  "border-border bg-popover shadow-[0_1px_2px_rgb(0_0_0/5%)] outline-none dark:shadow-none",
].join(" ");

const LIFTED = [
  "z-30 shadow-[0_16px_40px_-18px_rgb(0_0_0/55%)]",
  "dark:shadow-[0_18px_44px_-18px_rgb(0_0_0/80%)]",
].join(" ");

const STYLE = { top: GAP, right: GAP, width: WIDTH, maxHeight: `calc(100% - ${2 * GAP}px)` };

function watch(): () => void {
  intend({ kind: "watchDetails", isSeen: true });

  return () => intend({ kind: "watchDetails", isSeen: false });
}

function giveBack(): void {
  const isLost = document.activeElement === document.body;

  if (isLost && !useSeen.getState().dialog && !focusOn(placeBefore())) {
    focusMessage();
  }
}

function useFocusOver(card: RefObject<HTMLElement | null>, isOver: boolean): void {
  useLayoutEffect(() => {
    if (!isOver) {
      return undefined;
    }

    card.current?.focus({ preventScroll: true });

    return () => {
      setTimeout(giveBack);
    };
  }, [card, isOver]);
}

function Card({ details, isOver }: { details: Details; isOver: boolean }) {
  const card = useRef<HTMLElement>(null);
  const { pins, repo, usage, subAgents, background } = details;

  useEffect(watch, []);

  useFocusOver(card, isOver);

  return (
    <aside
      aria-label="Thread details"
      aria-modal={isOver || undefined}
      className={cn(CARD, isOver && LIFTED)}
      ref={card}
      role={isOver ? "dialog" : "complementary"}
      style={STYLE}
      tabIndex={-1}
    >
      <About details={details} />
      {pins.length > 0 && <Pinned pages={pins} />}
      {repo && <Repository repo={repo} />}
      {usage && <Context usage={usage} />}
      <Limits agent={details.agent} />
      {subAgents.length > 0 && <SubAgents agents={subAgents} />}
      {background.length > 0 && <Background work={background} />}
    </aside>
  );
}

export function DetailsCard() {
  const place = useCardPlace();
  const details = useSeen((seen) => seen.details);

  if (place === "hidden" || !details) {
    return null;
  }

  return (
    <>
      {place === "over" && (
        <div
          className="absolute inset-0 z-30"
          data-testid="details-behind"
          onMouseDown={(event) => {
            event.preventDefault();
            closeOverByClick();
          }}
        />
      )}
      <Card details={details} isOver={place === "over"} />
    </>
  );
}
