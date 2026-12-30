import { Checkbox } from "@nobs/ui-kit-web/checkbox";
import { cn } from "@nobs/ui-kit-web/cn";
import { useRef } from "react";

import type { AskedQuestion } from "../../link/types";
import { fill } from "../acts";
import { Press } from "../Reason";
import { Field } from "./Field";
import { NEXT_QUESTION } from "./starts";

type PartProps = {
  isFirst: boolean;
  onChange: (change: Partial<AskedQuestion>) => void;
  onRemove: (() => void) | null;
  question: AskedQuestion;
};

function Part({ isFirst, onChange, onRemove, question }: PartProps) {
  const { header, text, choices, isMultiple } = question;

  return (
    <div className={cn("space-y-2.5", !isFirst && "border-border/60 border-t pt-2.5")}>
      <Field isLong label="Question" onText={(now) => onChange({ text: now })} text={text} />
      <Field
        isLong
        label="Choices, one on each line"
        onText={(now) => onChange({ choices: now })}
        text={choices}
      />
      <Field label="Short name" onText={(now) => onChange({ header: now })} text={header} />
      <div className="flex min-h-7 flex-wrap items-center justify-between gap-2">
        <label className="flex cursor-pointer items-center gap-2 text-sm">
          <Checkbox checked={isMultiple} onCheckedChange={(now) => onChange({ isMultiple: now })} />
          Several may be picked
        </label>
        {onRemove && (
          <Press onPress={onRemove} variant="ghost-muted">
            Remove question
          </Press>
        )}
      </div>
    </div>
  );
}

export function QuestionForm({ questions }: { questions: AskedQuestion[] }) {
  const add = useRef<HTMLButtonElement>(null);

  const remove = (at: number): void => {
    add.current?.focus({ preventScroll: true });
    fill({ questions: questions.toSpliced(at, 1) });
  };

  return (
    <>
      {questions.map((question, at) => (
        <Part
          isFirst={at === 0}
          key={at}
          onChange={(change) => fill({ questions: questions.with(at, { ...question, ...change }) })}
          onRemove={questions.length > 1 ? () => remove(at) : null}
          question={question}
        />
      ))}
      <Press
        className="-ml-2.5"
        onPress={() => fill({ questions: [...questions, NEXT_QUESTION] })}
        ref={add}
        variant="ghost-muted"
      >
        Add a question
      </Press>
    </>
  );
}
