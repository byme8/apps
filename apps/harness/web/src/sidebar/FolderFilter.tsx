import { Combobox } from "@base-ui/react/combobox";
import { Button } from "@nobs/ui-kit-web/button";
import { isOfInputMethod } from "@nobs/ui-kit-web/input-method";
import { CheckIcon, FolderIcon, FolderPlusIcon, ListFilterIcon, SearchIcon } from "lucide-react";
import { type KeyboardEvent, type ReactNode, useRef, useState } from "react";

import type { Folder } from "../link/types";
import { goBack } from "../shell/places";
import { ADD, addTo, choose, found, labelOf, PATH } from "./folders";

const POPUP = [
  "flex max-h-[min(var(--available-height),23rem)] w-[min(18rem,var(--available-width))]",
  "flex-col overflow-hidden rounded-lg border border-border bg-popover text-popover-foreground",
  "shadow-[0_16px_40px_-18px_rgb(0_0_0/55%)] outline-none",
  "dark:shadow-[0_18px_44px_-18px_rgb(0_0_0/80%)]",
].join(" ");

const ITEM = [
  "flex min-h-8 cursor-pointer items-center gap-2 rounded-sm px-2 py-1 text-sm outline-none",
  "data-highlighted:bg-accent [&_svg]:size-4 [&_svg]:shrink-0 [&_svg]:text-muted-foreground",
].join(" ");

const FROM_OPENING = "always" as unknown as boolean;

const DOT = "absolute top-1 right-1 size-1.5 rounded-full bg-primary ring-2 ring-card";

const SEARCH = [
  "mx-3 mt-2.5 mb-1 flex shrink-0 items-center gap-1.5 border-border/70 border-b pb-1.5",
  "focus-within:border-ring [&>svg]:size-4 [&>svg]:text-muted-foreground/60",
].join(" ");

type ChoiceProps = { value: string; icon: ReactNode; label: string; isChosen: boolean };

function Choice({ value, icon, label, isChosen }: ChoiceProps) {
  return (
    <Combobox.Item aria-selected={isChosen} className={ITEM} value={value}>
      {icon}
      <span className="min-w-0 flex-1 truncate">{label}</span>
      {isChosen && <CheckIcon aria-hidden className="text-[var(--accent-brand)]!" />}
    </Combobox.Item>
  );
}

function choiceOf(folders: Folder[], value: string): ReactNode {
  if (value === ADD) {
    const icon = <FolderPlusIcon aria-hidden />;

    return <Choice icon={icon} isChosen={false} key={ADD} label="Add folder…" value={ADD} />;
  }

  const folder = folders.find(({ path }) => PATH + path === value);
  const isChosen = folder ? folder.isChosen : !folders.some((one) => one.isChosen);
  const icon = <FolderIcon aria-hidden />;
  const label = folder?.name ?? "All folders";

  return <Choice icon={icon} isChosen={isChosen} key={value} label={label} value={value} />;
}

function FilterButton({ folders, isListed }: { folders: Folder[]; isListed: boolean }) {
  const label = labelOf(folders);

  return (
    <Combobox.Trigger
      disabled={!isListed}
      render={
        <Button
          aria-label={label}
          data-passing=""
          data-tip={label}
          size="icon-sm"
          variant="ghost-muted"
        />
      }
    >
      <ListFilterIcon />
      {folders.some(({ isChosen }) => isChosen) && <span className={DOT} />}
    </Combobox.Trigger>
  );
}

function FilterPopup({
  folders,
  onKeyDown,
}: {
  folders: Folder[];
  onKeyDown: (e: KeyboardEvent) => void;
}) {
  return (
    <Combobox.Portal>
      <Combobox.Positioner align="start" className="z-[130]" sideOffset={4}>
        <Combobox.Popup
          aria-label="Folders"
          className={POPUP}
          data-slot="combobox-popup"
          finalFocus={false}
        >
          <div className={SEARCH}>
            <SearchIcon aria-hidden />
            <Combobox.Input
              aria-label="Search folders"
              className="h-6.5 w-full min-w-0 bg-transparent text-sm outline-none"
              onKeyDown={onKeyDown}
              placeholder="Search folders"
            />
          </div>
          <Combobox.Empty className="px-4 py-2 text-muted-foreground text-sm empty:hidden">
            No matches.
          </Combobox.Empty>
          <Combobox.List className="min-h-0 overflow-y-auto p-1 empty:hidden">
            {(value: string) => choiceOf(folders, value)}
          </Combobox.List>
        </Combobox.Popup>
      </Combobox.Positioner>
    </Combobox.Portal>
  );
}

function addsTo({ key, shiftKey, nativeEvent }: KeyboardEvent): boolean {
  return key === "Enter" && shiftKey && !isOfInputMethod(nativeEvent);
}

export function FolderFilter({ folders, isListed }: { folders: Folder[]; isListed: boolean }) {
  const [query, setQuery] = useState("");
  const pointed = useRef<string | null>(null);

  const change = (value: string | null, { event, cancel }: Combobox.Root.ChangeEventDetails) => {
    if ("shiftKey" in event && event.shiftKey && addTo(folders, value)) {
      cancel();
    } else if (value) {
      choose(value);
    }
  };

  const press = (event: KeyboardEvent): void => {
    if (addsTo(event) && addTo(folders, pointed.current)) {
      event.preventDefault();
      event.stopPropagation();
    }
  };

  return (
    <Combobox.Root<string>
      autoHighlight={FROM_OPENING}
      filteredItems={found(folders, query)}
      inputValue={query}
      items={found(folders, "")}
      onInputValueChange={setQuery}
      onItemHighlighted={(value) => {
        pointed.current = value ?? null;
      }}
      onOpenChange={(isOpen) => !isOpen && setTimeout(goBack)}
      onOpenChangeComplete={(isOpen) => !isOpen && setQuery("")}
      onValueChange={change}
      value={null}
    >
      <FilterButton folders={folders} isListed={isListed} />
      <FilterPopup folders={folders} onKeyDown={press} />
    </Combobox.Root>
  );
}
