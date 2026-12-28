import { LoaderIcon } from "lucide-react";

import { useSeen } from "../link/store";
import { spaceAboveLine } from "./spacing";

const LINE = "flex min-h-6 items-center gap-1.5 px-1 py-0.5 text-muted-foreground text-small";
const SPINNER = "size-3.5 shrink-0 animate-spin motion-reduce:animate-none";

export function ActivityLine() {
  const isOwn = useSeen(({ scope }) => scope?.subAgent === null);
  const isEmpty = useSeen(({ order }) => order.length === 0);
  const { preparing, activity } = useSeen(({ standing }) => standing);
  const paddingTop = useSeen(({ order, rows }) => spaceAboveLine(rows.get(order.at(-1) ?? -1)));
  const said = preparing ?? (isEmpty ? null : activity);

  if (!isOwn || !said) {
    return null;
  }

  return (
    <div className="column" style={{ paddingTop }}>
      <div className={LINE} role="status">
        <LoaderIcon aria-hidden className={SPINNER} />
        <span className="min-w-0">{said}</span>
      </div>
    </div>
  );
}
