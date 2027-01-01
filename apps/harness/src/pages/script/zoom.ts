import {
  followPinch,
  followZoomKeys,
} from "../../../../../packages/ui-kit-web/src/zoom/gestures";
import { tell } from "./tell";

export function followZoom(): void {
  followPinch(window, (factor, { x, y }) => tell({ kind: "pinched", factor, x, y }));
  followZoomKeys(window, (step) => tell({ kind: "zoomed", step }));
}

export function slideBy(distance: number): void {
  requestAnimationFrame(() => window.scrollBy({ top: distance, behavior: "instant" }));
}
