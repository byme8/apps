import { cn } from "@nobs/ui-kit-web/cn";
import { SearchIcon } from "lucide-react";

import type { AgentOption, Options } from "../../link/types";
import { Column, ColumnHead, rowId } from "./Column";
import { Foot, type SetOption } from "./Foot";
import { currentName, partsOf } from "./lines";
import { EFFORTS, MODELS, type Picking, pressOption, SEARCH, usePicking } from "./picking";

const FIELD = [
  "h-6.5 w-full min-w-0 bg-transparent text-foreground outline-none",
  "placeholder:text-muted-foreground",
].join(" ");

type ModelsProps = { label: string; picking: Picking; reason: string | null };

function Models({ label, picking, reason }: ModelsProps) {
  const { litModel, models, pickModel, query, search } = picking;

  return (
    <div className="flex min-w-0 flex-1 flex-col">
      <ColumnHead>
        <SearchIcon aria-hidden className="size-4 shrink-0 text-muted-foreground/55" />
        <input
          aria-activedescendant={litModel ? rowId(MODELS, litModel) : undefined}
          aria-autocomplete="list"
          aria-controls={MODELS}
          aria-label="Search models"
          className={FIELD}
          id={SEARCH}
          onChange={({ target }) => search(target.value)}
          placeholder="Search models..."
          type="text"
          value={query}
        />
      </ColumnHead>
      <Column
        label={label}
        lines={models}
        lit={litModel}
        name={MODELS}
        onPick={pickModel}
        reason={reason}
      />
    </div>
  );
}

type EffortProps = { effort: AgentOption; model: AgentOption | undefined; picking: Picking };

function Efforts({ effort, model, picking }: EffortProps) {
  const { efforts, litEffort, pickEffort } = picking;

  return (
    <div className="flex min-w-0 flex-1 flex-col">
      <ColumnHead>
        <span className="min-w-0 truncate">{effort.name}</span>
        {model && <span className="ml-auto min-w-0 truncate text-small">{currentName(model)}</span>}
      </ColumnHead>
      <Column
        isCheckLast
        label={effort.name}
        lines={efforts}
        lit={litEffort}
        name={EFFORTS}
        onPick={pickEffort}
        reason={null}
      />
    </div>
  );
}

export function OptionsPicker({ options, thread }: { options: Options; thread: number }) {
  const picking = usePicking(options, thread);
  const parts = partsOf(options.own);
  const { model, effort, switches, choices } = parts;
  const hasModels = model !== undefined || options.others.length > 0;
  const hasColumns = hasModels || effort !== undefined;
  const { follow, tell } = picking;

  const set: SetOption = (option, worth) => tell({ kind: "setOption", option, worth });

  return (
    <div
      className="flex min-h-0 flex-col"
      onFocus={({ target }) => follow(target)}
      onKeyDown={(event) => pressOption(event, picking)}
    >
      {hasColumns && (
        <div className="flex h-[346px] min-h-0 shrink">
          {hasModels && (
            <Models label={model?.name ?? "Model"} picking={picking} reason={options.blocked} />
          )}
          {effort && (
            <div
              className={cn(
                "flex min-h-0 min-w-0",
                hasModels ? "w-48 shrink border-border/70 border-l" : "flex-1",
              )}
            >
              <Efforts effort={effort} model={model} picking={picking} />
            </div>
          )}
        </div>
      )}
      {(switches.length > 0 || choices.length > 0) && (
        <Foot isAlone={!hasColumns} onSet={set} parts={parts} />
      )}
    </div>
  );
}
