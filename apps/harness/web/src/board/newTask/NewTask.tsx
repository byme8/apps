import { useEffect } from "react";

import { MessageBox } from "../../composer/Composer";
import { DropArea } from "../../composer/images/DropArea";
import { BOX } from "../../composer/surface";
import { InNewTask } from "../../link/box";
import { useSeen } from "../../link/store";
import { focusField } from "../../requests/focus";
import { nameOfBox } from "../words";
import { closeNewTask, giveFocusBack } from "./opening";

const BEHIND = "fixed inset-0 z-40 flex items-start justify-center bg-black/18 px-4 pt-[110px]";

function comeAndGo(): () => void {
  focusField();

  return giveFocusBack;
}

type BoxProps = { forkOf: string | null; problem: string | null };

function Box({ forkOf, problem }: BoxProps) {
  useEffect(comeAndGo, []);

  return (
    <div
      className={BEHIND}
      data-new-task=""
      onMouseDown={(event) => {
        if (event.target === event.currentTarget) {
          event.preventDefault();
          closeNewTask();
        }
      }}
    >
      <div
        aria-label={nameOfBox(forkOf)}
        aria-modal
        className={`${BOX} w-[min(520px,100%)] shadow-[0_16px_40px_-18px_rgb(0_0_0/55%)]`}
        role="dialog"
      >
        {forkOf !== null && (
          <p className="wrap-anywhere line-clamp-2 px-4 pt-3 text-muted-foreground text-small">
            {nameOfBox(forkOf)}
          </p>
        )}
        {problem !== null && (
          <p className="readable px-4 pt-4 text-destructive-foreground text-small" role="alert">
            {`The main agent cannot go on. ${problem}`}
          </p>
        )}
        <MessageBox onSent={closeNewTask} />
      </div>
      <DropArea />
    </div>
  );
}

export function NewTask() {
  const isOpen = useSeen(({ newTask }) => newTask !== null);
  const forkOf = useSeen(({ newTask }) => newTask?.forkOf ?? null);
  const problem = useSeen(({ newTask }) => newTask?.problem ?? null);

  return (
    isOpen && (
      <InNewTask value={true}>
        <Box forkOf={forkOf} problem={problem} />
      </InNewTask>
    )
  );
}
