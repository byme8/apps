import { cn } from "@nobs/ui-kit-web/cn";

import type { ConsoleState } from "../link/types";
import { SMALL } from "../settings/layout";
import { control } from "./acts";
import { Press } from "./Reason";

export function StateLine({ state }: { state: ConsoleState }) {
  const { threadLine, line, answer, next, refused, isPlaying } = state;

  return (
    <div className="flex shrink-0 items-center gap-3 border-border/60 border-b px-4 pb-3">
      <div aria-live="polite" className="readable min-w-0 flex-1 space-y-0.5 text-sm">
        {threadLine !== null && <p className={cn(SMALL, "truncate")}>{threadLine}</p>}
        <p className="font-medium">{line}</p>
        {answer !== null && <p className="wrap-anywhere">{answer}</p>}
        {next !== "" && <p className={SMALL}>{next}</p>}
        {refused !== null && (
          <p className="text-destructive-foreground text-xs" role="alert">
            {refused}
          </p>
        )}
      </div>
      {isPlaying && <Press onPress={() => control("takeOver")}>Stop playing</Press>}
    </div>
  );
}
