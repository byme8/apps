import { Button } from "@nobs/ui-kit-web/button";

import { UsageButton } from "../limits/UsageButton";
import { useSeen } from "../link/store";
import { NewThreadButton } from "../newThread/NewThreadButton";
import { Gear } from "../settings/Gear";
import { TITLE_BAR } from "../shell/drag";
import { addFolder } from "../shell/keys";
import { NoteBar } from "../shell/NoteBar";
import { useSidebarHidden } from "../shell/over";
import { FolderFilter } from "./FolderFilter";
import { NewGroupButton } from "./groups/NewGroupButton";
import { List } from "./List";
import { SearchBox } from "./search/SearchBox";
import { isSearching } from "./search/typed";
import { SettledButton } from "./settled/SettledButton";
import { SettledHead } from "./settled/SettledHead";

const HEAD = [
  "flex h-13 w-full shrink-0 items-center overflow-hidden pr-2.5 pl-21.5 font-medium text-sm",
  "text-muted-foreground",
].join(" ");

function Tools({ isListed }: { isListed: boolean }) {
  const folders = useSeen((seen) => seen.folders);

  return (
    <div className="flex shrink-0 items-center gap-1 px-2 pb-2">
      <SearchBox />
      <div className="flex shrink-0 items-center">
        <FolderFilter folders={folders} isListed={isListed} />
        <NewGroupButton isListed={isListed} />
        <NewThreadButton isListed={isListed} />
      </div>
    </div>
  );
}

const SETTLES = "Nothing is settled. A settled thread leaves the list and is kept here.";
const NOTE = "min-h-0 flex-1 px-4.5 pt-1 text-muted-foreground text-sm";

function Nothing() {
  const { isSettled, settled } = useSeen((seen) => seen.finding);
  const hasSearch = useSeen(isSearching);

  if (hasSearch || isSettled) {
    return <p className={NOTE}>{hasSearch ? "No threads found" : SETTLES}</p>;
  }

  return (
    <div className="flex min-h-0 flex-1 flex-col items-center gap-3 pt-2">
      <p className="text-muted-foreground">
        {settled > 0 ? "All threads are settled." : "No threads yet"}
      </p>
      <Button onClick={addFolder}>Add folder…</Button>
    </div>
  );
}

export function Sidebar() {
  const isListed = useSeen((seen) => seen.isListed);
  const isSettled = useSeen(({ finding }) => finding.isSettled);
  const keys = useSeen((seen) => seen.listOrder);
  const note = useSeen((seen) => seen.note);
  const isAlone = useSidebarHidden();

  return (
    <aside aria-label="Threads" className="flex min-h-0 flex-1 flex-col" data-sidebar="">
      <div className={HEAD} {...TITLE_BAR}>
        <span className="truncate">Harness</span>
      </div>
      {!isAlone && note && <NoteBar note={note} />}
      {isSettled ? <SettledHead /> : <Tools isListed={isListed} />}
      {!isListed && <div className="flex-1" />}
      {isListed && (keys.length > 0 ? <List keys={keys} /> : <Nothing />)}
      {isListed && !isSettled && <SettledButton />}
      <div className="flex shrink-0 items-center gap-1 p-2">
        <Gear />
        <UsageButton />
      </div>
    </aside>
  );
}
