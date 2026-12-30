import { Input } from "@nobs/ui-kit-web/input";
import { XIcon } from "lucide-react";
import { useRef } from "react";

import type { PlannedStep, StepProgress } from "../../link/types";
import { fill } from "../acts";
import { Press } from "../Reason";
import { type Segment, Segments } from "./Segments";
import { NEXT_STEP } from "./starts";

const STATES: Segment<StepProgress>[] = [
  ["pending", "To do"],
  ["inProgress", "Doing"],
  ["completed", "Done"],
];

type StepProps = {
  at: number;
  onChange: (change: Partial<PlannedStep>) => void;
  onRemove: () => void;
  step: PlannedStep;
};

function Step({ at, onChange, onRemove, step: { text, progress } }: StepProps) {
  return (
    <div className="flex scroll-my-2 items-center gap-1.5" data-field="">
      <Input
        aria-label={`Step ${at + 1}`}
        className="min-w-0 flex-1"
        onValueChange={(now) => onChange({ text: now })}
        value={text}
      />
      <Segments
        label={`Progress of step ${at + 1}`}
        onPick={(now) => onChange({ progress: now })}
        segments={STATES}
        value={progress}
      />
      <Press
        about="Remove step"
        aria-label={`Remove step ${at + 1}`}
        className="w-7"
        onPress={onRemove}
        size="icon-sm"
        variant="ghost-muted"
      >
        <XIcon aria-hidden />
      </Press>
    </div>
  );
}

export function PlanForm({ steps }: { steps: PlannedStep[] }) {
  const add = useRef<HTMLButtonElement>(null);

  const remove = (at: number): void => {
    add.current?.focus({ preventScroll: true });
    fill({ steps: steps.toSpliced(at, 1) });
  };

  return (
    <>
      {steps.map((step, at) => (
        <Step
          at={at}
          key={at}
          onChange={(change) => fill({ steps: steps.with(at, { ...step, ...change }) })}
          onRemove={() => remove(at)}
          step={step}
        />
      ))}
      <Press
        className="-ml-2.5"
        onPress={() => fill({ steps: [...steps, NEXT_STEP] })}
        ref={add}
        variant="ghost-muted"
      >
        Add a step
      </Press>
    </>
  );
}
