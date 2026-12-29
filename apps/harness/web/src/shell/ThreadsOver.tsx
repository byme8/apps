import { useEffect } from "react";

import { isUsageOpen } from "../limits/open";
import { useSeen } from "../link/store";
import { Sidebar } from "../sidebar/Sidebar";
import { closeOverByClick } from "./over";
import { focusList, focusMessage } from "./places";

const SIDE = [
  "absolute inset-y-0 left-0 flex max-w-[calc(100vw-3rem)] flex-col border-border border-r",
  "bg-card shadow-[0_16px_40px_-18px_rgb(0_0_0/55%)]",
].join(" ");

function comeAndGo(): () => void {
  focusList();

  return () => {
    if (!useSeen.getState().dialog && !isUsageOpen()) {
      focusMessage();
    }
  };
}

export function ThreadsOver() {
  const width = useSeen((seen) => seen.sidebarWidth);

  useEffect(comeAndGo, []);

  return (
    <div className="fixed inset-0 z-40">
      <div
        className="absolute inset-0 bg-background/60 dark:bg-background/64"
        data-testid="threads-behind"
        onMouseDown={(event) => {
          event.preventDefault();
          closeOverByClick();
        }}
      />
      <div className={SIDE} data-testid="threads-over" style={{ width }}>
        <Sidebar />
      </div>
    </div>
  );
}
