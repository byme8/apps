import { NumberField, type NumberFieldChange } from "@nobs/ui-kit-web/number-field";

import type { ConsoleState, Speed } from "../link/types";
import { SMALL } from "../settings/layout";
import { control } from "./acts";
import { type Segment, Segments } from "./forms/Segments";
import { useKept } from "./keep";
import { Press } from "./Reason";

const SPEEDS: Segment<Speed>[] = [
  ["slow", "Slow"],
  ["real", "Real"],
  ["fast", "Fast"],
];

const MOST_STEPS = 99;

function holdAfter(steps: number | null, { reason, event }: NumberFieldChange): number {
  const isUp = reason === "increment-press" || ("key" in event && event.key === "ArrowUp");

  return Math.round(steps ?? 0) || Number(isUp && useKept.getState().hold === 0);
}

function Hold() {
  const hold = useKept((kept) => kept.hold);

  return (
    <div className="flex items-center gap-2">
      <span className={SMALL}>Pause after</span>
      <NumberField
        label="Pause after this many steps"
        max={MOST_STEPS}
        min={0}
        onValueChange={(steps, how) => useKept.setState({ hold: holdAfter(steps, how) })}
        placeholder="Off"
        value={hold === 0 ? null : hold}
      />
      <span className={SMALL}>steps</span>
    </div>
  );
}

export function Playback({ isPaused }: Pick<ConsoleState, "isPaused">) {
  const speed = useKept((kept) => kept.speed);

  return (
    <div className="space-y-2.5 px-4 py-3">
      <div className="flex flex-wrap items-center justify-between gap-x-3 gap-y-2">
        <div className="flex items-center gap-2">
          <span className={SMALL}>Speed</span>
          <Segments
            label="Speed"
            onPick={(picked) => useKept.setState({ speed: picked })}
            segments={SPEEDS}
            value={speed}
          />
        </div>
        <Hold />
      </div>
      {isPaused && (
        <div className="flex flex-wrap gap-2">
          <Press onPress={() => control("next")}>Next step</Press>
          <Press onPress={() => control("continue")}>Continue</Press>
          <Press onPress={() => control("takeOver")}>Take over</Press>
        </div>
      )}
    </div>
  );
}
