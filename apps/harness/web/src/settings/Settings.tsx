import { Button } from "@nobs/ui-kit-web/button";
import { useDocumentIn, useShadeOf } from "@nobs/ui-kit-web/shade";
import { Tooltips } from "@nobs/ui-kit-web/tooltip";
import { SettingsIcon } from "lucide-react";

import { DeviceQuestion } from "../dialogs/DeviceQuestion";
import { intendFurther, useFurther } from "../link/further";
import type { Settings as Shown } from "../link/types";
import { TITLE_BAR } from "../shell/drag";
import { DevicesSection } from "./devices/DevicesSection";
import { SettingsNothing, SettingsSection, SMALL } from "./layout";
import { ModeRow } from "./ModeRow";
import { ProgramRow } from "./ProgramRow";
import { ThemeRow } from "./ThemeRow";

function Head() {
  return (
    <header className="flex h-13 shrink-0 items-center gap-2 pr-3 pl-21.5 text-sm" {...TITLE_BAR}>
      <SettingsIcon aria-hidden className="size-4 text-accent-brand" />
      <h1 className="truncate">
        <span className="mr-1 font-semibold">Harness</span>{" "}
        <span className="text-muted-foreground">Settings</span>
      </h1>
    </header>
  );
}

function CheckAgain({ isChecking, hint }: Pick<Shown, "isChecking" | "hint">) {
  const check = (): void => {
    if (!isChecking) {
      intendFurther({ kind: "settings", act: { kind: "checkAgain" } });
    }
  };

  return (
    <div className="flex items-center gap-3">
      <Button aria-disabled={isChecking} className="h-7 min-w-24 text-sm" onClick={check}>
        {isChecking ? "Checking" : "Check again"}
      </Button>
      {hint !== null && <p className={SMALL}>{hint}</p>}
    </div>
  );
}

function Sections({ settings }: { settings: Shown }) {
  const { devices, appearance, modes, noModes, server, harnesses, noHarnesses } = settings;

  return (
    <div className="mx-auto flex w-full max-w-4xl flex-col gap-8 px-5 pt-2 pb-8">
      <SettingsSection title="Appearance">
        <ThemeRow theme={appearance} />
      </SettingsSection>
      <SettingsSection title="New threads">
        {modes.map((row) => (
          <ModeRow key={row.harness} row={row} />
        ))}
        {noModes !== null && <SettingsNothing why={noModes} />}
      </SettingsSection>
      <DevicesSection devices={devices} />
      <SettingsSection title="Agent server">
        <ProgramRow program={server} />
      </SettingsSection>
      <SettingsSection title="Harnesses">
        {harnesses.map((program) => (
          <ProgramRow key={program.id} program={program} />
        ))}
        {noHarnesses !== null && <SettingsNothing why={noHarnesses} />}
      </SettingsSection>
      <CheckAgain hint={settings.hint} isChecking={settings.isChecking} />
    </div>
  );
}

export function Settings() {
  const settings = useFurther((seen) => seen.settings);
  const asked = useFurther((seen) => seen.device);

  useDocumentIn(useShadeOf(useFurther((seen) => seen.appearance)));

  return (
    <>
      <main
        aria-label="Harness Settings"
        className="flex h-full flex-col bg-background text-foreground"
      >
        <Head />
        <div className="min-h-0 flex-1 overflow-y-auto">
          {settings && <Sections settings={settings} />}
        </div>
      </main>
      <DeviceQuestion asked={asked} intend={intendFurther} />
      <Tooltips />
    </>
  );
}
