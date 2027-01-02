import { useEffect } from "react";

import { MessageBox } from "../../composer/Composer";
import { DropArea } from "../../composer/images/DropArea";
import { BOX } from "../../composer/surface";
import { InNewTask } from "../../link/box";
import { useSeen } from "../../link/store";
import { focusField } from "../../requests/focus";
import { closeNewTask, giveFocusBack } from "./opening";

const BEHIND = "fixed inset-0 z-40 flex items-start justify-center bg-black/18 px-4 pt-[110px]";

function comeAndGo(): () => void {
  focusField();

  return giveFocusBack;
}

function Box({ problem }: { problem: string | null }) {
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
        aria-label="New task"
        aria-modal
        className={`${BOX} w-[min(520px,100%)] shadow-[0_16px_40px_-18px_rgb(0_0_0/55%)]`}
        role="dialog"
      >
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
  const problem = useSeen(({ newTask }) => newTask?.problem ?? null);

  return (
    isOpen && (
      <InNewTask value={true}>
        <Box problem={problem} />
      </InNewTask>
    )
  );
}
