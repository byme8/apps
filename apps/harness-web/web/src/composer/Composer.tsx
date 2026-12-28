import { useLayoutEffect, useRef } from "react";

import { Cards } from "../cite/Cards";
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
import { askToSend, sendMessage, useField } from "./typed";

function MessageBox() {
  const agent = useSeen(({ standing }) => standing.agent);
  const messageBox = useSeen((seen) => seen.messageBox);
  const options = useSeen((seen) => seen.options);
  const hasText = useField(({ text }) => text.trim() !== "");
  const hasCited = useSeen((seen) => seen.citations.length > 0);
  const hasPictures = messageBox.images.length > 0 || messageBox.isAdding;
  const isBlank = !hasText && !hasCited && !hasPictures;

  const send = (): void => {
    if (canBeSent(messageBox, isBlank)) {
      sendMessage();
      focusField();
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
        <SendButton box={messageBox} isBlank={isBlank} onSend={send} />
      </div>
      <Picker />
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
