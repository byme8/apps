import { CircleQuestionMarkIcon, ShieldIcon } from "lucide-react";

import { useRequests, useSeen } from "../link/store";
import { keepFocus } from "../requests/focus";
import { asksQuestions } from "../requests/shown";
import { reveal, useIsShort, usePlace } from "../requests/view";

const LINE = "column shrink-0 px-4 pb-3 text-small";

const LINK = [
  "flex max-w-full cursor-pointer items-center gap-1.5 rounded-[var(--radius-mark)] text-start",
  "outline-none hover:bg-accent",
  "focus-visible:outline-solid focus-visible:outline-2 focus-visible:outline-ring",
].join(" ");

function Waiting({ status }: { status: string }) {
  const isQuestion = useRequests().every(asksQuestions);
  const Icon = isQuestion ? CircleQuestionMarkIcon : ShieldIcon;

  return (
    <button
      className={`${LINK} ${isQuestion ? "text-[var(--asking)]" : "text-[var(--warning)]"}`}
      onClick={reveal}
      onMouseDown={keepFocus}
      tabIndex={0}
      type="button"
    >
      <Icon aria-hidden className="size-3.5 shrink-0" />
      <span className="truncate">{status}</span>
    </button>
  );
}

export function Status({ status, hasRequests }: { status: string | null; hasRequests: boolean }) {
  const unseen = useSeen(({ order, standing, large }) =>
    order.length === 0 || large ? standing.activity : null,
  );

  const said = status ?? unseen;
  const isUnfolded = usePlace()?.isFolded === false;
  const isTight = useIsShort() && isUnfolded;

  if (said === null || isTight) {
    return <div className="shrink-0 pb-3" />;
  }

  return (
    <div className={`${LINE} pt-1.5 text-muted-foreground`}>
      {hasRequests ? <Waiting status={said} /> : <p className="readable truncate">{said}</p>}
    </div>
  );
}
