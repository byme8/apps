import { cn } from "@nobs/ui-kit-web/cn";
import { type RefObject, useEffect, useLayoutEffect, useRef, useState } from "react";

import { keepStill } from "../conversation/still";
import { type Shade, useShade } from "./appearance";
import { type Shown, useSaid } from "./hear";
import { Missing } from "./Missing";
import { firstAddress, themeOf } from "./theme";

const IN_REPLY = "-mx-0.5 block w-[calc(100%+4px)] border-0";
const LARGE = "absolute inset-0 size-full border-0 bg-background";
const LARGE_NOTE = "absolute inset-0 bg-background p-5";

type Held = RefObject<HTMLIFrameElement | null>;

type FrameProps = {
  address: string;
  title: string;
  height?: number;
  isNext?: boolean;
  frame: Held;
  onLoad?: () => void;
  onSaid: (said: Shown) => void;
  onLeave: () => void;
  onTaken?: (() => void) | undefined;
};

function useStillness(frame: Held, isStill: boolean): void {
  useLayoutEffect(() => {
    if (frame.current && isStill) {
      keepStill(frame.current);
    }
  }, [frame, isStill]);
}

function useTheme(frame: Held, shade: Shade): void {
  useEffect(() => {
    frame.current?.contentWindow?.postMessage({ harness: themeOf(shade) }, "*");
  }, [frame, shade]);
}

export function Frame({ address, title, height, isNext = false, frame, ...on }: FrameProps) {
  const isLarge = height === undefined;
  const shade = useShade();
  const loads = useRef(0);
  const [source] = useState(() => firstAddress(address, shade, isLarge));
  const [hasLeft, setHasLeft] = useState(false);

  useSaid(frame, on);

  useStillness(frame, !isLarge);
  useTheme(frame, shade);

  if (hasLeft) {
    const note = <Missing>{title} tried to open another page and was closed.</Missing>;

    return isLarge ? <div className={LARGE_NOTE}>{note}</div> : note;
  }

  return (
    <iframe
      aria-hidden={isNext || undefined}
      className={cn(isLarge ? LARGE : IN_REPLY)}
      inert={isNext}
      onLoad={() => {
        loads.current += 1;
        setHasLeft(loads.current > 1);
        on.onLoad?.();
      }}
      ref={frame}
      sandbox="allow-scripts allow-forms"
      src={source}
      style={{ height, colorScheme: shade }}
      title={title}
    />
  );
}
