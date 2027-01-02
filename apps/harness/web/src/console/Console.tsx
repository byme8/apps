import { useDocumentIn, useShadeOf } from "@nobs/ui-kit-web/shade";
import { TextMenu } from "@nobs/ui-kit-web/text-menu";
import { BotIcon } from "lucide-react";
import type { ReactNode } from "react";

import { DeviceQuestion } from "../dialogs/DeviceQuestion";
import { type ConsoleSeen, intendFurther, useFurther } from "../link/further";
import type { ConsoleState } from "../link/types";
import { TITLE_BAR } from "../shell/drag";
import { paste } from "../shell/paste";
import { useFollowing } from "./following";
import { Kinds } from "./Kinds";
import { Log } from "./Log";
import type { Part as Name } from "./places";
import { Reply } from "./Reply";
import { Running } from "./Running";
import { Scenarios } from "./Scenarios";
import { StateLine } from "./StateLine";

function Head() {
  return (
    <header className="flex h-13 shrink-0 items-center gap-2 pr-3 pl-21.5 text-sm" {...TITLE_BAR}>
      <BotIcon aria-hidden className="size-4 text-accent-brand" />
      <h1 className="truncate font-semibold">Agent console</h1>
    </header>
  );
}

function Part({ children, name }: { children: ReactNode; name: Name }) {
  return (
    <div className="scroll-my-3" data-part={name}>
      {children}
    </div>
  );
}

function Parts({ seen, state }: { seen: ConsoleSeen; state: ConsoleState }) {
  const isRunning = state.requests.length + state.tools.length > 0;

  return (
    <div className="flex flex-col gap-5 p-3">
      <Part name="scenarios">
        <Scenarios list={seen.scenarios} state={state} />
      </Part>
      <Part name="act">
        <Kinds kinds={seen.kinds} why={state.why.act} />
      </Part>
      {isRunning && (
        <Part name="running">
          <Running state={state} />
        </Part>
      )}
      <Part name="log">
        <Log entries={seen.log} why={state.why} />
      </Part>
    </div>
  );
}

export function Console() {
  const seen = useFurther((further) => further.console);
  const asked = useFurther((further) => further.device);
  const page = useFollowing();
  const { state } = seen;

  useDocumentIn(useShadeOf(useFurther((further) => further.appearance)));

  return (
    <>
      <main
        aria-label="Agent console"
        className="flex h-full flex-col bg-background text-foreground"
      >
        <Head />
        {state && <StateLine state={state} />}
        <div className="min-h-0 flex-1 overflow-y-auto" data-page="" ref={page}>
          {state && <Parts seen={seen} state={state} />}
        </div>
        {state && <Reply state={state} />}
      </main>
      <DeviceQuestion asked={asked} intend={intendFurther} />
      <TextMenu onPaste={paste} />
    </>
  );
}
