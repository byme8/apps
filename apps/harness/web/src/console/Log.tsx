import { cn } from "@nobs/ui-kit-web/cn";

import type { LogCitation, LogEntry, Whys } from "../link/types";
import { SettingsNothing, SettingsSection, SMALL } from "../settings/layout";
import { openSave } from "./acts";
import { useHere } from "./keep";
import { Press } from "./Reason";
import { SaveForm } from "./forms/SaveForm";

export function timeOf(at: number): string {
  const time = new Date(at);
  const parts = [time.getHours(), time.getMinutes(), time.getSeconds()];

  return parts.map((part) => String(part).padStart(2, "0")).join(":");
}

function Citation({ citation: { from, quote, comment } }: { citation: LogCitation }) {
  return (
    <div className="border-border border-l-2 pl-2">
      <p className={SMALL}>{`Citation from ${from}`}</p>
      <p className="line-clamp-4 whitespace-pre-wrap text-muted-foreground">{quote}</p>
      {comment !== "" && <p className="whitespace-pre-wrap">{comment}</p>}
    </div>
  );
}

function Entry({ entry: { at, line, citations, text, images } }: { entry: LogEntry }) {
  const hasMore = text !== "" || citations.length > 0 || images > 0;

  return (
    <li className="flex items-baseline gap-2.5">
      <span className={cn(SMALL, "shrink-0 tabular-nums")}>{timeOf(at)}</span>
      <div className="wrap-anywhere min-w-0 flex-1 space-y-1">
        <p className={cn("whitespace-pre-wrap", hasMore && "font-medium")}>{line}</p>
        {citations.map((citation, number) => (
          <Citation citation={citation} key={number} />
        ))}
        {text !== "" && <p className="whitespace-pre-wrap">{text}</p>}
        {images > 0 && <p className={SMALL}>{images === 1 ? "1 image" : `${images} images`}</p>}
      </div>
    </li>
  );
}

export function Log({ entries, why }: { entries: LogEntry[]; why: Whys }) {
  const save = useHere((kept) => kept.save);

  return (
    <div className="relative">
      <Press
        className="absolute top-0 right-0"
        data-save=""
        onPress={openSave}
        variant="ghost-muted"
        why={why.save}
      >
        Save as scenario
      </Press>
      <SettingsSection title="Log">
        {save && <SaveForm key={save.number} save={save} why={why.takeBack} />}
        {entries.length === 0 ? (
          <SettingsNothing why="What comes from Harness is listed here." />
        ) : (
          <ul className="readable space-y-1.5 px-4 py-3 text-sm">
            {entries.map((entry) => (
              <Entry entry={entry} key={entry.number} />
            ))}
          </ul>
        )}
      </SettingsSection>
    </div>
  );
}
