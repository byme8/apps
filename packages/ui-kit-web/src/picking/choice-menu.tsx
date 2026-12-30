import { Menu } from "@base-ui/react/menu";
import { CheckIcon } from "lucide-react";
import { Fragment, type ReactElement, useRef } from "react";

const POPUP = [
  "max-h-(--available-height) max-w-[min(20rem,var(--available-width))] min-w-40 overflow-y-auto",
  "overscroll-contain rounded-lg border border-border bg-popover p-1 text-popover-foreground",
  "shadow-[0_16px_40px_-18px_rgb(0_0_0/55%)] outline-none",
  "dark:shadow-[0_18px_44px_-18px_rgb(0_0_0/80%)]",
].join(" ");

const ITEM = [
  "flex min-h-7 cursor-pointer items-center gap-2 rounded-sm px-2 py-1 text-sm outline-none",
  "data-highlighted:bg-accent data-highlighted:text-accent-foreground",
].join(" ");

export type Choice = { value: string; name: string; description: string | null };

export type ChoiceGroup = { name: string | null; levels: Choice[] };

type ChoiceMenuProps = {
  children: ReactElement;
  groups: ChoiceGroup[];
  label: string;
  onGone?: () => void;
  onPick: (value: string) => void;
  value: string | null;
};

function Group({ name, levels }: ChoiceGroup) {
  return (
    <Menu.Group>
      {name !== null && (
        <Menu.GroupLabel className="px-2 pt-1.5 pb-1 font-medium text-muted-foreground text-xs">
          {name}
        </Menu.GroupLabel>
      )}
      {levels.map(({ value, name: shown, description }) => (
        <Menu.RadioItem className={ITEM} closeOnClick key={value} value={value}>
          <span className="flex min-w-0 flex-1 flex-col">
            <span className="truncate">{shown}</span>
            {description && (
              <span className="line-clamp-2 text-muted-foreground text-xs">{description}</span>
            )}
          </span>
          <span className="flex size-3.5 shrink-0">
            <Menu.RadioItemIndicator>
              <CheckIcon aria-hidden className="size-3.5" />
            </Menu.RadioItemIndicator>
          </span>
        </Menu.RadioItem>
      ))}
    </Menu.Group>
  );
}

export function ChoiceMenu({ children, groups, label, onGone, onPick, value }: ChoiceMenuProps) {
  const trigger = useRef<HTMLButtonElement>(null);

  const settle = (isOpen: boolean): void => {
    const { activeElement } = document;

    if (!isOpen && (activeElement === trigger.current || activeElement === document.body)) {
      onGone?.();
    }
  };

  return (
    <Menu.Root onOpenChangeComplete={settle}>
      <Menu.Trigger ref={trigger} render={children} />
      <Menu.Portal>
        <Menu.Positioner align="end" className="z-[135]" side="top" sideOffset={4}>
          <Menu.Popup
            aria-label={label}
            className={POPUP}
            data-slot="menu-popup"
            finalFocus={() => {
              onGone?.();

              return onGone === undefined;
            }}
          >
            <Menu.RadioGroup onValueChange={(picked) => onPick(String(picked))} value={value}>
              {groups.map((group, at) => (
                <Fragment key={group.name ?? at}>
                  {at > 0 && <Menu.Separator className="mx-2 my-1 h-px bg-border" />}
                  <Group {...group} />
                </Fragment>
              ))}
            </Menu.RadioGroup>
          </Menu.Popup>
        </Menu.Positioner>
      </Menu.Portal>
    </Menu.Root>
  );
}
