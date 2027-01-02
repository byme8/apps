import { type KeyboardEvent, useEffect } from "react";

import { WithThreads } from "../conversation/text/ThreadLink";
import { withoutLinks } from "../conversation/text/threadNames";
import type { Question } from "../link/types";
import { isAnswerField, isTypedIn } from "./focus";
import { useSeen } from "../link/store";
import { digitOf, stepOf } from "./keys";
import { OptionRow } from "./OptionRow";
import { choose, useView } from "./view";

const CHOICE = "[data-choice]";
const TEXT = "readable whitespace-pre-wrap break-words pb-1.5 text-foreground/85 text-reading";

function pressDigit(event: globalThis.KeyboardEvent): void {
  const target = event.target instanceof Element ? event.target : null;
  const isAnswering = isAnswerField(target);
  const isHere = target === document.body || target?.closest("main") != null;
  const isUnder = useSeen.getState().newTask !== null;
  const isElsewhere = isUnder || !isHere || (isTypedIn(target) && !isAnswering);
  const digit = isElsewhere ? undefined : digitOf(event, isAnswering);

  if (digit === undefined || event.defaultPrevented) {
    return;
  }

  event.preventDefault();

  if (!event.repeat) {
    choose(digit - 1, true);
  }
}

function step(event: KeyboardEvent<HTMLElement>, picks: boolean): void {
  const by = stepOf(event.key);
  const { altKey, ctrlKey, metaKey } = event;

  if (event.key === "Enter") {
    event.preventDefault();
  }

  if (by === undefined || altKey || ctrlKey || metaKey) {
    return;
  }

  const choices = [...event.currentTarget.querySelectorAll<HTMLElement>(CHOICE)];
  const at = choices.findIndex((choice) => choice === document.activeElement);
  const to = (at + by + choices.length) % choices.length;

  event.preventDefault();

  if (at >= 0 && to !== at) {
    choices[to]?.focus();

    if (picks) {
      choose(to, false);
    }
  }
}

function followDigits(): () => void {
  document.addEventListener("keydown", pressDigit);

  return () => {
    document.removeEventListener("keydown", pressDigit);
  };
}

export function Questions({ question }: { question: Question | undefined }) {
  const isAnswering = useView((view) => view.isAnswering);

  useEffect(followDigits, []);

  if (!question) {
    return null;
  }

  const { text, isMultiple, options, picked } = question;

  return (
    <div className="px-6 pb-2">
      <p className={TEXT}>
        <WithThreads text={text} />
      </p>
      <div
        aria-label={withoutLinks(text)}
        onKeyDown={(event) => step(event, !isMultiple)}
        role={isMultiple ? "group" : "radiogroup"}
      >
        {options.map((offer, at) => (
          <OptionRow
            at={at}
            isMultiple={isMultiple}
            isPicked={picked.includes(at)}
            isTyping={isAnswering}
            key={at}
            offer={offer}
            onPick={() => choose(at, true)}
          />
        ))}
      </div>
    </div>
  );
}
