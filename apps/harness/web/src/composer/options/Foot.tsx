import { ChoiceMenu } from "@nobs/ui-kit-web/choice-menu";
import { ChevronUpIcon, ShieldIcon, ZapIcon } from "lucide-react";

import type { AgentOption, Worth } from "../../link/types";
import { currentName, DEFAULT, type Parts, pickedOf } from "./lines";

const SEGMENT = [
  "flex h-6 cursor-pointer items-center justify-center gap-1 px-2 text-muted-foreground text-xs",
  "outline-none first:rounded-l-md last:rounded-r-md hover:text-foreground",
  "data-checked:bg-input/72 data-checked:text-foreground",
  "focus-visible:ring-2 focus-visible:ring-ring focus-visible:ring-inset",
].join(" ");

const CHOICE = [
  "flex h-7 max-w-45 cursor-pointer items-center gap-1.5 rounded-md px-2 text-muted-foreground",
  "text-xs outline-none hover:bg-foreground/[0.09] hover:text-foreground",
  "focus-visible:ring-2 focus-visible:ring-ring focus-visible:ring-inset",
  "data-popup-open:bg-foreground/[0.09] data-popup-open:text-foreground [&_svg]:shrink-0",
].join(" ");

const SEGMENTS = "flex rounded-lg bg-input/40 p-0.5";

export type SetOption = (option: string, worth: Worth) => void;
type PartProps = { option: AgentOption; onSet: SetOption };

function Speed({ option, onSet }: PartProps) {
  const { id, name, description, worth } = option;
  const isFast = worth?.kind === "switch" && worth.isOn;

  return (
    <div aria-label={name} className={SEGMENTS} role="radiogroup">
      {[false, true].map((isOn) => (
        <button
          aria-checked={isFast === isOn}
          className={SEGMENT}
          data-checked={isFast === isOn || undefined}
          data-tip={isOn ? (description ?? undefined) : undefined}
          key={String(isOn)}
          onClick={() => onSet(id, { kind: "switch", isOn })}
          role="radio"
          type="button"
        >
          {isOn && <ZapIcon aria-hidden className="size-3 fill-current" />}
          {isOn ? "Fast" : "Standard"}
        </button>
      ))}
    </div>
  );
}

function Switch({ option, onSet }: PartProps) {
  const { id, name, description, role, worth } = option;

  if (role === "fast" && worth) {
    return <Speed onSet={onSet} option={option} />;
  }

  const isOn = worth?.kind === "switch" && worth.isOn;

  return (
    <div className={SEGMENTS}>
      <button
        aria-pressed={isOn}
        className={SEGMENT}
        data-checked={isOn || undefined}
        data-tip={description ?? undefined}
        onClick={() => onSet(id, { kind: "switch", isOn: !isOn })}
        type="button"
      >
        {worth ? name : `${name}: ${DEFAULT}`}
      </button>
    </div>
  );
}

function ChoiceOf({ option, onSet }: PartProps) {
  const { id, name, description, groups, role, running } = option;
  const current = currentName(option);
  const label = `${name}: ${current}`;
  const about = running === null ? description : `This turn still runs in ${running}`;

  return (
    <div className="flex min-w-0 items-center gap-1">
      {running !== null && (
        <span className="shrink-0 text-warning text-xs">From the next turn</span>
      )}
      <ChoiceMenu
        groups={groups}
        label={name}
        onPick={(value) => onSet(id, { kind: "choice", value })}
        value={pickedOf(option)}
      >
        <button
          aria-label={label}
          className={CHOICE}
          data-tip={about ? `${label}\n${about}` : label}
          type="button"
        >
          {role === "mode" && <ShieldIcon aria-hidden className="size-3.5" />}
          <span className="truncate">{current}</span>
          <ChevronUpIcon aria-hidden className="size-3" />
        </button>
      </ChoiceMenu>
    </div>
  );
}

type FootProps = { parts: Parts; isAlone: boolean; onSet: SetOption };

export function Foot({ parts: { switches, choices }, isAlone, onSet }: FootProps) {
  const edge = isAlone ? "" : "border-border/70 border-t";

  return (
    <div className={`flex shrink-0 flex-wrap items-center gap-2 bg-muted/40 px-3 py-2 ${edge}`}>
      {switches.map((option) => (
        <Switch key={option.id} onSet={onSet} option={option} />
      ))}
      {choices.length > 0 && (
        <div className="ml-auto flex min-w-0 flex-wrap justify-end gap-1">
          {choices.map((option) => (
            <ChoiceOf key={option.id} onSet={onSet} option={option} />
          ))}
        </div>
      )}
    </div>
  );
}
