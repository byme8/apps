import { Button } from "@nobs/ui-kit-web/button";
import { cn } from "@nobs/ui-kit-web/cn";

import { showBoard } from "../board/acts";
import { useSeen } from "../link/store";
import type { Head } from "../link/types";
import { Title } from "./Title";

const SHORT_NAME = 6;
const AREA = "flex min-w-0 flex-1 items-center";

function FolderName({ name }: { name: string }) {
  const gives = [...name].length > SHORT_NAME ? "min-w-12 shrink-[1000]" : "shrink-0";

  return (
    <span
      aria-label={`Folder: ${name}`}
      className={cn("truncate text-muted-foreground text-sm", gives)}
      role="img"
    >
      {name}
    </span>
  );
}

function ToBoard() {
  return (
    <Button
      className="-ms-1.5 px-1.5 font-normal"
      data-tip="Back to the board (Escape)"
      data-tip-side="bottom"
      onClick={showBoard}
      variant="ghost-muted"
    >
      Board
    </Button>
  );
}

export function Place({ head }: { head: Head | null }) {
  const { isOn, main } = useSeen((seen) => seen.apparatus);
  const isListed = useSeen((seen) => seen.isListed);
  const isMain = isOn && isListed && (head === null || head.thread === main);

  if (isMain) {
    return (
      <div className={AREA}>
        <h1 className="truncate font-medium text-sm">Main agent</h1>
      </div>
    );
  }

  return (
    <div className={AREA}>
      {head && (
        <>
          {isOn ? <ToBoard /> : <FolderName name={head.folder} />}
          <span
            aria-hidden
            className={cn(
              "mr-0.5 shrink-0 text-muted-foreground/60 text-sm",
              isOn ? "ml-0.5" : "ml-2",
            )}
          >
            /
          </span>
          <Title head={head} key={head.thread} />
        </>
      )}
    </div>
  );
}
