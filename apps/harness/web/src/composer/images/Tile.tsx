import { TriangleAlertIcon, XIcon } from "lucide-react";
import { type MouseEvent, useState } from "react";

import { intendHere } from "../../link/store";
import type { KeptImage } from "../../link/types";
import { focusFieldAfterKey, keepFocus } from "../../requests/focus";
import { forgetFailed } from "./add";
import { smallOf } from "./small";

const FRAME = [
  "relative flex h-16 shrink-0 items-center overflow-hidden rounded-[var(--radius-button)]",
  "border border-border bg-background",
].join(" ");

const REMOVE = [
  "absolute top-0.5 right-0.5 flex size-[26px] cursor-pointer items-center justify-center",
  "rounded-[var(--radius-button)] border border-white/20 bg-black/65 text-white outline-none",
  "focus-visible:ring-2 focus-visible:ring-ring",
].join(" ");

export function Adding() {
  return (
    <div className={`${FRAME} px-2 text-muted-foreground text-small`} role="status">
      Adding the image
    </div>
  );
}

export function Tile({ image, number }: { image: KeptImage; number: number }) {
  const [isBroken, setBroken] = useState(false);
  const { name, address } = image;

  const remove = (event: MouseEvent): void => {
    intendHere((thread) => ({ kind: "compose", thread, act: { kind: "removeImage", name } }));
    forgetFailed();
    focusFieldAfterKey(event);
  };

  return (
    <div aria-label={`Image ${number}`} className={`${FRAME} w-16 justify-center`} role="group">
      {isBroken ? (
        <TriangleAlertIcon aria-hidden className="size-3.5 text-destructive-foreground" />
      ) : (
        <img
          alt=""
          className="size-full object-cover"
          draggable={false}
          onError={() => setBroken(true)}
          src={smallOf(address)}
        />
      )}
      <button
        aria-label={`Remove image ${number}`}
        className={REMOVE}
        data-tip="Remove image"
        onClick={remove}
        onMouseDown={keepFocus}
        tabIndex={0}
        type="button"
      >
        <XIcon aria-hidden className="size-3.5" />
      </button>
    </div>
  );
}
