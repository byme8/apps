import { hasPopup } from "@nobs/ui-kit-web/place";
import { type Moved, useZoom, type Zoom } from "@nobs/ui-kit-web/zoom";
import { followZoomKeys, type Point, type ZoomStep } from "@nobs/ui-kit-web/zoom-gestures";
import { useEffect, useEffectEvent } from "react";

export type PageZoom = Zoom & {
  pinchInPage: (factor: number, at: Point) => void;
  slide: (distance: number) => void;
};

const SHOWN_PAGE = "iframe:not([inert])";

function isInShell(): boolean {
  return document.activeElement?.closest("[data-shell]") != null;
}

export function usePageZoom(): PageZoom {
  const zoom = useZoom(({ content: moved, from, to, y }: Moved) => {
    const page = moved.querySelector<HTMLIFrameElement>(SHOWN_PAGE);
    const slide = y / from - y / to;

    page?.contentWindow?.postMessage({ harness: { slide } }, "*");
  });

  const { scroller, content, level, pinch, step } = zoom;

  const press = useEffectEvent((to: ZoomStep): void => {
    if (!hasPopup() && !isInShell()) {
      step(to);
    }
  });

  useEffect(() => followZoomKeys(document, (to) => press(to)), []);

  return {
    ...zoom,
    slide: (distance) => scroller.current?.scrollBy({ left: distance, behavior: "instant" }),
    pinchInPage: (factor, { x, y }) => {
      const place = content.current?.getBoundingClientRect();

      if (place) {
        pinch(factor, { x: place.left + x * level, y: place.top + y * level });
      }
    },
  };
}
