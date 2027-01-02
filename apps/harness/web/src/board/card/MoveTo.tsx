import { Button } from "@nobs/ui-kit-web/button";
import { MenuAt, MenuItem, type Point } from "@nobs/ui-kit-web/menu";
import { type ReactNode, useRef, useState } from "react";

import type { BoardCard } from "../../link/types";
import { goBack } from "../../shell/places";
import { moveTo } from "../acts";
import { canGoTo, nameOfColumn, PLACES } from "../words";

const GAP = 4;

type Size = "icon-xs" | "sm";
type PlacesProps = { card: BoardCard; at: Point; onClose: () => void };
type Look = { className: string; size: Size; tip?: string; tabIndex: number; children: ReactNode };

function Places({ card, at, onClose }: PlacesProps) {
  return (
    <MenuAt at={at} label={`Move ${card.title} to`} onClose={onClose} onGone={goBack}>
      {PLACES.map((place) => (
        <MenuItem
          disabled={!canGoTo(card, place)}
          key={place}
          onClick={() => moveTo(card.thread, place)}
        >
          {nameOfColumn(place)}
        </MenuItem>
      ))}
    </MenuAt>
  );
}

export function MoveTo({ card, tip, children, ...look }: Look & { card: BoardCard }) {
  const [at, setAt] = useState<Point | null>(null);
  const button = useRef<HTMLButtonElement>(null);
  const { title } = card;

  const open = (): void => {
    const place = button.current?.getBoundingClientRect();

    setAt(place ? { x: place.left, y: place.bottom + GAP } : null);
  };

  return (
    <>
      <Button
        {...look}
        aria-expanded={at !== null}
        aria-haspopup="menu"
        aria-label={`Move ${title} to`}
        data-popup-open={at ? "" : undefined}
        data-tip={at ? undefined : tip}
        onClick={open}
        ref={button}
        variant={tip === undefined ? "outline" : "ghost-muted"}
      >
        {children}
      </Button>
      {at && <Places at={at} card={card} onClose={() => setAt(null)} />}
    </>
  );
}
