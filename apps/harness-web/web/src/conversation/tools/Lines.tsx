import { ChevronRightIcon } from "lucide-react";
import {
  type KeyboardEvent,
  type PointerEvent,
  type ReactNode,
  useId,
  useLayoutEffect,
  useRef,
} from "react";

import { cn } from "../../ui/cn";

const LIVE_EDGE_PX = 4;
const DRAG_PX = 4;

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

export type LineProps = {
  icon: ReactNode;
  label: ReactNode;
  name: string;
  trailing?: ReactNode;
  isOpen?: boolean | undefined;
  onPress: () => void;
  children?: ReactNode;
};

function usePress(onPress: () => void) {
  const from = useRef({ x: 0, y: 0 });

  return {
    onPointerDown: ({ clientX, clientY }: PointerEvent) => {
      from.current = { x: clientX, y: clientY };
    },
    onClick: ({ clientX, clientY, detail }: React.MouseEvent) => {
      const { x, y } = from.current;
      const isDrag = detail > 0 && Math.hypot(clientX - x, clientY - y) > DRAG_PX;

      if (!isDrag || getSelection()?.type !== "Range") {
        onPress();
      }
    },
    onKeyDown: (event: KeyboardEvent) => {
      if (event.key === "Enter" || event.key === " ") {
        event.preventDefault();
        onPress();
      }
    },
  };
}

export function WorkLogRow({ icon, label, name, trailing, isOpen, ...rest }: LineProps) {
  const press = usePress(rest.onPress);
  const details = useId();
  const canOpen = isOpen !== undefined;

  return (
    <div className="min-w-0 px-0.5 py-0.5">
      <div
        aria-controls={isOpen ? details : undefined}
        aria-expanded={isOpen}
        aria-label={name}
        className={TOGGLE}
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

export function WorkLogDetails({ children, label, className }: DetailsProps) {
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
      className={cn("readable max-h-80 overflow-auto overscroll-contain", className)}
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
