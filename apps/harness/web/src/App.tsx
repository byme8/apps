import { Composer } from "./composer/Composer";
import { Problem } from "./composer/Problem";
import { Queue } from "./composer/queue/Queue";
import { Status } from "./composer/Status";
import { BesideSummary } from "./conversation/compaction/BesideSummary";
import { Conversation } from "./conversation/Conversation";
import { BesideCard } from "./details/BesideCard";
import { Dialogs } from "./dialogs/Dialogs";
import { Usage } from "./limits/Usage";
import { useSeen } from "./link/store";
import { DraftFoot } from "./newThread/DraftFoot";
import { DraftHead } from "./newThread/DraftHead";
import { useShadeOfDocument } from "./page/appearance";
import { LargeView } from "./page/LargeView";
import { Requests } from "./requests/Requests";
import { Empty, UnknownAgent } from "./shell/Empty";
import { Shell } from "./shell/Shell";
import { RunFoot } from "./sub-agent/RunFoot";
import { RunHead } from "./sub-agent/RunHead";
import { RunView } from "./sub-agent/RunView";
import { TerminalPanel } from "./terminal/TerminalPanel";
import { TextMenu } from "./ui/TextMenu";
import { Tooltips } from "./ui/tooltip";

function SubAgent() {
  const foot = useSeen((seen) => seen.foot);

  return (
    <RunView>
      <RunHead />
      <LargeView>
        <Conversation />
      </LargeView>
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
      <BesideSummary>{isSubAgent ? <SubAgent /> : <OwnThread />}</BesideSummary>
    </BesideCard>
  );
}

function Content() {
  const isListed = useSeen((seen) => seen.isListed);
  const hasThread = useSeen((seen) => seen.scope !== null);
  const unknown = useSeen((seen) => seen.head?.unknownAgent ?? null);
  const terminal = useSeen((seen) => seen.terminal);
  const height = useSeen((seen) => seen.terminalHeight);
  const isHidden = unknown !== null || (isListed && !hasThread);

  return (
    <>
      <div className={isHidden ? "hidden" : "flex min-h-0 flex-1 flex-col"}>
        <Thread />
      </div>
      {unknown !== null && <UnknownAgent agent={unknown} />}
      {isHidden && unknown === null && <Empty isListed={isListed} />}
      {terminal && <TerminalPanel height={height} key={terminal.run} panel={terminal} />}
    </>
  );
}

export function App() {
  const dialog = useSeen((seen) => seen.dialog);

  useShadeOfDocument();

  return (
    <>
      <Shell>
        <Content />
      </Shell>
      <Usage />
      <Dialogs dialog={dialog} />
      <TextMenu />
      <Tooltips />
    </>
  );
}
