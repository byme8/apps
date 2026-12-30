import { cn } from "@nobs/ui-kit-web/cn";
import { ChevronRightIcon } from "lucide-react";
import { type ReactNode, useId } from "react";

const LINE = [
  "my-0.5 flex min-h-6 min-w-0 max-w-full cursor-pointer items-center gap-1.5 rounded-md px-1",
  "text-left text-muted-foreground text-small outline-none focus-visible:ring-2",
  "focus-visible:ring-inset focus-visible:ring-ring",
].join(" ");

type LineProps = { line: string; isOpen: boolean; onToggle: () => void; children: ReactNode };

export function Line({ line, isOpen, onToggle, children }: LineProps) {
  const opened = useId();

  return (
    <div className="min-w-0">
      <button
        aria-controls={isOpen ? opened : undefined}
        aria-expanded={isOpen}
        className={LINE}
        onClick={onToggle}
        type="button"
      >
        <span className="min-w-0 wrap-anywhere">{line}</span>
        <ChevronRightIcon
          aria-hidden
          className={cn("size-3 shrink-0 transition-transform", isOpen && "rotate-90")}
        />
      </button>
      {isOpen && (
        <div className="flex min-w-0 flex-col gap-2 px-1 pt-2 pb-4" id={opened}>
          {children}
        </div>
      )}
    </div>
  );
}
