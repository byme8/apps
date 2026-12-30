import { Button } from "@nobs/ui-kit-web/button";
import { cn } from "@nobs/ui-kit-web/cn";
import { AppWindowIcon } from "lucide-react";
import type { SyntheticEvent } from "react";

import { intendHere } from "../../link/store";

const CHIP = [
  "h-5.5 gap-1 rounded-md px-1.5 align-middle font-sans text-small select-none sm:h-5.5",
  "before:rounded-[calc(var(--radius-md)-1px)] sm:text-small",
].join(" ");

function keepFromRow(event: SyntheticEvent): void {
  event.stopPropagation();
}

export function OpenPage({ path, className }: { path: string; className?: string }) {
  const name = path.split("/").at(-1) ?? path;

  return (
    <Button
      aria-label={`Open page ${name}`}
      className={cn(CHIP, className)}
      data-tip={path}
      onClick={(event) => {
        event.stopPropagation();
        intendHere((thread) => ({ kind: "openFile", thread, path }));
      }}
      onKeyDown={keepFromRow}
      onPointerDown={keepFromRow}
    >
      <AppWindowIcon aria-hidden className="size-3" />
      Open page
    </Button>
  );
}
