import { cn } from "@nobs/ui-kit-web/cn";
import { ChevronDownIcon } from "lucide-react";

import type { ConsoleState, Group, ScenarioRow } from "../link/types";
import { SettingsSection, SMALL } from "../settings/layout";
import { play, toggleGroup } from "./acts";
import { useKept } from "./keep";
import { Playback } from "./Playback";
import { Press, type Why } from "./Reason";

const GROUPS: [Group, string][] = [
  ["replies", "Replies"],
  ["tools", "Tools"],
  ["requests", "Requests"],
  ["failures", "Failures"],
  ["threads", "Threads"],
  ["saved", "Saved"],
];

const NOTHING_SAVED = "Do something by hand, then press Save as scenario in the log.";

const FOLD = [
  "flex h-7 w-full cursor-pointer items-center gap-2 rounded-lg px-2.5 text-left text-sm",
  "outline-none hover:bg-accent focus-visible:ring-2 focus-visible:ring-inset",
  "focus-visible:ring-ring",
].join(" ");

function Row({ row: { name, about, tryThis }, why }: { row: ScenarioRow; why: Why }) {
  return (
    <li className="flex items-center gap-3 rounded-lg py-1.5 pr-2.5 pl-7.5 hover:bg-accent/50">
      <div className="readable min-w-0 flex-1 text-sm">
        <p className="font-medium">{name}</p>
        <p className={SMALL}>{about}</p>
        {tryThis !== null && <p className={SMALL}>{tryThis}</p>}
      </div>
      <Press aria-label={`Play ${name}`} onPress={() => play(name)} why={why}>
        Play
      </Press>
    </li>
  );
}

type FoldedProps = { group: Group; name: string; rows: ScenarioRow[]; why: Why };

function Folded({ group, name, rows, why }: FoldedProps) {
  const isOpen = useKept(({ open }) => open.includes(group));

  return (
    <li>
      <button
        aria-expanded={isOpen}
        aria-label={`${name}, ${rows.length}`}
        className={FOLD}
        onClick={() => toggleGroup(group)}
        type="button"
      >
        <ChevronDownIcon
          aria-hidden
          className={cn(
            "size-3 shrink-0 text-muted-foreground transition-transform",
            !isOpen && "-rotate-90",
          )}
        />
        <span className="font-medium">{name}</span>
        <span className={SMALL}>{rows.length}</span>
      </button>
      {isOpen && rows.length > 0 && (
        <ul>
          {rows.map((row) => (
            <Row key={row.name} row={row} why={why} />
          ))}
        </ul>
      )}
      {isOpen && rows.length === 0 && group === "saved" && (
        <p className={cn(SMALL, "py-1.5 pr-2.5 pl-7.5")}>{NOTHING_SAVED}</p>
      )}
    </li>
  );
}

export function Scenarios({ list, state }: { list: ScenarioRow[]; state: ConsoleState }) {
  return (
    <SettingsSection title="Scenarios">
      <Playback isPaused={state.isPaused} />
      <ul className="p-1.5">
        {GROUPS.map(([group, name]) => (
          <Folded
            group={group}
            key={group}
            name={name}
            rows={list.filter((row) => row.group === group)}
            why={state.why.play}
          />
        ))}
      </ul>
    </SettingsSection>
  );
}
