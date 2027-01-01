import type { LegendListRef } from "@legendapp/list/react";
import { useEffect, useLayoutEffect, useRef } from "react";
import { create } from "zustand";

import { keyOf } from "../link/scope";
import { beforeIntent, useSeen } from "../link/store";
import type { Intent, Scope } from "../link/types";
import { hasPlace, keepPlace } from "./places";

const FOLLOWED: Intent["kind"][] = ["send", "answer", "reply"];
const HANDLING = ["wheel", "touchmove", "pointerdown", "keydown"] as const;
const LOOK_AGAIN_MS = 100;
const LOOKS = 10;
const HANDLED_MS = 500;
const FRAMES = 5;

const usePaused = create<{ at: string | undefined }>()(() => ({ at: undefined }));

let list: LegendListRef | null = null;
let top = 0;
let looking: ReturnType<typeof setTimeout> | undefined;
let handledAt = -HANDLED_MS;

function place(): string | undefined {
  const { scope } = useSeen.getState();

  return scope ? keyOf(scope) : undefined;
}

function isPaused(): boolean {
  return usePaused.getState().at === place();
}

export function holdList(held: LegendListRef | null): void {
  list = held;
}

export function stay(): void {
  usePaused.setState({ at: place() });
}

export function follow(): void {
  usePaused.setState({ at: undefined });
  void list?.scrollToEnd({ animated: false });
}

function scrollOn(view: HTMLElement, by: number, frames = FRAMES): void {
  const wanted = view.scrollTop + by;

  view.scrollTop = wanted;

  const missing = wanted - view.scrollTop;

  if (missing >= 1 && frames > 0) {
    requestAnimationFrame(() => {
      if (isPaused()) {
        scrollOn(view, missing, frames - 1);
      }
    });
  }
}

export function pushedDown(row: Element, by: number): void {
  const view = list?.getScrollableNode();
  const isInView = view && row.getBoundingClientRect().bottom > view.getBoundingClientRect().top;

  if (isInView && isPaused()) {
    scrollOn(view, by);
  }
}

export function scrolled(): void {
  const { scroll = 0, isAtEnd = false } = list?.getState() ?? {};

  if (isAtEnd && scroll > top) {
    usePaused.setState({ at: undefined });
  }

  top = scroll;
}

function handled({ target }: Event): void {
  if (target instanceof Node && list?.getScrollableNode()?.contains(target)) {
    handledAt = performance.now();
  }
}

function risesInside(target: Element, view: Element): boolean {
  for (let one: Element | null = target; one && one !== view; one = one.parentElement) {
    if (one.scrollTop > 0) {
      return true;
    }
  }

  return false;
}

function raised({ target, deltaY, ctrlKey }: WheelEvent): void {
  const view = list?.getScrollableNode();

  if (deltaY >= 0 || ctrlKey || !view || !(target instanceof Element) || !view.contains(target)) {
    return;
  }

  if (view.scrollTop > 0 && !risesInside(target, view)) {
    stay();
  }
}

function reachEnd(looks = LOOKS): void {
  clearTimeout(looking);

  looking = setTimeout(() => {
    if (looks === 0 || isPaused() || performance.now() - handledAt < HANDLED_MS) {
      return;
    }

    if (list?.getState().isAtEnd === false) {
      void list.scrollToEnd({ animated: false });
    }

    reachEnd(looks - 1);
  }, LOOK_AGAIN_MS);
}

export function leave(scope: Scope): void {
  clearTimeout(looking);
  keepPlace(scope, list, usePaused.getState().at === keyOf(scope));
  top = Number.MAX_VALUE;
}

export function arrive(scope: Scope): void {
  if (hasPlace(scope)) {
    stay();
  }
}

export function useIsFollowing(): boolean {
  const here = useSeen(({ scope }) => (scope ? keyOf(scope) : undefined));
  const at = usePaused((paused) => paused.at);

  return at === undefined || at !== here;
}

function followsEnd(): boolean {
  return list?.getState().isFollowingEnd ?? false;
}

export function useEndKept(shown: readonly number[]): void {
  const wasFollowed = useRef(false);

  useLayoutEffect(() => {
    if (wasFollowed.current && !isPaused()) {
      if (!followsEnd()) {
        void list?.scrollToEnd({ animated: false });
      }

      reachEnd();
    }

    return () => {
      wasFollowed.current = followsEnd();
    };
  }, [shown]);
}

export function useFollowing(): void {
  useEffect(() => {
    HANDLING.forEach((kind) => document.addEventListener(kind, handled, true));
    document.addEventListener("wheel", raised, true);

    return () => {
      HANDLING.forEach((kind) => document.removeEventListener(kind, handled, true));
      document.removeEventListener("wheel", raised, true);
    };
  }, []);

  useEffect(
    () =>
      beforeIntent(({ kind }) => {
        if (FOLLOWED.includes(kind)) {
          follow();
        }
      }),
    [],
  );
}
