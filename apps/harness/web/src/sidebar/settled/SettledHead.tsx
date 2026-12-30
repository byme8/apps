import { Button } from "@nobs/ui-kit-web/button";
import { ChevronLeftIcon } from "lucide-react";

import { intend, useSeen } from "../../link/store";
import { SearchBox } from "../search/SearchBox";

const BACK = "Back to the threads";

export function SettledHead() {
  const count = useSeen(({ finding }) => finding.settled);

  return (
    <div className="shrink-0 px-2 pb-2">
      <div className="flex h-8 items-center gap-1 pe-2.5">
        <Button
          aria-label={BACK}
          data-tip={BACK}
          onClick={() => intend({ kind: "showSettled", isShown: false })}
          size="icon-sm"
          variant="ghost-muted"
        >
          <ChevronLeftIcon />
        </Button>
        <h2 className="min-w-0 flex-1 truncate font-medium text-sm">Settled</h2>
        {count > 0 && <span className="text-muted-foreground text-small">{count}</span>}
      </div>
      <div className="flex pt-1">
        <SearchBox />
      </div>
    </div>
  );
}
