import { cn } from "@nobs/ui-kit-web/cn";
import {
  Select,
  SelectItem,
  SelectPopup,
  SelectSeparator,
  SelectTrigger,
} from "@nobs/ui-kit-web/select";
import { Fragment } from "react";

import { intendFurther } from "../link/further";
import type { ModeRow as Row } from "../link/types";
import { SettingsRow, SMALL } from "./layout";

const TITLE = "Permission mode";
const OWN = "";

function About({ row }: { row: Row }) {
  return (
    <div className="space-y-1.5 text-pretty">
      {row.about !== "" && <p className={SMALL}>{row.about}</p>}
      <p className={cn(SMALL, row.neverAsks && "text-foreground")}>{row.byAgent}</p>
    </div>
  );
}

export function ModeRow({ row }: { row: Row }) {
  const { harness, name, value, chosen, choices } = row;
  const label = `${TITLE} for ${name}`;

  const choose = (mode: string | null): void => {
    const act = { kind: "defaultMode", harness, mode: mode === OWN ? null : mode } as const;

    intendFurther({ kind: "settings", act });
  };

  return (
    <SettingsRow about={<About row={row} />} of={name} title={TITLE}>
      <Select onValueChange={choose} value={chosen ?? OWN}>
        <SelectTrigger aria-label={`${label}: ${value}`} className="max-w-55">
          {value}
        </SelectTrigger>
        <SelectPopup label={label}>
          {choices.map(({ mode, name: choice, tooltip }) => (
            <Fragment key={mode ?? OWN}>
              <SelectItem
                aria-description={tooltip ?? undefined}
                data-tip={tooltip ?? undefined}
                data-tip-side="left"
                value={mode ?? OWN}
              >
                {choice}
              </SelectItem>
              {mode === null && <SelectSeparator />}
            </Fragment>
          ))}
        </SelectPopup>
      </Select>
    </SettingsRow>
  );
}
