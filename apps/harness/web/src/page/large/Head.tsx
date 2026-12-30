import { Button } from "@nobs/ui-kit-web/button";
import { ArrowLeftIcon, RotateCwIcon } from "lucide-react";

import { intend } from "../../link/store";
import type { Large } from "../../link/types";
import { OpenOutside } from "./OpenOutside";

const ROW = "flex h-10 shrink-0 items-center gap-1 border-b border-border/60 px-2";

export function Head({ large, onClose }: { large: Large; onClose: () => void }) {
  const { number, title, path, view } = large;
  const isSite = view.kind === "site";
  const name = isSite ? view.url : title;

  return (
    <header className={ROW}>
      <Button data-back onClick={onClose} variant="ghost">
        <ArrowLeftIcon aria-hidden />
        Back to conversation
      </Button>
      <h2
        className="readable min-w-0 flex-1 truncate px-2 text-center text-muted-foreground"
        data-tip={path ?? undefined}
      >
        {name}
      </h2>
      <Button
        aria-label="Reload"
        data-tip="Reload"
        disabled={view.kind === "waiting"}
        onClick={() => intend({ kind: "reloadLarge", number })}
        size="icon-sm"
        variant="ghost"
      >
        <RotateCwIcon />
      </Button>
      {isSite && <OpenOutside number={number} variant="ghost" />}
    </header>
  );
}
