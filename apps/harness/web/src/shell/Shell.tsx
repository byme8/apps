import { type ReactNode, useState } from "react";
import { flushSync } from "react-dom";

import { intend, useSeen } from "../link/store";
import { Sidebar } from "../sidebar/Sidebar";
import { Divider } from "./Divider";
import { NoteBar } from "./NoteBar";
import { useOver, useSidebarHidden } from "./over";
import { ThreadsOver } from "./ThreadsOver";
import { TopRow } from "./TopRow";

type Dragged = { width: number; from: number };

function Side({ kept }: { kept: number }) {
  const [dragged, setDragged] = useState<Dragged | null>(null);
  const width = dragged?.from === kept ? dragged.width : kept;

  const move = (wanted: number): void => {
    flushSync(() => setDragged({ width: wanted, from: kept }));
  };

  const settle = (wanted: number): void => {
    move(wanted);
    intend({ kind: "sidebarWidth", width: wanted });
  };

  return (
    <>
      <div
        className="flex h-full shrink-0 flex-col bg-card"
        style={{ width: `clamp(208px, ${width}px, 100vw - 360px)` }}
      >
        <Sidebar />
      </div>
      <Divider onMove={move} onWidth={settle} width={width} />
    </>
  );
}

export function Shell({ children }: { children: ReactNode }) {
  const isAlone = useSidebarHidden();
  const isOver = useOver((over) => over.isOver) && isAlone;
  const kept = useSeen((seen) => seen.sidebarWidth);
  const head = useSeen((seen) => seen.head);
  const note = useSeen((seen) => seen.note);
  const isUnder = useSeen((seen) => seen.newTask !== null);

  return (
    <div className="flex h-full" inert={isUnder}>
      {!isAlone && <Side kept={kept} />}
      <main className="flex h-full min-w-0 flex-1 flex-col" inert={isOver}>
        <TopRow head={head} />
        {isAlone && note && <NoteBar note={note} />}
        {children}
      </main>
      {isOver && <ThreadsOver />}
    </div>
  );
}
