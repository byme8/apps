import { type RefObject, useEffect, useLayoutEffect, useRef } from "react";

import { type Further, useFurther } from "../link/further";
import type { ConsoleState } from "../link/types";
import { bringIn, partOf, saveLostFocus } from "./places";

type Wanted = "end" | "running" | null;

const NEARLY = 1;

function isAtEnd(page: HTMLElement | null): boolean {
  if (!page || page.scrollTop === 0) {
    return false;
  }

  return page.scrollTop + page.clientHeight >= page.scrollHeight - NEARLY;
}

function openIn({ tools, requests }: ConsoleState): number {
  return tools.length + requests.length;
}

function runsMore({ state: now }: Further["console"], { state: was }: Further["console"]) {
  return !!now && !!was && !now.isPlaying && openIn(now) > openIn(was);
}

export function useFollowing(): RefObject<HTMLDivElement | null> {
  const page = useRef<HTMLDivElement>(null);
  const wanted = useRef<Wanted>(null);
  const seen = useFurther((further) => further.console);

  useEffect(() => {
    return useFurther.subscribe(({ console: now }, { console: was }) => {
      if (now.state?.thread !== was.state?.thread) {
        wanted.current = null;
      } else if (now.log !== was.log && isAtEnd(page.current)) {
        wanted.current = "end";
      } else if (runsMore(now, was) && wanted.current === null) {
        wanted.current = "running";
      }
    });
  }, []);

  useLayoutEffect(() => {
    if (wanted.current === "end") {
      page.current?.scrollTo({ top: page.current.scrollHeight });
    } else if (wanted.current === "running") {
      bringIn(partOf("running"));
    }

    wanted.current = null;
    saveLostFocus();
  }, [seen]);

  return page;
}
