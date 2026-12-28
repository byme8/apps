import { useLayoutEffect, useRef } from "react";
import { createPortal } from "react-dom";

import { CITE_KEYS } from "../shell/words";
import { openField, useChipPlace, useCiting } from "./selection";

const MARGIN = 8;

const CHIP = [
  "fixed z-40 inline-flex h-6 cursor-pointer select-none items-center gap-2 whitespace-nowrap",
  "rounded-lg border border-border bg-popover px-2 text-small outline-none",
  "shadow-[0_16px_40px_-18px_rgb(0_0_0/55%)] hover:bg-[var(--control-hover)]",
  "dark:shadow-[0_18px_44px_-18px_rgb(0_0_0/80%)]",
].join(" ");

type Released = NonNullable<ReturnType<typeof useCiting.getState>["released"]>;

function ChipAt({ released }: { released: Released }) {
  const chip = useRef<HTMLButtonElement>(null);
  const place = useChipPlace(released);

  useLayoutEffect(() => {
    const now = chip.current;

    if (now && place) {
      const { offsetWidth: width, offsetHeight: height } = now;

      now.style.left = `${Math.min(place.x, innerWidth - width - MARGIN)}px`;
      now.style.top = `${Math.min(place.y, innerHeight - height - MARGIN)}px`;
    }
  });

  return (
    place && (
      <button
        aria-label="Cite"
        className={CHIP}
        data-cite=""
        onClick={openField}
        onMouseDown={(event) => event.preventDefault()}
        ref={chip}
        tabIndex={-1}
        type="button"
      >
        <span className="font-medium text-[13px] text-foreground-strong">Cite</span>
        <span className="text-muted-foreground">{CITE_KEYS}</span>
      </button>
    )
  );
}

export function Chip() {
  const released = useCiting((citing) => citing.released);

  return released && createPortal(<ChipAt released={released} />, document.body);
}
