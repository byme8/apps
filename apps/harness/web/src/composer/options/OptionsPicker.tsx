import { SearchIcon } from "lucide-react";

import type { Options } from "../../link/types";
import { Agents } from "./Agents";
import { Column, ColumnHead, rowId } from "./Column";
import { Foot, type SetOption } from "./Foot";
import { hasColumnsIn, partsOf } from "./lines";
import { EFFORTS, MODELS, type Picking, pressOption, SEARCH, usePicking } from "./picking";

const FIELD = [
  "h-6.5 w-full min-w-0 bg-transparent text-foreground outline-none",
  "placeholder:text-muted-foreground",
].join(" ");

type ModelsProps = { label: string; picking: Picking };

function Models({ label, picking }: ModelsProps) {
  const { litModel, models, pickModel, query, search, shown } = picking;

  return (
    <div className="flex min-w-0 flex-1 flex-col border-border/70 border-x">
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
        reason={shown?.reason ?? null}
      />
    </div>
  );
}

type EffortsProps = { options: Options; picking: Picking };

function whyNone({ own }: Options, { shown }: Picking): string {
  if (!shown?.isOwn) {
    return "Shown once a model is picked";
  }

  const isKnown = partsOf(own).model !== undefined;

  return isKnown ? "This model has no effort levels" : "Known once the agent has started";
}

function Efforts({ options, picking }: EffortsProps) {
  const { efforts, litEffort, pickEffort } = picking;
  const label = partsOf(options.own).effort?.name ?? "Effort";

  return (
    <div className="flex min-h-0 w-1/4 max-w-39 shrink-0 flex-col">
      <ColumnHead>
        <span className="min-w-0 truncate">{label}</span>
      </ColumnHead>
      {efforts.length > 0 ? (
        <Column
          isCheckLast
          label={label}
          lines={efforts}
          lit={litEffort}
          name={EFFORTS}
          onPick={pickEffort}
          reason={null}
        />
      ) : (
        <p className="px-3 pt-3.5 text-muted-foreground text-xs">{whyNone(options, picking)}</p>
      )}
    </div>
  );
}

export function OptionsPicker({ options, thread }: { options: Options; thread: number }) {
  const picking = usePicking(options, thread);
  const parts = partsOf(options.own);
  const { switches, choices } = parts;
  const hasColumns = hasColumnsIn(options);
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
          <Agents agents={picking.agents} onShow={picking.showAgent} shown={picking.shown} />
          <Models label={parts.model?.name ?? "Model"} picking={picking} />
          <Efforts options={options} picking={picking} />
        </div>
      )}
      {(switches.length > 0 || choices.length > 0) && (
        <Foot isAlone={!hasColumns} onSet={set} parts={parts} />
      )}
    </div>
  );
}
