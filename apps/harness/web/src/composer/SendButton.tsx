import { Button } from "@nobs/ui-kit-web/button";
import { ArrowUpIcon, CornerUpRightIcon, ListPlusIcon } from "lucide-react";

import { useInNewTask } from "../link/box";
import type { Goes, MessageBox } from "../link/types";
import { keepFocus } from "../requests/focus";
import { canBeSent } from "./sendable";
import { SendModeMenu } from "./SendModeMenu";
import { StopButton } from "./StopButton";

const WAYS: Record<Goes, { name: string; Icon: typeof ArrowUpIcon }> = {
  now: { name: "Send", Icon: ArrowUpIcon },
  queue: { name: "Queue", Icon: ListPlusIcon },
  steer: { name: "Steer", Icon: CornerUpRightIcon },
};

type SendProps = { goes: Goes; isReady: boolean; onSend: () => void };

function Send({ goes, isReady, onSend }: SendProps) {
  const { name, Icon } = WAYS[goes];

  return (
    <Button
      aria-label={name}
      className="sm:size-8"
      disabled={!isReady}
      onClick={onSend}
      onMouseDown={keepFocus}
      size="icon-sm-pill"
      tabIndex={0}
      title={name}
      variant="default"
    >
      <Icon className="size-4" />
    </Button>
  );
}

type ButtonsProps = { box: MessageBox; isBlank: boolean; onSend: () => void };

export function SendButton({ box, isBlank, onSend }: ButtonsProps) {
  const { goes, isBusy, sendMode } = box;
  const isInTask = useInNewTask();
  const isShown = !isBusy || !isBlank || isInTask;
  const hasChoice = isBusy && !isBlank && goes !== "now" && sendMode !== null;

  return (
    <div className="flex shrink-0 items-center gap-2">
      {isShown && <Send goes={goes} isReady={canBeSent(box, isBlank)} onSend={onSend} />}
      {hasChoice && <SendModeMenu mode={sendMode} />}
      {isBusy && !isInTask && <StopButton />}
    </div>
  );
}
