import { Button } from "@nobs/ui-kit-web/button";

import { startThread } from "./keys";
import { NEW_THREAD_TIP } from "./words";

const AREA = "flex min-h-0 flex-1 items-center justify-center p-4";

export function Empty({ isListed }: { isListed: boolean }) {
  return (
    <div className={AREA}>
      <Button
        data-home=""
        data-tip={NEW_THREAD_TIP}
        disabled={!isListed}
        onClick={() => startThread(null)}
        variant="default"
      >
        New thread
      </Button>
    </div>
  );
}

export function UnknownAgent({ agent }: { agent: string }) {
  return (
    <div className={`${AREA} outline-none`} data-home="" tabIndex={-1}>
      <p className="readable text-center text-muted-foreground">
        This version of Harness does not know the agent {agent}.
      </p>
    </div>
  );
}
