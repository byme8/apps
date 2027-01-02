import { TextMenu } from "@nobs/ui-kit-web/text-menu";
import { Tooltips } from "@nobs/ui-kit-web/tooltip";

import { Board } from "./board/Board";
import { BoardStrip } from "./board/foot/BoardStrip";
import { CardFoot } from "./board/foot/CardFoot";
import { NewTask } from "./board/newTask/NewTask";
import { Composer } from "./composer/Composer";
import { Problem } from "./composer/Problem";
import { Queue } from "./composer/queue/Queue";
import { Running } from "./composer/Running";
import { Status } from "./composer/Status";
import { Conversation } from "./conversation/Conversation";
import { BesideCard } from "./details/BesideCard";
import { DeviceQuestion } from "./dialogs/DeviceQuestion";
import { Dialogs } from "./dialogs/Dialogs";
import { Usage } from "./limits/Usage";
import { intend, useSeen } from "./link/store";
import { DraftFoot } from "./newThread/DraftFoot";
import { DraftHead } from "./newThread/DraftHead";
import { useShadeOfDocument } from "./page/appearance";
import { LargeView } from "./page/LargeView";
import { BesidePanel } from "./panel/BesidePanel";
import { Requests } from "./requests/Requests";
import { Empty, UnknownAgent } from "./shell/Empty";
import { paste } from "./shell/paste";
import { Shell } from "./shell/Shell";
import { RunFoot } from "./sub-agent/RunFoot";
import { RunHead } from "./sub-agent/RunHead";
import { RunView } from "./sub-agent/RunView";
import { TerminalPanel } from "./terminal/TerminalPanel";

function SubAgent() {
  const foot = useSeen((seen) => seen.foot);

  return (
    <RunView>
      <RunHead />
      <LargeView>
        <Conversation />
      </LargeView>
      <BoardStrip />
      <RunFoot foot={foot} />
    </RunView>
  );
}

function OwnThread() {
  const { trouble, status, requests } = useSeen(({ standing }) => standing);
  const head = useSeen((seen) => seen.head);

  return (
    <>
      <DraftHead head={head}>
        <LargeView>
          <Conversation />
        </LargeView>
      </DraftHead>
      {trouble && <Problem trouble={trouble} />}
      <Running />
      <CardFoot />
      <BoardStrip />
      <Queue />
      <Requests />
      <Composer />
      <Status hasRequests={requests.length > 0} status={status} />
      <DraftFoot />
    </>
  );
}

function Thread() {
  const isSubAgent = useSeen(({ scope }) => scope !== null && scope.subAgent !== null);

  return (
    <BesideCard>
      <BesidePanel>{isSubAgent ? <SubAgent /> : <OwnThread />}</BesidePanel>
    </BesideCard>
  );
}

function Content() {
  const isListed = useSeen((seen) => seen.isListed);
  const hasThread = useSeen((seen) => seen.scope !== null);
  const hasBoard = useSeen((seen) => seen.isListed && seen.apparatus.isOn);
  const unknown = useSeen((seen) => seen.head?.unknownAgent ?? null);
  const terminal = useSeen((seen) => seen.terminal);
  const height = useSeen((seen) => seen.terminalHeight);
  const isHidden = unknown !== null || (isListed && !hasThread);

  return (
    <>
      <div className={isHidden ? "hidden" : "flex min-h-0 flex-1 flex-col"}>
        <Thread />
      </div>
      {unknown !== null && (
        <>
          <UnknownAgent agent={unknown} />
          <div className="shrink-0 pb-3">
            <CardFoot />
            <BoardStrip />
          </div>
        </>
      )}
      {isHidden && unknown === null && (hasBoard ? <Board /> : <Empty isListed={isListed} />)}
      {terminal && <TerminalPanel height={height} key={terminal.run} panel={terminal} />}
    </>
  );
}

export function App() {
  const dialog = useSeen((seen) => seen.dialog);
  const asked = useSeen((seen) => seen.device);

  useShadeOfDocument();

  return (
    <>
      <Shell>
        <Content />
      </Shell>
      <NewTask />
      <Usage />
      <Dialogs dialog={dialog} />
      {dialog === null && <DeviceQuestion asked={asked} intend={intend} />}
      <TextMenu onPaste={paste} />
      <Tooltips />
    </>
  );
}
