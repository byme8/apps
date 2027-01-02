import { Button } from "@nobs/ui-kit-web/button";

import { useSeen } from "../../link/store";
import { go, look } from "../acts";
import { once } from "./once";
import { SMALL_BUTTON } from "./looks";

type GoProps = { thread: number; title: string; tabIndex: number };

export function Go({ thread, title, tabIndex }: GoProps) {
  const tip = useSeen(({ boardGoing }) => {
    return boardGoing.tip?.thread === thread ? boardGoing.tip.text : undefined;
  });

  return (
    <Button
      aria-description={tip}
      aria-label={`Go: ${title}`}
      className={SMALL_BUTTON}
      data-go={thread}
      data-tip={tip}
      onClick={once(() => go(thread, false))}
      onFocus={() => look(thread)}
      onPointerEnter={() => look(thread)}
      tabIndex={tabIndex}
      variant="default"
    >
      Go
    </Button>
  );
}
