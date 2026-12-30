import { cn } from "@nobs/ui-kit-web/cn";
import { CircleQuestionMarkIcon, ShieldIcon } from "lucide-react";

import { useSeen } from "../link/store";
import type { RunFoot as Foot } from "../link/types";
import { backToThread } from "./showing";
import { footOf } from "./words";

const FOOT =
  "flex w-full shrink-0 border-border border-t px-5 py-2 text-muted-foreground text-small";

const LINK = [
  "flex min-w-0 cursor-pointer items-center gap-1.5 rounded-[var(--radius-mark)] text-start",
  "outline-none hover:bg-accent",
  "focus-visible:outline-solid focus-visible:outline-2 focus-visible:outline-ring",
].join(" ");

export function RunFoot({ foot }: { foot: Foot | null }) {
  const { agent, requests } = useSeen(({ standing }) => standing);
  const id = useSeen(({ scope }) => scope?.subAgent);
  const run = useSeen(({ details }) => details?.subAgents.find((one) => one.id === id));
  const { said, asks } = footOf(foot, { agent, run, requests });

  if (!asks) {
    return (
      <div className={FOOT}>
        <p className="readable min-w-0 truncate">{said}</p>
      </div>
    );
  }

  const Icon = asks === "question" ? CircleQuestionMarkIcon : ShieldIcon;
  const color = asks === "question" ? "text-[var(--asking)]" : "text-[var(--warning)]";

  return (
    <div className={FOOT}>
      <button
        className={cn(LINK, color)}
        onClick={() => backToThread(foot?.request ?? null)}
        type="button"
      >
        <Icon aria-hidden className="size-3.5 shrink-0" />
        <span className="truncate">{said}</span>
      </button>
    </div>
  );
}
