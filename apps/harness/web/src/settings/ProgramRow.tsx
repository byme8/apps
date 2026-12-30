import { cn } from "@nobs/ui-kit-web/cn";

import type { Program } from "../link/types";
import { CopyCommand } from "./CopyCommand";

export function ProgramRow({ program }: { program: Program }) {
  const { name, version, state, isTrouble, paths, sentence, command } = program;

  return (
    <div className="space-y-1 px-4 py-3" data-program={program.id} data-slot="settings-row">
      <div className="flex min-h-5 items-center gap-2 text-sm">
        <h3 className="shrink-0 font-medium">{name}</h3>
        <span className="readable min-w-0 flex-1 truncate text-muted-foreground">{version}</span>
        <span
          className={cn(
            "shrink-0",
            isTrouble ? "text-destructive-foreground" : "text-muted-foreground",
          )}
        >
          {state}
        </span>
      </div>
      {paths.map((path) => (
        <p
          className="readable break-all font-mono text-[12.5px]/4.5 text-muted-foreground"
          key={path}
        >
          {path}
        </p>
      ))}
      {sentence !== null && <p className="readable break-words text-body">{sentence}</p>}
      {command !== null && <CopyCommand command={command} name={name} />}
    </div>
  );
}
