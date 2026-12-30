import { cn } from "@nobs/ui-kit-web/cn";
import { FoldVerticalIcon, GitForkIcon } from "lucide-react";

const RULE = "h-px min-w-6 flex-1 bg-border";
const LABEL = "flex min-w-0 items-center gap-1.5";
const ICONS = { fork: GitForkIcon, compaction: FoldVerticalIcon };

const PRESSED = [
  "-mx-1.5 cursor-pointer rounded-md px-1.5 py-0.5 text-left outline-none hover:bg-accent",
  "hover:text-foreground focus-visible:ring-2 focus-visible:ring-inset focus-visible:ring-ring",
].join(" ");

type Opens = { isOpen: boolean; tip: string; onPress: () => void };
type DividerProps = { of: keyof typeof ICONS; text: string; opens?: Opens | undefined };

export function Divider({ of, text, opens }: DividerProps) {
  const Icon = ICONS[of];

  const label = (
    <>
      <Icon aria-hidden className="size-3.5 shrink-0" />
      <span className="readable min-w-0 wrap-anywhere">{text}</span>
    </>
  );

  return (
    <div className="flex items-center gap-3 text-muted-foreground text-small" data-divider={of}>
      <span aria-hidden className={RULE} />
      {opens ? (
        <button
          aria-expanded={opens.isOpen}
          className={cn(LABEL, PRESSED, opens.isOpen && "bg-accent text-foreground")}
          data-tip={opens.tip}
          onClick={opens.onPress}
          type="button"
        >
          {label}
        </button>
      ) : (
        <span className={LABEL}>{label}</span>
      )}
      <span aria-hidden className={RULE} />
    </div>
  );
}
