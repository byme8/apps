import { Button } from "@nobs/ui-kit-web/button";
import { useState } from "react";

import { StopButton } from "../composer/StopButton";
import { FOOT } from "../composer/surface";
import { TypingArea } from "../composer/TypingArea";
import { hold, keepFocus } from "./focus";
import { canGoOn } from "./shown";
import { type Asked, goBack, goOn, typeOther, useView } from "./view";

const PLACEHOLDER = "Type your own answer";
const OR_SELECTED = `${PLACEHOLDER}, or leave this blank to use the selected option`;

function setAnswering(isAnswering: boolean): void {
  useView.setState({ isAnswering });
}

function holdAnswer(held: HTMLTextAreaElement | null): void {
  hold("answer", held);

  if (!held) {
    setAnswering(false);
  }
}

type AnswerBoxProps = { asked: Asked; isWorking: boolean };

function Buttons({ asked, isWorking, text }: AnswerBoxProps & { text: string }) {
  const { at, questions } = asked;
  const isLast = at + 1 === questions.length;

  return (
    <div className={FOOT}>
      {at > 0 && (
        <Button className="sm:h-8" onClick={goBack} onMouseDown={keepFocus} tabIndex={0}>
          Back
        </Button>
      )}
      <Button
        className="rounded-full px-3.5 before:rounded-full sm:h-8"
        disabled={!canGoOn(questions, at, text)}
        onClick={({ detail }) => detail <= 1 && goOn(text)}
        onMouseDown={keepFocus}
        tabIndex={0}
        variant="default"
      >
        {isLast ? "Submit" : "Next question"}
      </Button>
      {isWorking && <StopButton />}
    </div>
  );
}

export function AnswerBox({ asked, isWorking }: AnswerBoxProps) {
  const [text, setText] = useState(asked.question.typed);

  const change = (typed: string): void => {
    setText(typed);
    typeOther(typed);
  };

  return (
    <>
      <TypingArea
        aria-label={`Your own answer to: ${asked.question.text}`}
        onBlur={() => setAnswering(false)}
        onEnter={() => goOn(text)}
        onFocus={() => setAnswering(true)}
        onText={change}
        placeholder={asked.question.options.length > 0 ? OR_SELECTED : PLACEHOLDER}
        ref={holdAnswer}
        value={text}
      />
      <Buttons asked={asked} isWorking={isWorking} text={text} />
    </>
  );
}
