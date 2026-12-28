import { Combobox } from "@base-ui/react/combobox";
import { CheckIcon, SearchIcon } from "lucide-react";
import { type ReactNode, useState } from "react";

const ITEM = [
  "flex min-h-8 cursor-pointer items-center gap-2 rounded-sm px-2 py-1 text-sm outline-none",
  "data-highlighted:bg-accent [&_svg]:size-4 [&_svg]:shrink-0 [&_svg]:text-muted-foreground",
].join(" ");

const SEARCH = [
  "mx-3 mt-2.5 mb-1 flex shrink-0 items-center gap-1.5 border-border/70 border-b pb-1.5",
  "focus-within:border-ring [&>svg]:size-4 [&>svg]:shrink-0 [&>svg]:text-muted-foreground/60",
].join(" ");

const FROM_OPENING = "always" as unknown as boolean;

export type FilterItem = {
  value: string;
  name: string;
  icon: ReactNode;
  sought: string | null;
  isChosen: boolean;
};

type FilterListProps = { hint: string; items: FilterItem[]; onPick: (value: string) => void };

export function matching(items: FilterItem[], query: string): FilterItem[] {
  const words = query.trim().toLowerCase();

  if (words === "") {
    return items;
  }

  return items.filter(({ sought }) => sought?.toLowerCase().includes(words));
}

function Item({ value, name, icon, isChosen }: FilterItem) {
  return (
    <Combobox.Item aria-selected={isChosen} className={ITEM} value={value}>
      {icon}
      <span className="min-w-0 flex-1 truncate">{name}</span>
      {isChosen && <CheckIcon aria-hidden className="text-[var(--accent-brand)]!" />}
    </Combobox.Item>
  );
}

export function FilterList({ hint, items, onPick }: FilterListProps) {
  const [query, setQuery] = useState("");
  const found = matching(items, query);
  const byValue = new Map(items.map((item) => [item.value, item]));

  return (
    <Combobox.Root<string>
      autoHighlight={FROM_OPENING}
      filteredItems={found.map(({ value }) => value)}
      inline
      inputValue={query}
      items={items.map(({ value }) => value)}
      onInputValueChange={(text, { reason }) => reason === "input-change" && setQuery(text)}
      onValueChange={(value) => value !== null && onPick(value)}
      open
      value={null}
    >
      <div className={SEARCH}>
        <SearchIcon aria-hidden />
        <Combobox.Input
          aria-label={hint}
          className="h-6.5 w-full min-w-0 bg-transparent text-sm outline-none"
          placeholder={hint}
        />
      </div>
      <Combobox.Empty className="px-4 py-2 text-muted-foreground text-sm empty:hidden">
        No matches.
      </Combobox.Empty>
      <Combobox.List className="min-h-0 overflow-y-auto overscroll-contain p-1 empty:hidden">
        {(value: string) => {
          const item = byValue.get(value);

          return item && <Item key={value} {...item} />;
        }}
      </Combobox.List>
    </Combobox.Root>
  );
}
