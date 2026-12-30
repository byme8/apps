import { ChevronRightIcon } from "lucide-react";
import { type ReactNode, useId, useLayoutEffect, useRef } from "react";

import { cn } from "../cn";
import { usePress } from "./press";

const LIVE_EDGE_PX = 4;

const TOGGLE = [
  "group/line flex min-h-6 min-w-0 cursor-pointer items-center gap-1.5 rounded-md text-sm",
  "leading-relaxed outline-none focus-visible:ring-2 focus-visible:ring-inset",
  "focus-visible:ring-ring",
].join(" ");

const LABEL = "min-w-0 flex-1 truncate text-muted-foreground [&_*]:whitespace-nowrap";
const CHEVRON = "size-3 shrink-0 text-muted-foreground opacity-70 transition-transform";

const HIDDEN = [
  "opacity-0 transition-opacity group-hover/line:opacity-100",
  "group-focus-visible/line:opacity-100",
].join(" ");

type LogRowProps = {
  className?: string;
  icon: ReactNode;
  label: ReactNode;
  name: string;
  trailing?: ReactNode;
  isOpen?: boolean | undefined;
  onPress: () => void;
  children?: ReactNode;
};

export function LogRow({ icon, label, name, trailing, isOpen, ...rest }: LogRowProps) {
  const press = usePress(rest.onPress);
  const details = useId();
  const canOpen = isOpen !== undefined;

  return (
    <div className="min-w-0 px-0.5 py-0.5">
      <div
        aria-controls={isOpen ? details : undefined}
        aria-expanded={isOpen}
        aria-label={name}
        className={cn(TOGGLE, rest.className)}
        data-slot="log-row"
        role="button"
        tabIndex={0}
        {...press}
      >
        <span className="flex size-6 shrink-0 items-center justify-center">{icon}</span>
        <span className={LABEL}>{label}</span>
        {trailing}
        {canOpen && (
          <span className={cn("flex size-4 items-center justify-center", !isOpen && HIDDEN)}>
            <ChevronRightIcon aria-hidden className={cn(CHEVRON, isOpen && "rotate-90")} />
          </span>
        )}
      </div>
      {isOpen && rest.children && <div id={details}>{rest.children}</div>}
    </div>
  );
}

type DetailsProps = { children: ReactNode; label: string; className?: string };

export function LogDetails({ children, label, className }: DetailsProps) {
  const scroller = useRef<HTMLDivElement>(null);
  const isAtEdge = useRef(true);
  const height = useRef(0);

  useLayoutEffect(() => {
    const now = scroller.current;

    if (now && height.current > 0 && now.scrollHeight > height.current && isAtEdge.current) {
      now.scrollTop = now.scrollHeight;
    }

    height.current = now?.scrollHeight ?? 0;
  });

  return (
    <div
      aria-label={label}
      className={cn("max-h-80 overflow-auto overscroll-contain", className)}
      data-slot="log-details"
      onScroll={({ currentTarget: { scrollHeight, scrollTop, clientHeight } }) => {
        isAtEdge.current = scrollHeight - scrollTop - clientHeight <= LIVE_EDGE_PX;
      }}
      ref={scroller}
      role="region"
    >
      {children}
    </div>
  );
}
