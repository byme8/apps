import { Radio, RadioGroup } from "@nobs/ui-kit-web/radio-group";

import { intendFurther } from "../link/further";
import type { Appearance, Theme } from "../link/types";
import { SettingsRow, SMALL } from "./layout";

const CHOICES: [Appearance, string][] = [
  ["system", "System"],
  ["light", "Light"],
  ["dark", "Dark"],
];

const FORCED = "Set by A_APPEARANCE for this run.";

function choose(appearance: Appearance): void {
  intendFurther({ kind: "settings", act: { kind: "appearance", appearance } });
}

function About({ isForced, problem }: Pick<Theme, "isForced" | "problem">) {
  return (
    <>
      {isForced && <p className={SMALL}>{FORCED}</p>}
      {problem !== null && (
        <p className="readable text-destructive-foreground text-xs" role="alert">
          {problem}
        </p>
      )}
    </>
  );
}

export function ThemeRow({ theme }: { theme: Theme }) {
  const { chosen, isForced, problem } = theme;

  return (
    <SettingsRow
      about={<About isForced={isForced} problem={problem} />}
      title="Theme for every app"
    >
      <RadioGroup<Appearance>
        aria-label="Theme"
        className="flex-row gap-4"
        onValueChange={choose}
        value={chosen}
      >
        {CHOICES.map(([appearance, name]) => (
          <label className="flex cursor-pointer items-center gap-2 text-sm" key={appearance}>
            <Radio value={appearance} />
            {name}
          </label>
        ))}
      </RadioGroup>
    </SettingsRow>
  );
}
