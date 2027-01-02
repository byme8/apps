import { useLayoutEffect, useRef } from "react";

import { Cards } from "../cite/Cards";
import { useBox, useInNewTask, useIsUnder } from "../link/box";
import { useSeen } from "../link/store";
import { AnswerBox } from "../requests/AnswerBox";
import { focusField, settleFocus, startFocus } from "../requests/focus";
import { useRoom } from "../requests/room";
import { useAsked, usePlace } from "../requests/view";
import { DropArea } from "./images/DropArea";
import { Strip } from "./images/Strip";
import { MessageField } from "./MessageField";
import { OptionsButton } from "./options/OptionsButton";
import { Picker } from "./pickers/Picker";
import { SendButton } from "./SendButton";
import { canBeSent } from "./sendable";
import { BOX, FOOT } from "./surface";
import { askToSend, sendMessage, useField, useUnder } from "./typed";

function useHasText(isUnder: boolean): boolean {
  const own = useField(({ text }) => text.trim() !== "");
  const under = useUnder(({ field }) => (field?.text ?? "").trim() !== "");

  return isUnder ? under : own;
}

function Goal() {
  const isFork = useSeen(({ newTask }) => newTask !== null && newTask.forkOf !== null);

  return (
    useInNewTask() &&
    !isFork && (
      <span className="truncate self-center text-muted-foreground text-small">
        Goes to Main agent
      </span>
    )
  );
}

export function MessageBox({ onSent }: { onSent?: () => void }) {
  const agent = useSeen(({ standing }) => standing.agent);
  const messageBox = useBox((box) => box.messageBox);
  const options = useBox((box) => box.options);
  const isUnder = useIsUnder();
  const hasText = useHasText(isUnder);
  const hasCited = useBox((box) => box.citations.length > 0);
  const hasPictures = messageBox.images.length > 0 || messageBox.isAdding;
  const isBlank = !hasText && !hasCited && !hasPictures;

  const send = (): void => {
    if (canBeSent(messageBox, isBlank)) {
      sendMessage();
      focusField();
      onSent?.();
    } else {
      askToSend();
    }
  };

  return (
    <>
      <Cards />
      <Strip messageBox={messageBox} />
      <MessageField agent={agent} onEnter={send} />
      <div className={FOOT}>
        <div className="min-w-0 flex-1 py-0.5">
          {options && <OptionsButton options={options} />}
        </div>
        <Goal />
        <SendButton box={messageBox} isBlank={isBlank} onSend={send} />
      </div>
      {!isUnder && <Picker />}
    </>
  );
}

export function Composer() {
  const root = useRef<HTMLDivElement>(null);
  const place = usePlace();
  const asked = useAsked();
  const isWorking = useSeen(({ standing }) => standing.phase === "working");

  useRoom(root);
  useLayoutEffect(settleFocus);
  useLayoutEffect(startFocus, []);

  return (
    <div className={`column shrink-0 ${place ? "" : "pt-2"}`} ref={root}>
      <div className={BOX}>
        {asked ? <AnswerBox asked={asked} isWorking={isWorking} key={asked.key} /> : <MessageBox />}
      </div>
      <DropArea />
    </div>
  );
}
