import { cn } from "@nobs/ui-kit-web/cn";
import { useState } from "react";

import { smallOf } from "../../composer/images/small";
import { enlarge } from "./Enlarged";

const GONE = [
  "rounded-[var(--radius-button)] border border-border px-3 py-1.5 text-muted-foreground",
  "text-small",
].join(" ");

const FRAME = [
  "block max-w-full cursor-zoom-in overflow-hidden rounded-[var(--radius-button)] outline-none",
  "focus-visible:ring-2 focus-visible:ring-ring",
].join(" ");

type PictureProps = { address: string; name: string; className?: string };

export function Picture({ address, name, className }: PictureProps) {
  const [isGone, setGone] = useState(false);

  if (isGone) {
    return <span className={GONE}>Picture is gone</span>;
  }

  return (
    <button
      aria-haspopup="dialog"
      aria-label={`Enlarge ${name}`}
      className={FRAME}
      onClick={({ currentTarget }) => enlarge({ address, name, from: currentTarget })}
      type="button"
    >
      <img
        alt={name}
        className={cn("block max-w-full", className)}
        draggable={false}
        onError={() => setGone(true)}
        src={smallOf(address)}
      />
    </button>
  );
}
