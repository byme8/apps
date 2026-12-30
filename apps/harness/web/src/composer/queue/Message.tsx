import { Button } from "@nobs/ui-kit-web/button";
import { ArrowUpIcon, PencilIcon, XIcon } from "lucide-react";
import type { ComponentProps } from "react";

import { intendHere } from "../../link/store";
import type { BoxAct, WaitingMessage } from "../../link/types";
import { focusField, keepFocus } from "../../requests/focus";
import { wantEditFocus } from "./EditField";

const BUBBLE = [
  "readable min-w-0 max-w-[80%] rounded-composer border border-muted-foreground/40 border-dashed",
  "px-3 py-2 text-muted-foreground text-sm wrap-anywhere",
].join(" ");

function tell(act: BoxAct): void {
  intendHere((thread) => ({ kind: "compose", thread, act }));

  if (act.kind !== "edit") {
    focusField();
  }
}

type ActionProps = ComponentProps<typeof Button> & { act: BoxAct; tip: string };

const SMALL = "size-6 sm:size-6 [&_svg]:size-3.5!";
const NAMED = "h-6 gap-1 px-1.5 text-small sm:h-6 sm:text-small [&_svg]:size-3.5!";

function Action({ act, tip, ...button }: ActionProps) {
  return (
    <Button
      className={SMALL}
      data-tip={tip}
      onClick={() => tell(act)}
      onMouseDown={keepFocus}
      size="icon-sm"
      tabIndex={0}
      variant="ghost-muted"
      {...button}
    />
  );
}

type SteerProps = { keyOf: number; number: number; canSteer: boolean };

function Steer({ keyOf, number, canSteer }: SteerProps) {
  return (
    <Action
      act={{ kind: "steerNow", key: keyOf }}
      aria-label={`Steer waiting message ${String(number)} now`}
      className={NAMED}
      disabled={!canSteer}
      size="sm"
      tip="Send into the running turn"
    >
      <ArrowUpIcon />
      Steer now
    </Action>
  );
}

export type MessageProps = {
  message: WaitingMessage;
  number: number;
  isEditingOne: boolean;
  hasSteering: boolean;
  canSteer: boolean;
};

function Actions(props: MessageProps) {
  const { message, number, isEditingOne, hasSteering, canSteer } = props;
  const { key, canEdit } = message;

  const edit = (): void => {
    wantEditFocus();
    tell({ kind: "edit", key });
  };

  return (
    <div className="flex items-center gap-0.5 pe-1">
      {hasSteering && <Steer canSteer={canSteer} keyOf={key} number={number} />}
      {canEdit && (
        <Action
          act={{ kind: "edit", key }}
          aria-label={`Edit waiting message ${String(number)}`}
          disabled={isEditingOne}
          onClick={edit}
          tip="Edit"
        >
          <PencilIcon />
        </Action>
      )}
      <Action
        act={{ kind: "removeWaiting", key }}
        aria-label={`Remove waiting message ${String(number)}`}
        tip="Remove"
      >
        <XIcon />
      </Action>
    </div>
  );
}

export function Message(props: MessageProps) {
  const { text, about } = props.message;

  return (
    <>
      <div className={BUBBLE}>
        {text !== "" && <p className="whitespace-pre-wrap">{text}</p>}
        {about && <p className="text-small">{about}</p>}
      </div>
      <Actions {...props} />
    </>
  );
}
