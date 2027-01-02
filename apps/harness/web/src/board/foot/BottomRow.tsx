import { useSeen } from "../../link/store";
import { showMain } from "../acts";
import { saidBy } from "./said";

const ROW = [
  "flex h-9 w-full shrink-0 cursor-pointer items-center gap-2 border-border border-t px-4",
  "text-left text-small outline-none hover:bg-accent",
  "focus-visible:ring-2 focus-visible:ring-ring focus-visible:ring-inset",
].join(" ");

export function BottomRow() {
  const leading = useSeen((seen) => seen.leading);
  const { state, line, isTrouble } = leading ? saidBy(leading) : {};

  if (!state && !line) {
    return null;
  }

  return (
    <button className={ROW} data-testid="bottom-row" onClick={showMain} type="button">
      <span className="shrink-0 font-medium">Main agent</span>
      {state && (
        <span className={isTrouble ? "shrink-0 text-destructive-foreground" : "shrink-0"}>
          {state}
        </span>
      )}
      <span className="min-w-0 truncate text-muted-foreground">{line}</span>
    </button>
  );
}
