import { CheckIcon, ChevronRightIcon, CircleIcon, type LucideIcon } from "lucide-react";

import type { Step, StepProgress } from "../link/types";

type Look = { Icon: LucideIcon; mark: string; state: string; text: string };

const LOOKS: Record<StepProgress, Look> = {
  pending: {
    Icon: CircleIcon,
    mark: "text-muted-foreground",
    state: "not started",
    text: "text-foreground",
  },
  inProgress: {
    Icon: ChevronRightIcon,
    mark: "text-accent-brand",
    state: "in progress",
    text: "text-foreground-strong",
  },
  completed: {
    Icon: CheckIcon,
    mark: "text-success",
    state: "done",
    text: "text-muted-foreground",
  },
};

function StepRow({ step: { text, progress } }: { step: Step }) {
  const { Icon, mark, state, text: color } = LOOKS[progress];

  return (
    <li aria-label={`${text}, ${state}`} className="flex gap-2 text-body">
      <span className="flex h-(--text-line-body) w-4 shrink-0 items-center justify-center">
        <Icon aria-hidden className={`size-3.5 ${mark}`} />
      </span>
      <span className={`readable min-w-0 flex-1 wrap-anywhere ${color}`}>{text}</span>
    </li>
  );
}

export function Plan({ steps }: { steps: Step[] }) {
  const done = steps.filter(({ progress }) => progress === "completed").length;

  return (
    <section
      aria-label="Plan"
      className="flex flex-col gap-1.5 rounded-card border border-border bg-popover px-4 py-3"
    >
      <h3 className="flex items-center gap-2">
        <span className="font-medium text-foreground-strong text-sm">Plan</span>
        <span className="text-muted-foreground text-small">
          {done} of {steps.length} done
        </span>
      </h3>
      <ul className="flex flex-col gap-1.5">
        {steps.map((step, at) => (
          <StepRow key={at} step={step} />
        ))}
      </ul>
    </section>
  );
}
