import { cn } from "@nobs/ui-kit-web/cn";
import { BotIcon, CheckIcon } from "lucide-react";

import { AgentIcon } from "../../limits/AgentIcon";
import type { AgentLook } from "../../link/types";
import { keepFocus } from "../../requests/focus";
import { ColumnHead, LIST, ROW } from "./Column";
import type { Agent } from "./lines";
import { AGENTS } from "./picking";

const LABEL = "Provider";

function rowId(id: string): string {
  return `${AGENTS}-${id}`;
}

function Icon({ look: { colour, icon } }: { look: AgentLook }) {
  return icon ? (
    <AgentIcon colour={colour} icon={icon} />
  ) : (
    <span aria-hidden className="inline-flex size-5 shrink-0 items-center justify-center">
      <BotIcon className="size-4" color={colour || "currentColor"} />
    </span>
  );
}

type RowProps = { agent: Agent; isShown: boolean; onShow: (id: string) => void };

function Row({ agent: { id, isOwn, look, reason }, isShown, onShow }: RowProps) {
  return (
    <div
      aria-description={reason ?? (isOwn ? "Used by this thread" : undefined)}
      aria-label={look.name}
      aria-selected={isShown}
      className={cn(ROW, "px-1.5", isShown && "bg-foreground/[0.09]", reason && "opacity-64")}
      data-tip={reason ?? look.name}
      id={rowId(id)}
      onClick={() => onShow(id)}
      onMouseDown={keepFocus}
      role="option"
    >
      <Icon look={look} />
      <span className="min-w-0 flex-1 truncate">{look.name}</span>
      {isOwn && <CheckIcon aria-hidden className="size-3.5 shrink-0" />}
    </div>
  );
}

type AgentsProps = { agents: Agent[]; onShow: (id: string) => void; shown: Agent | undefined };

export function Agents({ agents, onShow, shown }: AgentsProps) {
  return (
    <div className="flex min-h-0 w-[36%] max-w-48 shrink-0 flex-col">
      <ColumnHead>{LABEL}</ColumnHead>
      <div
        aria-activedescendant={shown ? rowId(shown.id) : undefined}
        aria-label={LABEL}
        className={LIST}
        id={AGENTS}
        role="listbox"
        tabIndex={0}
      >
        {agents.map((agent) => (
          <Row agent={agent} isShown={agent === shown} key={agent.id} onShow={onShow} />
        ))}
      </div>
    </div>
  );
}
