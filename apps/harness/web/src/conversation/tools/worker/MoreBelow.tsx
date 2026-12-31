import { ArrowDownIcon } from "lucide-react";
import { type MouseEvent, useEffect, useRef, useState } from "react";

import { keepFocus } from "../../../requests/focus";

const LINE_KEPT_PX = 16;

const BAR = [
  "absolute inset-x-0 bottom-0 flex cursor-pointer items-center justify-center gap-1.5 " +
    "border-border",
  "border-t bg-popover py-1 text-muted-foreground text-small outline-none hover:text-foreground",
  "focus-visible:ring-2 focus-visible:ring-inset focus-visible:ring-ring",
].join(" ");

function scrollerOf(element: Element | null): Element | null {
  let one = element?.parentElement ?? null;

  while (one && getComputedStyle(one).overflowY !== "auto") {
    one = one.parentElement;
  }

  return one;
}

export function MoreBelow() {
  const end = useRef<HTMLDivElement>(null);
  const [isMore, setMore] = useState(false);

  useEffect(() => {
    const watch = new IntersectionObserver(([seen]) => setMore(seen?.isIntersecting === false));

    if (end.current) {
      watch.observe(end.current);
    }

    return () => watch.disconnect();
  }, []);

  const goOn = ({ currentTarget }: MouseEvent<HTMLElement>): void => {
    const scroller = scrollerOf(end.current);
    const covered = currentTarget.offsetHeight + LINE_KEPT_PX;

    scroller?.scrollBy({ top: scroller.clientHeight - covered });
  };

  return (
    <>
      <div aria-hidden className="-mt-px h-px" ref={end} />
      {isMore && (
        <div className="sticky bottom-0 h-0">
          <button className={BAR} onClick={goOn} onMouseDown={keepFocus} type="button">
            <ArrowDownIcon aria-hidden className="size-3.5" />
            More below
          </button>
        </div>
      )}
    </>
  );
}
