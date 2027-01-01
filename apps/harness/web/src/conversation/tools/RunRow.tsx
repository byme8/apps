import { LogRow } from "@nobs/ui-kit-web/log-row";

import { useSeen } from "../../link/store";
import type { Run } from "../../link/types";
import { Glyph } from "./Glyph";
import { Label } from "./Label";
import { isGoingOn, latestIn } from "./latest";
import { State } from "./State";
import { nameOf } from "./words";

type RunProps = { run: Run; isOpen: boolean; onToggle: () => void };

export function RunRow({ run, isOpen, onToggle }: RunProps) {
  const isBusy = useSeen((seen) => isGoingOn(run, seen));
  const latest = useSeen((seen) => latestIn(run, seen));
  const shown = isOpen ? null : latest;

  return (
    <LogRow
      icon={<Glyph tool={shown?.tool ?? run.tool} />}
      isOpen={isOpen}
      label={shown ? <Label row={shown} /> : run.text}
      name={shown ? nameOf(shown, true) : run.text}
      onPress={onToggle}
      trailing={<State asks={null} isBad={false} isBusy={isBusy} word={undefined} />}
    />
  );
}
