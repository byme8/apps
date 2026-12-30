import { Button } from "@nobs/ui-kit-web/button";

import { Markdown } from "../conversation/text/Markdown";
import type { Theirs as Shown } from "../link/types";

const TEXT = [
  "markdown readable max-h-40 shrink-0 overflow-y-auto rounded-xl border border-border bg-card",
  "px-3 py-2 outline-none focus-visible:ring-2 focus-visible:ring-ring",
].join(" ");

type TheirsProps = { theirs: Shown; onChoose: (step: "useTheirs" | "keepMine") => void };

export function Theirs({ theirs: { line, text }, onChoose }: TheirsProps) {
  return (
    <div className="flex shrink-0 flex-col gap-2 text-sm">
      <p className="wrap-anywhere" role="status">
        {line}
      </p>
      {text !== "" && (
        <div aria-label="Their notes" className={TEXT} role="document" tabIndex={0}>
          <Markdown text={text} />
        </div>
      )}
      <div className="flex gap-2">
        <Button onClick={() => onChoose("useTheirs")}>Use theirs</Button>
        <Button onClick={() => onChoose("keepMine")}>Keep mine</Button>
      </div>
    </div>
  );
}
