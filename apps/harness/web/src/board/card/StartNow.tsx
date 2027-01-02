import { Button } from "@nobs/ui-kit-web/button";

import { start } from "../acts";
import { SMALL_BUTTON } from "./looks";
import { once } from "./once";

type StartProps = { thread: number; title: string; tabIndex: number };

export function StartNow({ thread, title, tabIndex }: StartProps) {
  return (
    <Button
      aria-label={`Start now: ${title}`}
      className={SMALL_BUTTON}
      onClick={once(() => start(thread))}
      tabIndex={tabIndex}
    >
      Start now
    </Button>
  );
}
